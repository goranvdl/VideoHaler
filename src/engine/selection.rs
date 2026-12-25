use super::{Choice, Event, Mode, Outcome, incompatible, no_audio};
use crate::i18n::tr;
use serde_json::Value;
use std::path::PathBuf;

pub(super) fn collection() -> &'static str {
    tr(
        "Playlists, channels and profiles are unsupported. Paste a link to a single video.",
        "Plak een link naar één video, geen afspeellijst, kanaal of profiel.",
    )
}

pub(super) fn live() -> &'static str {
    tr(
        "This is a live stream. Try the recording once the stream ends.",
        "Dit is een live-uitzending. Probeer de opname na afloop.",
    )
}

pub(super) fn drm() -> &'static str {
    tr(
        "This media is protected and cannot be saved.",
        "Deze media zijn beveiligd en kunnen niet worden opgeslagen.",
    )
}

pub(super) fn private() -> &'static str {
    tr(
        "This video is private, removed or unavailable.",
        "Deze video is privé, verwijderd of niet beschikbaar.",
    )
}

pub(super) fn login() -> &'static str {
    tr(
        "This video requires sign-in or a subscription.",
        "Voor deze video is een aanmelding of abonnement nodig.",
    )
}

pub(super) fn check_source(info: &Value) -> Result<bool, String> {
    let kind = info["_type"].as_str().unwrap_or("video");
    if !matches!(kind, "video" | "url" | "url_transparent")
        || [
            "entries",
            "playlist_index",
            "playlist_id",
            "playlist_count",
            "playlist",
            "n_entries",
        ]
        .iter()
        .any(|key| !info[key].is_null())
    {
        return Err(collection().into());
    }
    if info["is_live"] == true
        || info["is_upcoming"] == true
        || matches!(
            info["live_status"].as_str(),
            Some("is_live" | "is_upcoming" | "post_live")
        )
    {
        return Err(live().into());
    }
    if info["has_drm"] == true {
        return Err(drm().into());
    }
    match info["availability"].as_str() {
        Some("private") => Err(private().into()),
        Some("needs_auth" | "premium_only" | "subscriber_only") => Err(login().into()),
        _ => Ok(kind == "video"),
    }
}

fn label(value: &Value, fallback: &str) -> String {
    let s = value.as_str().unwrap_or("").trim();
    if s.is_empty() || s.contains("://") || (s.contains('?') && s.contains('=')) {
        return fallback.into();
    }
    s.chars().filter(|c| !c.is_control()).take(512).collect()
}

pub(super) fn details(info: &Value, url: &str) -> Event {
    let host = url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_owned))
        .unwrap_or_else(|| "Video".into());
    let name = label(&info["extractor_key"], &host);
    Event::Info {
        title: label(&info["title"], "Video"),
        source: if name.eq_ignore_ascii_case("generic") {
            host
        } else {
            name
        },
        duration: info["duration"].as_f64().filter(|d| *d > 0.),
        thumbnail: info["thumbnail"]
            .as_str()
            .filter(|v| v.len() <= 8192)
            .map(str::to_owned),
    }
}

#[derive(Clone, Debug)]
pub(super) struct Stream {
    pub id: String,
    pub size: u64,
    pub path: Option<PathBuf>,
    pub index: usize,
}

#[derive(Clone, Debug)]
pub(super) struct Plan {
    pub main: Stream,
    pub audio: Option<Stream>,
    pub expect_audio: bool,
    pub mkv: bool,
    pub cap: Option<u32>,
    pub width: u32,
    pub height: u32,
    pub exceed: bool,
    pub alt: Option<Box<Plan>>,
}

impl Plan {
    pub fn streams(&self) -> impl Iterator<Item = &Stream> {
        std::iter::once(&self.main).chain(self.audio.iter())
    }

    fn choice(self) -> Choice {
        let size = match (self.width, self.height) {
            (0, 0) => tr("Source quality", "Bronkwaliteit").to_owned(),
            (0, h) => format!("{h}p"),
            (w, 0) => format!("{w} px {}", tr("wide", "breed")),
            (w, h) => format!("{w} × {h}"),
        };
        let container = if self.mkv { "MKV" } else { "MP4" };
        let note = if self.exceed {
            tr(" · above the selected limit", " · boven ingestelde grens")
        } else {
            ""
        };
        Choice {
            label: format!("{size} · {container}{note}"),
            plan: Box::new(self),
        }
    }

    pub fn options(mut self) -> Outcome {
        let mut alternative = self.alt.take();
        if let Some(other) = alternative.as_mut() {
            for s in std::iter::once(&mut other.main).chain(other.audio.iter_mut()) {
                if let Some(same) = self.streams().find(|x| x.id == s.id) {
                    s.path.clone_from(&same.path);
                }
            }
        }
        let mut choices = vec![self.choice()];
        if let Some(alt) = alternative {
            choices.push(alt.choice());
        }
        Outcome::Choose(choices)
    }
}

struct Format<'a> {
    data: &'a Value,
    id: &'a str,
    index: usize,
    video: &'a str,
    audio: &'a str,
    width: u32,
    height: u32,
}

fn number(value: &Value) -> u32 {
    value.as_f64().unwrap_or(0.) as u32
}

pub(super) fn video_mp4(codec: &str) -> bool {
    [
        "avc", "h264", "hevc", "hev1", "hvc1", "h265", "vp9", "vp09", "av01", "av1", "mp4v",
        "mpeg4", "dvhe", "dvh1",
    ]
    .iter()
    .any(|s| codec.starts_with(s))
        || codec.is_empty()
}

pub(super) fn audio_mp4(codec: &str) -> bool {
    [
        "mp4a", "aac", "mp3", "ac-3", "ec-3", "ac3", "eac3", "alac", "opus", "flac", "none",
    ]
    .iter()
    .any(|s| codec.starts_with(s))
        || codec.is_empty()
}

impl<'a> Format<'a> {
    fn parse((index, data): (usize, &'a Value)) -> Option<Self> {
        let id = data["format_id"].as_str()?;
        // Deze ID komt terecht in yt-dlp's selectietaal. Laat geen operatoren toe.
        if id.is_empty()
            || id.len() > 160
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.:".contains(&b))
            || data["has_drm"] == true
            || matches!(
                data["protocol"].as_str(),
                Some("mhtml" | "images" | "rtmp" | "rtsp" | "mms")
            )
        {
            return None;
        }
        let video = data["vcodec"].as_str().unwrap_or("");
        let audio = data["acodec"].as_str().unwrap_or("");
        if video == "none" && audio == "none" {
            return None;
        }
        Some(Self {
            data,
            id,
            index,
            video,
            audio,
            width: number(&data["width"]),
            height: number(&data["height"]),
        })
    }

    fn stream(&self) -> Stream {
        Stream {
            id: self.id.to_owned(),
            size: self.data["filesize"].as_u64().unwrap_or(0),
            path: None,
            index: self.index,
        }
    }

    fn res(&self) -> u32 {
        if self.width == 0 {
            self.height
        } else {
            self.width.min(self.height)
        }
    }

    fn video_key(&self) -> (u32, u32, i32, bool, u32, usize) {
        (
            self.res(),
            number(&self.data["fps"]),
            self.data["quality"].as_f64().unwrap_or(-1.) as i32,
            video_mp4(self.video) && audio_mp4(self.audio),
            number(&self.data["vbr"]).max(number(&self.data["tbr"])),
            self.index,
        )
    }

    fn audio_key(&self) -> (bool, i32, u32, u32, bool, usize) {
        (
            self.video == "none",
            self.data["language_preference"].as_f64().unwrap_or(-1.) as i32,
            number(&self.data["audio_channels"]),
            number(&self.data["abr"]),
            audio_mp4(self.audio),
            self.index,
        )
    }
}

fn plan_for(main: &Format, audio: Option<&Format>, cap: Option<u32>) -> Plan {
    let has_sound = audio.is_some() || !matches!(main.audio, "none" | "");
    let sound = audio.map_or(main.audio, |f| f.audio);
    let exceed = cap.is_some_and(|max| main.res() > max);
    Plan {
        main: main.stream(),
        audio: audio.map(Format::stream),
        expect_audio: has_sound,
        mkv: !video_mp4(main.video) || !audio_mp4(sound),
        cap: if exceed { None } else { cap },
        width: main.width,
        height: main.height,
        exceed,
        alt: None,
    }
}

pub(super) fn decide(info: &Value, mode: Mode, cap: Option<u32>) -> Result<(Plan, bool), String> {
    let raw = info["formats"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_else(|| std::slice::from_ref(info));
    let formats: Vec<_> = raw.iter().enumerate().filter_map(Format::parse).collect();
    if formats.is_empty() && raw.iter().any(|f| f["has_drm"] == true) {
        return Err(drm().into());
    }
    if formats.is_empty() {
        return Err(incompatible().into());
    }
    let sound = |mp4| {
        formats
            .iter()
            .filter(|f| f.audio != "none" && (!mp4 || audio_mp4(f.audio)))
            .max_by_key(|f| f.audio_key())
    };
    let audio = sound(false);
    if mode != Mode::Video {
        return Ok((plan_for(audio.ok_or_else(no_audio)?, None, None), false));
    }
    let video = |max: Option<u32>, alternative_to: Option<&str>| {
        formats
            .iter()
            .filter(|f| f.video != "none" && max.is_none_or(|m| f.res() <= m))
            .filter(|f| {
                alternative_to
                    .is_none_or(|id| f.id != id && video_mp4(f.video) && audio_mp4(f.audio))
            })
            .max_by_key(|f| f.video_key())
    };

    let main = video(cap, None).or_else(|| video(None, None)).ok_or(tr(
        "Only audio is available. Choose Audio only.",
        "Er is alleen audio beschikbaar. Kies Alleen audio.",
    ))?;
    let separate = if main.audio == "none" {
        audio
    } else if main.audio.is_empty() {
        audio.filter(|s| s.video == "none")
    } else {
        None
    };
    let mut plan = plan_for(main, separate, cap);
    // Bewaar een compatibele kandidaat voor een ongeschikte container of
    // voor een incompatibiliteit die pas bij inspectie van het bestand blijkt.
    if let Some(other) = video(cap, Some(main.id))
        && (other.audio != "none" || audio.is_none() || sound(true).is_some())
        && (other.res() > 0 || main.res() == 0)
    {
        let separate = if other.audio == "none" {
            sound(true)
        } else {
            None
        };
        plan.alt = Some(Box::new(plan_for(other, separate, cap)));
    }
    let ask = plan.exceed || plan.mkv;
    Ok((plan, ask))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn individual_video_only_even_for_single_entry() {
        assert_eq!(
            check_source(
                &json!({"_type":"video","webpage_url":"https://voorbeeld.test/?v=1&list=2","playlist_id":null})
            ),
            Ok(true)
        );
        assert_eq!(check_source(&json!({"_type":"url_transparent"})), Ok(false));
        for info in [
            json!({"_type":"playlist","entries":[{"_type":"video"}]}),
            json!({"_type":"multi_video"}),
            json!({"_type":"video","playlist_index":1}),
            json!({"_type":"channel"}),
            json!({"_type":"profile"}),
            json!({"entries":[]}),
            json!({"live_status":"is_live"}),
            json!({"is_live":true}),
            json!({"live_status":"is_upcoming"}),
            json!({"has_drm":true}),
            json!({"availability":"needs_auth"}),
            json!({"availability":"private"}),
        ] {
            assert!(check_source(&info).is_err(), "{info}");
        }
    }

    #[test]
    fn short_side_limits_and_overrides() {
        let info = json!({"formats":[
            {"format_id":"8k","width":7680,"height":4320,"vcodec":"av01","acodec":"none"},
            {"format_id":"4k","width":2160,"height":3840,"vcodec":"vp9","acodec":"none"},
            {"format_id":"2k","width":2560,"height":1440,"vcodec":"hev1","acodec":"none"},
            {"format_id":"hd","width":1080,"height":1920,"vcodec":"h264","acodec":"aac"},
            {"format_id":"small","width":640,"height":360,"vcodec":"h264","acodec":"aac"},
            {"format_id":"a","vcodec":"none","acodec":"aac","abr":192}
        ]});
        for (limit, id) in [
            (None, "8k"),
            (Some(2160), "4k"),
            (Some(1440), "2k"),
            (Some(1080), "hd"),
            (Some(720), "small"),
        ] {
            let (plan, ask) = decide(&info, Mode::Video, limit).unwrap();
            assert_eq!(plan.main.id, id);
            assert!(!ask && plan.expect_audio);
        }
        let (plan, ask) = decide(&info, Mode::Video, Some(300)).unwrap();
        assert!(ask && plan.exceed && plan.cap.is_none());
        assert_eq!(decide(&info, Mode::Original, None).unwrap().0.main.id, "a");
    }

    #[test]
    fn never_silently_drop_to_lower_resolution() {
        let info = json!({"formats":[
            {"format_id":"movie","width":3840,"height":2160,"vcodec":"ffv1","acodec":"none"},
            {"format_id":"hd","width":1920,"height":1080,"vcodec":"h264","acodec":"none"},
            {"format_id":"track","acodec":"aac","vcodec":"none"}
        ]});
        let (mut plan, ask) = decide(&info, Mode::Video, None).unwrap();
        assert!(ask && plan.mkv);
        plan.audio.as_mut().unwrap().path = Some("bron2.m4a".into());
        let Outcome::Choose(candidates) = plan.options() else {
            panic!()
        };
        assert_eq!(candidates.len(), 2);
        assert_eq!(candidates[0].label, "3840 × 2160 · MKV");
        assert_eq!(candidates[1].label, "1920 × 1080 · MP4");
        assert!(candidates[1].plan.audio.as_ref().unwrap().path.is_some());
        for bad in ["x]/all", "b,a", "h+audio", "hello world", "../../escape"] {
            assert!(decide(&json!({"formats":[{"format_id":bad}]}), Mode::Video, None).is_err());
        }
    }
}
