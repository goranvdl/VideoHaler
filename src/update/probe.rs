use crate::process::{Output, Timeout, run};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

const FAIL: &str = "Deze versie van yt-dlp werkt niet met VideoHaler.";
const INFO: &[u8] = br#"{"id":"vh","title":"VideoHaler","ext":"mp4","url":"data:video/mp4;base64,VmlkZW9IYWxlcg==","extractor":"generic","webpage_url":"https://example.invalid/video.mp4"}"#;

/// Een data-URI oefent de download- en naverwerkingspaden zonder internet of lokale server.
pub(super) fn compatibility(
    exe: &Path,
    version: &str,
    tool_dir: &Path,
    work_root: &Path,
) -> Result<(), String> {
    let tmp = tempfile::Builder::new()
        .prefix("controle-")
        .tempdir_in(work_root)
        .map_err(|_| "Geen schrijfrechten in de updatemap.")?;
    let work = tmp.path();
    let cancel = AtomicBool::new(false);
    let execute = |args: &[String]| -> Result<Output, String> {
        let output =
            run(exe, args, work, &cancel, Timeout::Fixed(20), &mut |_| {}).map_err(|_| FAIL)?;
        if !output.success {
            return Err(FAIL.into());
        }
        Ok(output)
    };
    let mut args = vec![
        "--ignore-config".into(),
        "--no-plugin-dirs".into(),
        "--version".into(),
    ];
    if execute(&args)?.stdout.trim() != version {
        return Err("yt-dlp meldt een ander versienummer dan de gecontroleerde release.".into());
    }
    args.pop();
    fs::write(work.join("test.json"), INFO).map_err(|_| FAIL)?;
    let deno = format!("deno:{}", tool_dir.join("deno.exe").display());
    args.extend([
        "--no-remote-components", "--no-playlist", "-I", "1",
        "--windows-filenames", "--no-overwrites", "--no-exec", "--no-cache-dir",
        "--ffmpeg-location", tool_dir.to_str().ok_or(FAIL)?,
        "--no-js-runtimes", "--js-runtimes", &deno,
        "--load-info-json", "test.json",
        "--no-simulate", "--progress", "--newline", "--progress-delta", "0.25",
        "--progress-template", "download:DL:%(progress.{status,downloaded_bytes,total_bytes,total_bytes_estimate,speed,eta,fragment_index,fragment_count})j",
        "--progress-template", "postprocess:PP:%(progress.{status,postprocessor})j",
        "--print", "after_move:FILE:%(filepath)j",
        "--encoding", "utf-8", "-o", "test.%(ext)s",
    ].map(String::from));
    let output = execute(&args)?;
    let mut downloaded = false;
    let mut processed = false;
    let mut moved = false;
    let expected = work.join("test.mp4");
    // In de vastgelegde release schrijft yt-dlp PP naar stderr en DL/FILE naar stdout.
    for line in output.stdout.lines().chain(output.stderr.lines()) {
        let Some((kind, text)) = line.split_once(':') else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
            continue;
        };
        match kind {
            "DL" if value["status"] == "finished" && value["downloaded_bytes"] == 10 => {
                downloaded = true
            }
            "PP" if value["status"] == "finished" && value["postprocessor"].is_string() => {
                processed = true
            }
            "FILE" => moved = value.as_str().map(PathBuf::from).as_ref() == Some(&expected),
            _ => {}
        }
    }
    if !downloaded || !processed || !moved || fs::read(expected).map_err(|_| FAIL)? != b"VideoHaler"
    {
        return Err(FAIL.into());
    }
    Ok(())
}
