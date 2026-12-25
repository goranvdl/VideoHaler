use super::process::{self, Timeout};
use super::selection::{self, Plan};
use super::{
    Event, Job, Mode, Outcome, adapter, bad_media, incompatible, lost_audio, no_audio, storage,
};
use crate::i18n::tr;
use serde_json::Value;
use std::path::Path;

// Laat de demuxer van een gedownload bestand geen afspeellijsten volgen,
// playlists als lokale bestanden lezen of nieuwe netwerkverbindingen openen.
const FORMATS: &str = "mov,matroska,mp3,ogg,flac,aac,mpegts,mpeg,avi,asf,flv,wav,ac3,eac3";
const INPUT: [&str; 5] = [
    "-protocol_whitelist",
    "file",
    "-format_whitelist",
    FORMATS,
    "-i",
];

#[derive(Debug)]
struct Track {
    index: u64,
    codec: String,
    width: u32,
    height: u32,
}

#[derive(Debug)]
struct Media {
    video: Option<Track>,
    audio: Option<Track>,
    container: String,
    duration: Option<f64>,
}

impl Media {
    fn parse(json: &str) -> Result<Self, String> {
        let v: Value = serde_json::from_str(json).map_err(|_| bad_media())?;
        let container = v["format"]["format_name"]
            .as_str()
            .ok_or_else(bad_media)?
            .to_owned();
        let mut video = None;
        let mut audio = None;
        for stream in v["streams"].as_array().ok_or_else(bad_media)? {
            if stream["disposition"]["attached_pic"] == 1 {
                continue;
            }
            let Some(codec) = stream["codec_name"].as_str() else {
                continue;
            };
            let t = Track {
                index: stream["index"].as_u64().ok_or_else(bad_media)?,
                codec: codec.into(),
                width: stream["width"].as_u64().unwrap_or(0) as u32,
                height: stream["height"].as_u64().unwrap_or(0) as u32,
            };
            match stream["codec_type"].as_str() {
                Some("video") if video.is_none() && t.width > 0 && t.height > 0 => video = Some(t),
                Some("audio")
                    if audio.is_none() && stream["channels"].as_u64().unwrap_or(0) > 0 =>
                {
                    audio = Some(t)
                }
                _ => (),
            }
        }
        if video.is_none() && audio.is_none() {
            return Err(bad_media().into());
        }
        Ok(Self {
            video,
            audio,
            container,
            duration: v["format"]["duration"]
                .as_str()
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|seconds| seconds.is_finite() && *seconds > 0.),
        })
    }

    fn verify(
        &self,
        ext: &str,
        picture: Option<&Track>,
        sound: Option<&Track>,
    ) -> Result<(), String> {
        let format = match ext {
            "mp4" | "m4a" => "mp4",
            "mka" | "mkv" => "matroska",
            "opus" | "ogg" => "ogg",
            "mp3" => "mp3",
            "flac" => "flac",
            _ => return Err(incompatible().into()),
        };
        if !self.container.split(',').any(|name| name == format) {
            return Err(bad_media().into());
        }
        match (&self.video, picture) {
            (Some(actual), Some(expected))
                if (actual.width, actual.height, &actual.codec)
                    == (expected.width, expected.height, &expected.codec) => {}
            (None, None) => (),
            _ => return Err(bad_media().into()),
        }
        let codec = match ext {
            "m4a" => Some("aac"),
            "mp3" => Some("mp3"),
            _ => sound.map(|a| a.codec.as_str()),
        };
        if self.audio.as_ref().map(|a| a.codec.as_str()) != codec {
            return Err(lost_audio().into());
        }
        Ok(())
    }
}

fn audio_format(mode: Mode, codec: &str) -> (&'static str, &'static str) {
    match (mode, codec) {
        (Mode::Mp3, "mp3") => ("mp3", "copy"),
        (Mode::Mp3, _) => ("mp3", "libmp3lame"),
        (Mode::M4a, "aac") => ("m4a", "copy"),
        (Mode::M4a, _) => ("m4a", "aac"),
        (_, "mp3") => ("mp3", "copy"),
        (_, "aac") => ("m4a", "copy"),
        (_, "opus") => ("opus", "copy"),
        (_, "vorbis") => ("ogg", "copy"),
        (_, "flac") => ("flac", "copy"),
        _ => ("mka", "copy"),
    }
}

fn source_name(work: &Path, file: &Path) -> Result<String, String> {
    storage::validate(work, file)?;
    file.file_name()
        .and_then(|v| v.to_str())
        .map(str::to_owned)
        .ok_or_else(|| bad_media().into())
}

impl Job<'_> {
    fn probe(&self, path: &Path) -> Result<Media, String> {
        let name = source_name(self.work, path)?;
        let fields = concat!(
            "stream=codec_type,codec_name,width,height,channels,index:",
            "stream_disposition=attached_pic:format=format_name,duration"
        );
        let args: Vec<_> = ["-v", "error", "-show_entries", fields, "-of", "json"]
            .into_iter()
            .chain(INPUT)
            .chain([name.as_str()])
            .map(str::to_owned)
            .collect();
        let out = process::run(
            &self.tools.dir.join("ffprobe.exe"),
            &args,
            self.work,
            self.stop,
            Timeout::Fixed(45),
            &mut |_| {},
        )?;
        if !out.success || !out.stderr.is_empty() {
            return Err(bad_media().into());
        }
        Media::parse(&out.stdout)
    }

    pub(super) fn finish(&mut self, mut plan: Plan, mode: Mode) -> Result<Outcome, String> {
        self.stage(tr("Checking source file", "Bronbestand controleren"));
        let primary = plan.main.path.as_deref().ok_or_else(bad_media)?;
        let main = self.probe(primary)?;
        if let (Some((title, source)), Some(seconds)) =
            (self.missing_duration.take(), main.duration)
        {
            (self.event)(Event::Info {
                title,
                source,
                duration: Some(seconds),
                thumbnail: None,
            });
        }
        let extra = plan.audio.as_ref().and_then(|s| s.path.as_deref());
        let other = extra.map(|path| self.probe(path)).transpose()?;
        let sound = other.as_ref().unwrap_or(&main).audio.as_ref();
        if sound.is_none() && mode != Mode::Video {
            return Err(no_audio().into());
        }
        if sound.is_none() && plan.expect_audio {
            return Err(lost_audio().into());
        }

        let picture = if mode == Mode::Video {
            let video = main.video.as_ref().ok_or(tr(
                "There is no video track. Choose Audio only.",
                "Er is geen videospoor. Kies Alleen audio.",
            ))?;
            let actual = video.width.min(video.height);
            let above = plan.cap.is_some_and(|max| actual > max);
            let unsupported = !plan.mkv
                && (!selection::video_mp4(&video.codec)
                    || sound.is_some_and(|s| !selection::audio_mp4(&s.codec)));
            if unsupported || above {
                plan.width = video.width;
                plan.height = video.height;
                if above {
                    plan.cap = None;
                    plan.exceed = true;
                }
                plan.mkv |= unsupported;
                return Ok(plan.options());
            }
            if plan.width > 0 && plan.height > 0 && actual < plan.width.min(plan.height) {
                return Err(tr(
                    "The source supplied a lower resolution than expected. Try again.",
                    "De bron leverde een lagere resolutie dan verwacht. Probeer opnieuw.",
                )
                .into());
            }
            Some(video)
        } else {
            None
        };
        let (ext, encode) = if picture.is_some() {
            (if plan.mkv { "mkv" } else { "mp4" }, "copy")
        } else {
            audio_format(mode, &sound.ok_or_else(no_audio)?.codec)
        };
        let mut args = Vec::<String>::new();
        args.extend(
            [
                "-nostdin",
                "-hide_banner",
                "-v",
                "error",
                "-n",
                "-xerror",
                "-abort_on",
                "empty_output+empty_output_stream",
                "-progress",
                "pipe:1",
                "-nostats",
            ]
            .map(str::to_owned),
        );
        for file in std::iter::once(primary).chain(extra) {
            args.extend(INPUT.map(str::to_owned));
            args.push(source_name(self.work, file)?);
        }
        if let Some(video) = picture {
            args.extend([
                "-map".into(),
                format!("0:{}", video.index),
                "-c:v".into(),
                "copy".into(),
            ]);
        }
        if let Some(audio) = sound {
            args.extend([
                "-map".into(),
                format!("{}:{}", usize::from(extra.is_some()), audio.index),
                "-c:a".into(),
                encode.into(),
            ]);
            match encode {
                "libmp3lame" => args.extend(["-q:a".into(), "0".into()]),
                "aac" => args.extend(["-b:a".into(), "256k".into()]),
                _ => (),
            }
        }
        args.extend(["-map_metadata", "-1", "-map_chapters", "-1"].map(str::to_owned));
        let name = format!("uit{}.{}", plan.main.index, ext);
        let path = self.work.join(&name);
        args.push(name);
        self.stage(if encode != "copy" {
            tr("Converting", "Converteren")
        } else if extra.is_some() {
            tr("Merging", "Samenvoegen")
        } else if picture.is_none() {
            tr("Saving audio", "Audio opslaan")
        } else {
            tr("Saving video", "Video opslaan")
        });
        let out = process::run(
            &self.tools.dir.join("ffmpeg.exe"),
            &args,
            self.work,
            self.stop,
            Timeout::Idle(180),
            &mut |_| {},
        )?;
        self.check()?;
        if !out.success {
            let why = out.stderr.to_ascii_lowercase();
            if ext == "mp4"
                && [
                    "not currently supported in container",
                    "could not find tag",
                    "codec not supported",
                    "not supported by format",
                ]
                .iter()
                .any(|s| why.contains(s))
            {
                plan.mkv = true;
                return Ok(plan.options());
            }
            if [
                "space",
                "disk full",
                "permission denied",
                "access is denied",
            ]
            .iter()
            .any(|s| why.contains(s))
            {
                return Err(adapter::diagnose(&out.stderr).into());
            }
            let message = if encode != "copy" {
                tr(
                    "Audio conversion failed. Choose another audio format.",
                    "De audioconversie is mislukt. Kies een ander audioformaat.",
                )
            } else {
                tr(
                    "Merging failed. Check the available disk space or choose a different quality.",
                    "Samenvoegen is mislukt. Controleer de vrije schijfruimte of kies een andere kwaliteit.",
                )
            };
            return Err(message.into());
        }
        self.stage(tr("Checking file", "Bestand controleren"));
        let result = self.probe(&path)?;
        result.verify(ext, picture, sound)?;
        self.check()?;
        Ok(Outcome::Ready {
            path,
            width: result.video.as_ref().map_or(0, |t| t.width),
            height: result.video.as_ref().map_or(0, |t| t.height),
            silent: result.audio.is_none(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_audio_keeps_codec() {
        for codec in ["aac", "mp3", "opus", "vorbis", "flac", "ac3"] {
            assert_eq!(audio_format(Mode::Original, codec).1, "copy");
        }
        assert_eq!(audio_format(Mode::Mp3, "aac"), ("mp3", "libmp3lame"));
        assert_eq!(audio_format(Mode::M4a, "aac"), ("m4a", "copy"));
        assert_eq!(audio_format(Mode::M4a, "opus"), ("m4a", "aac"));
    }

    #[test]
    fn album_art_is_not_a_movie_and_silent_audio_fails_validation() {
        let meta = r#"{"format":{"format_name":"mp3"},"streams":[
            {"codec_name":"jpeg","codec_type":"video","index":0,"width":200,"height":200,"disposition":{"attached_pic":1}},
            {"codec_name":"mp3","codec_type":"audio","index":1,"channels":2}
        ]}"#;
        let m = Media::parse(meta).unwrap();
        assert!(m.video.is_none());
        assert!(m.verify("mp3", None, m.audio.as_ref()).is_ok());
        assert!(m.verify("m4a", None, m.audio.as_ref()).is_err());
        assert!(Media::parse("{bad").is_err());
        assert!(Media::parse("{}").is_err());
    }
}
