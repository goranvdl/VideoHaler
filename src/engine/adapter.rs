use super::process::{self, Output, Timeout};
use super::selection::{self, Stream};
use super::{Event, Job, Tools, incompatible, storage};
use crate::i18n::tr;
use serde_json::Value;
use std::{path::PathBuf, thread, time::Duration};

const DL: &str = "download:DL:%(progress.{status,downloaded_bytes,total_bytes,total_bytes_estimate,speed,eta,fragment_index,fragment_count})j";
const PP: &str = "postprocess:PP:%(progress.{status,postprocessor})j";
const FILE: &str = "after_move:FILE:%(filepath)j";
fn missing() -> &'static str {
    tr(
        "No valid file received. The source or format may have changed.",
        "Er kwam geen geldig bestand terug. De bron of het formaat is mogelijk gewijzigd.",
    )
}

fn options(tools: &Tools, url: &str, extra: &[&str]) -> Vec<String> {
    let dir = tools.dir.to_string_lossy();
    let deno = format!("deno:{}", tools.dir.join("deno.exe").display());
    [
        "--ignore-config",
        "--no-plugin-dirs",
        "--no-remote-components",
        "--no-js-runtimes",
        "--js-runtimes",
        &deno,
        "--ffmpeg-location",
        &dir,
        "--no-cache-dir",
        "--no-update",
        "--xff",
        "never",
        "--no-playlist",
        "-I",
        "1",
        "--no-exec",
        "--windows-filenames",
        "--no-overwrites",
        "--encoding",
        "utf-8",
        "--socket-timeout",
        "20",
        "--retries",
        "0",
        "--fragment-retries",
        "0",
        "--extractor-retries",
        "0",
        "--abort-on-unavailable-fragments",
    ]
    .into_iter()
    .chain(extra.iter().copied())
    .chain(["--", url])
    .map(str::to_owned)
    .collect()
}

pub(super) fn diagnose(stderr: &str) -> &'static str {
    permanent_error(stderr).unwrap_or_else(|| {
        tr(
            "Temporary network error. Check your connection and try again.",
            "Tijdelijke netwerkfout. Controleer uw verbinding en probeer opnieuw.",
        )
    })
}

// Alleen tijdelijke netwerkfouten geven None. De herhaalbeslissing hangt
// daardoor niet af van de ingestelde taal. Toon nooit de ruwe procesuitvoer.
fn permanent_error(stderr: &str) -> Option<&'static str> {
    let s = stderr.to_ascii_lowercase();
    let has = |parts: &[&str]| parts.iter().any(|needle| s.contains(needle));
    Some(
        if has(&["no space", "disk full", "not enough space", "winerror 112"]) {
            tr(
                "The disk is full. Free up space or choose another folder.",
                "De schijf is vol. Maak ruimte vrij of kies een andere map.",
            )
        } else if has(&["permission denied", "access is denied", "winerror 5"]) {
            tr(
                "You do not have write permission. Choose another folder.",
                "Geen schrijfrechten. Kies een andere map.",
            )
        } else if has(&["unsupported url", "no suitable extractor"]) {
            tr(
                "This website or link is unsupported. Check the video link.",
                "Deze website of link wordt niet ondersteund. Controleer de videolink.",
            )
        } else if has(&["drm", "copyright", "encrypted media"]) {
            selection::drm()
        } else if has(&["requested format", "no video formats", "no formats found"]) {
            incompatible()
        } else if has(&[
            "geo restricted",
            "not available in your country",
            "geo-restricted",
            "geographically restricted",
        ]) {
            tr(
                "This video is unavailable in your region.",
                "Deze video is niet beschikbaar in uw regio.",
            )
        } else if has(&[
            "private video",
            "removed",
            "video unavailable",
            "video is not available",
            "http error 404",
        ]) {
            selection::private()
        } else if has(&[
            "sign in",
            "login required",
            "log in",
            "members-only",
            "authentication",
            "http error 401",
        ]) {
            selection::login()
        } else if has(&["http error 403", "forbidden"]) {
            tr(
                "The website denied access (403). Check whether the link is still valid and public.",
                "De website weigert toegang (403). Controleer of de link nog geldig en openbaar is.",
            )
        } else if has(&["http error 429", "too many requests", "rate limit"]) {
            tr(
                "The website is limiting requests. Wait and try again later.",
                "De website beperkt het aantal aanvragen. Wacht en probeer later opnieuw.",
            )
        } else if has(&[
            "http error 5",
            "temporarily unavailable",
            "timed out",
            "timeout",
            "connection reset",
            "network is unreachable",
            "unable to connect",
            "getaddrinfo failed",
            "connection refused",
        ]) {
            return None;
        } else if has(&[
            "live stream",
            "livestream",
            "is scheduled",
            "will begin",
            "upcoming",
        ]) {
            selection::live()
        } else if has(&[
            "unknown option",
            "no such option",
            "failed to load python",
            "failed to execute script",
            "ffmpeg not found",
        ]) {
            tr(
                "A tool is missing or faulty. Repair the installation or restore the previous version.",
                "Een hulpprogramma ontbreekt of werkt niet. Herstel de installatie of de vorige versie.",
            )
        } else {
            tr(
                "Download failed. Check the link or try again later.",
                "Ophalen is mislukt. Controleer de link of probeer het later opnieuw.",
            )
        },
    )
}

fn retry_delay(stderr: &str, attempt: u64) -> Option<u64> {
    if attempt >= 2 || permanent_error(stderr).is_some() {
        return None;
    }
    let lower = stderr.to_ascii_lowercase();
    let wait = if let Some((_, v)) = lower.split_once("retry-after:") {
        v.split_whitespace().next()?.parse().ok()?
    } else {
        0
    };
    (wait <= 30).then_some(wait.max(3_u64.pow(attempt as u32)))
}

enum Record {
    Progress(Event),
    Path(PathBuf),
}

fn parse(line: &str) -> Option<Record> {
    if let Some(raw) = line.strip_prefix("DL:") {
        let v: Value = serde_json::from_str(raw).ok()?;
        if !matches!(v["status"].as_str(), Some("downloading" | "finished")) {
            return None;
        }
        let bytes = v["downloaded_bytes"].as_u64()?;
        // Een geschat totaal kan sterk veranderen. Zonder exact totaal laat de
        // UI het aantal ontvangen bytes en de onbepaalde indicator zien.
        let total = v["total_bytes"].as_u64().filter(|n| *n > 0 && *n >= bytes);
        let speed = v["speed"].as_f64().filter(|n| *n > 0.);
        let eta = v["eta"].as_f64().filter(|n| *n >= 0.);
        Some(Record::Progress(Event::Progress {
            bytes,
            total,
            speed,
            eta,
        }))
    } else if let Some(raw) = line.strip_prefix("PP:") {
        let v: Value = serde_json::from_str(raw).ok()?;
        if v["status"] != "started" {
            return None;
        }
        let stage = match v["postprocessor"].as_str()? {
            "Merger" => tr("Merging", "Samenvoegen"),
            "VideoConvertor" | "ExtractAudio" => tr("Converting", "Converteren"),
            "MoveFiles" => tr("Finishing transfer", "Overdracht afronden"),
            _ => tr("Processing media", "Media verwerken"),
        };
        Some(Record::Progress(Event::Stage(stage.into())))
    } else {
        let path: String = serde_json::from_str(line.strip_prefix("FILE:")?).ok()?;
        Some(Record::Path(path.into()))
    }
}

impl Job<'_> {
    fn execute(
        &mut self,
        extra: &[&str],
        download: bool,
    ) -> Result<(Output, Option<PathBuf>), String> {
        let args = options(self.tools, self.url, extra);
        let mut attempt = 0;
        loop {
            self.check()?;
            let mut path = None;
            let mut duplicate = false;
            let timeout = if download {
                Timeout::Idle(100)
            } else {
                Timeout::Fixed(75)
            };
            let out = process::run(
                &self.tools.ytdlp,
                &args,
                self.work,
                self.stop,
                timeout,
                &mut |line| {
                    if download && let Some(record) = parse(line) {
                        match record {
                            Record::Progress(e) => (self.event)(e),
                            Record::Path(p) => duplicate |= path.replace(p).is_some(),
                        }
                    }
                },
            )?;
            self.check()?;
            if duplicate {
                return Err(selection::collection().into());
            }
            if out.success {
                // Sommige engineversies schrijven de nabewerking naar stderr.
                // Vertrouw voor bestandspaden uitsluitend de ontvangst op stdout.
                if download {
                    for line in out.stderr.lines().filter(|l| l.starts_with("PP:")) {
                        if let Some(Record::Progress(e)) = parse(line) {
                            (self.event)(e);
                        }
                    }
                }
                return Ok((out, path));
            }
            if path.is_some() {
                return Err(diagnose(&out.stderr).into());
            }
            let Some(delay) = retry_delay(&out.stderr, attempt) else {
                return Err(diagnose(&out.stderr).into());
            };
            self.stage(tr(
                "Network error · retrying",
                "Netwerkfout · opnieuw proberen",
            ));
            for _ in 0..delay * 10 {
                self.check()?;
                thread::sleep(Duration::from_millis(100));
            }
            attempt += 1;
        }
    }

    pub(super) fn inspect(&mut self) -> Result<Value, String> {
        for flat in ["--flat-playlist", "--no-flat-playlist"] {
            let (out, _) = self.execute(&[flat, "--dump-single-json", "--skip-download"], false)?;
            let info: Value = serde_json::from_str(&out.stdout).map_err(|_| {
                tr(
                    "The source information is invalid or too large.",
                    "De broninformatie is ongeldig of te groot.",
                )
            })?;
            if selection::check_source(&info)? {
                return Ok(info);
            }
        }
        Err(selection::collection().into())
    }

    pub(super) fn acquire(&mut self, stream: &mut Stream, audio: bool) -> Result<(), String> {
        if let Some(path) = stream.path.as_ref() {
            return storage::validate(self.work, path);
        }
        self.stage(if audio {
            tr("Downloading audio", "Audio downloaden")
        } else {
            tr("Downloading video", "Video downloaden")
        });
        // Geen automatische samenvoeging: elk formaat krijgt een eigen ontvangst-
        // bevestiging en kan na een containerkeuze opnieuw worden gebruikt.
        let name = format!("bron{}.%(ext)s", stream.index);
        let selector = format!("all[format_id={}]", stream.id);
        let (_, file) = self.execute(
            &[
                "--no-simulate",
                "--progress",
                "--newline",
                "--progress-delta",
                "0.25",
                "--progress-template",
                DL,
                "--progress-template",
                PP,
                "--print",
                FILE,
                "--match-filters",
                "!is_live & live_status!=?is_upcoming & !playlist_index",
                "--fixup",
                "never",
                "-f",
                &selector,
                "-o",
                &name,
            ],
            true,
        )?;
        let file = file.ok_or_else(missing)?;
        storage::validate(self.work, &file)?;
        let stem = format!("bron{}", stream.index);
        if file.file_stem().and_then(|v| v.to_str()) != Some(stem.as_str()) {
            return Err(missing().into());
        }
        stream.path = Some(file);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_are_distinct_and_url_is_unchanged() {
        let t = Tools {
            ytdlp: "yt-dlp.exe".into(),
            dir: r"C:\test Zoë".into(),
        };
        let url = "https://voorbeeld.test/a?a=5&b=9&list=l%2F9#h";
        let a = options(&t, url, &["--flat-playlist"]);
        assert_eq!(&a[a.len() - 2..], ["--", url]);
        assert!(
            a.windows(2)
                .any(|p| p == ["--js-runtimes", r"deno:C:\test Zoë\deno.exe"])
        );
        assert!(a.windows(2).any(|p| p == ["-I", "1"]));
        for opt in [
            "--no-playlist",
            "--no-remote-components",
            "--ignore-config",
            "--no-plugin-dirs",
            "--no-exec",
            "--no-overwrites",
        ] {
            assert!(a.iter().any(|s| s == opt));
        }
    }

    #[test]
    fn malformed_partial_and_estimated_progress() {
        for line in [
            "DL:{",
            "DL:{}",
            "PP:null",
            "FILE:[]",
            "warning: FILE:\"test.mp4\"",
            "DL:{\"status\":\"error\"}",
        ] {
            assert!(parse(line).is_none());
        }
        assert!(matches!(
            parse(
                r#"DL:{"status":"downloading","downloaded_bytes":1024,"speed":null,"total_bytes_estimate":5000}"#
            ),
            Some(Record::Progress(Event::Progress {
                bytes: 1024,
                total: None,
                speed: None,
                eta: None
            }))
        ));
        assert!(matches!(
            parse(r#"DL:{"status":"finished","downloaded_bytes":3000,"total_bytes":3000}"#),
            Some(Record::Progress(Event::Progress {
                bytes: 3000,
                total: Some(3000),
                ..
            }))
        ));
        assert!(matches!(
            parse(r#"PP:{"status":"started","postprocessor":"MoveFiles"}"#),
            Some(Record::Progress(Event::Stage(_)))
        ));
        assert!(matches!(
            parse(r#"FILE:"C:\\Video\\bron0.mp4""#),
            Some(Record::Path(_))
        ));
    }

    #[test]
    fn retries_are_bounded_and_do_not_leak_secrets() {
        assert_eq!(
            diagnose("Requested format is not available"),
            incompatible()
        );
        assert_eq!(retry_delay("timed out", 0), Some(1));
        assert_eq!(retry_delay("timed out", 1), Some(3));
        assert_eq!(retry_delay("timed out", 2), None);
        assert_eq!(retry_delay("HTTP Error 503\nRetry-After: 6", 0), Some(6));
        assert_eq!(retry_delay("HTTP Error 503\nRetry-After: 90", 0), None);
        assert_eq!(retry_delay("HTTP Error 429", 0), None);
        for cause in [
            "no space left",
            "permission denied",
            "HTTP Error 403",
            "HTTP Error 429",
            "timeout",
            "unknown error",
        ] {
            let message = diagnose(&format!("{cause}: https://localhost/?t=PLAKTOKEN"));
            assert!(!message.contains("PLAKTOKEN"));
        }
    }
}
