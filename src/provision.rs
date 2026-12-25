//! Eenmalig ophalen of herstellen van de vier vaste programma's voor de openbare
//! uitgave. De gewone yt-dlp-updater beheert latere versies onafhankelijk hiervan.
use crate::update::labels::{
    ARCHIVE, BAD_DOWNLOAD, CANCEL, CHECKING, CONFIG, CONNECTING, DISK, DOWNLOADING, EXTRACTED_HASH,
    EXTRACTING, HASH_MISMATCH, Label, MISSING_FILE, PLACE_FAILED, READ_FAILED, READING,
    SECURE_CONNECTION, SIGNATURE_CHECK, TOO_LARGE, TOO_SLOW, UNREACHABLE, UNSAFE,
};
use reqwest::{Url, blocking::Client, redirect::Policy};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet},
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use tempfile::NamedTempFile;
use zip::ZipArchive;

const EXES: [&str; 4] = ["yt-dlp.exe", "deno.exe", "ffmpeg.exe", "ffprobe.exe"];
const MIB: u64 = 1024 * 1024;
const MAX_EXE: u64 = 160 * MIB;

#[derive(Deserialize)]
struct Manifest {
    engine: String,
    deno: String,
    ffmpeg: String,
    downloads: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    file: String,
    url: String,
    sha256: String,
}

/// Alleen bestandskenmerken lezen. De integriteitscontrole draait op de werker.
pub fn required(install: &Path) -> bool {
    let tools = install.join("tools");
    !tools.symlink_metadata().is_ok_and(|m| m.is_dir())
        || EXES.iter().any(|name| {
            !tools
                .join(name)
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() > 0 && m.len() <= MAX_EXE)
        })
}

fn running(stop: &AtomicBool) -> Result<(), String> {
    if stop.load(Ordering::Acquire) {
        Err(CANCEL.into())
    } else {
        Ok(())
    }
}

fn redirect(url: &Url, repo: &str) -> bool {
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && url.host_str() == Some("release-assets.githubusercontent.com")
        && url
            .path()
            .starts_with(&format!("/github-production-release-asset/{repo}/"))
}

fn zip_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('/')
        && !name.contains("//")
        && !name
            .chars()
            .any(|c| c.is_control() || matches!(c, '\\' | ':'))
        && name
            .trim_end_matches('/')
            .split('/')
            .all(|part| !part.is_empty() && !part.ends_with(['.', ' ']))
}

struct Setup<'a> {
    tmp: &'a Path,
    offline: Option<&'a Path>,
    stop: &'a AtomicBool,
    progress: &'a dyn Fn(String),
    manifest: Manifest,
    hashes: BTreeMap<String, String>,
}

impl Setup<'_> {
    fn copy(
        &self,
        mut source: impl Read,
        mut target: impl Write,
        limit: u64,
        action: Label,
        name: &str,
    ) -> Result<String, String> {
        let started = Instant::now();
        let mut hash = Sha256::new();
        let mut bytes = 0u64;
        let mut next = 4 * MIB;
        let mut buffer = vec![0u8; 128 * 1024];
        (self.progress)(action.with(name));
        loop {
            running(self.stop)?;
            if started.elapsed() > Duration::from_secs(600) {
                return Err(TOO_SLOW.into());
            }
            let n = source
                .read(&mut buffer)
                .map_err(|_| READ_FAILED.with(name))?;
            if n == 0 {
                break;
            }
            bytes += n as u64;
            if bytes > limit {
                return Err(TOO_LARGE.with(name));
            }
            hash.update(&buffer[..n]);
            target.write_all(&buffer[..n]).map_err(|_| DISK)?;
            if bytes >= next {
                (self.progress)(format!("{} · {} MB", action.with(name), bytes / 1_000_000));
                next = bytes + 4 * MIB;
            }
        }
        running(self.stop)?;
        Ok(format!("{:x}", hash.finalize()))
    }

    fn fetch(&self, name: &str) -> Result<NamedTempFile, String> {
        running(self.stop)?;
        let m = &self.manifest;
        let (repo, id, tag, limit) = match name {
            "SHA2-256SUMS" | "SHA2-256SUMS.sig" | "yt-dlp.exe" => (
                "yt-dlp/yt-dlp",
                "307260205",
                m.engine.clone(),
                if name.ends_with(".exe") {
                    64 * MIB
                } else {
                    128 * 1024
                },
            ),
            "deno-x86_64-pc-windows-msvc.zip" => (
                "denoland/deno",
                "133442384",
                format!("v{}", m.deno),
                80 * MIB,
            ),
            _ if name == format!("ffmpeg-{}-essentials_build.zip", m.ffmpeg) => (
                "GyanD/codexffmpeg",
                "306803927",
                m.ffmpeg.clone(),
                160 * MIB,
            ),
            _ => return Err(CONFIG.into()),
        };
        let asset = m
            .downloads
            .iter()
            .find(|item| item.file == name)
            .ok_or(CONFIG)?;
        if asset.url != format!("https://github.com/{repo}/releases/download/{tag}/{name}")
            || !name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
        {
            return Err(CONFIG.into());
        }
        let mut tmp = NamedTempFile::new_in(self.tmp).map_err(|_| DISK)?;
        let hash = if let Some(dir) = self.offline {
            let path = dir.join(name);
            if !path
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() <= limit)
            {
                return Err(MISSING_FILE.with(name));
            }
            let file = File::open(path).map_err(|_| READ_FAILED.with(name))?;
            self.copy(file, &mut tmp, limit, READING, name)?
        } else {
            (self.progress)(CONNECTING.with(name));
            let client = Client::builder()
                .user_agent(concat!(env!("PRODUCT"), "/", env!("CARGO_PKG_VERSION")))
                .https_only(true)
                .referer(false)
                .connect_timeout(Duration::from_secs(10))
                .timeout(Duration::from_secs(20))
                .redirect(Policy::custom(move |a| {
                    if a.previous().len() == 1 && redirect(a.url(), id) {
                        a.follow()
                    } else {
                        a.stop()
                    }
                }))
                .build()
                .map_err(|_| SECURE_CONNECTION)?;
            let response = client
                .get(&asset.url)
                .send()
                .map_err(|_| UNREACHABLE.with(name))?;
            if response.status() != 200 || response.content_length().is_some_and(|n| n > limit) {
                return Err(BAD_DOWNLOAD.with(name));
            }
            self.copy(response, &mut tmp, limit, DOWNLOADING, name)?
        };
        if asset.sha256 != hash {
            return Err(HASH_MISMATCH.with(name));
        }
        Ok(tmp)
    }

    fn extract(
        &self,
        file: NamedTempFile,
        prefix: &str,
        wanted: &[&'static str],
        staged: &mut Vec<(&'static str, NamedTempFile)>,
    ) -> Result<(), String> {
        let mut zip = ZipArchive::new(file.reopen().map_err(|_| DISK)?).map_err(|_| ARCHIVE)?;
        if zip.len() > 4096 {
            return Err(ARCHIVE.into());
        }
        let mut seen = HashSet::new();
        for i in 0..zip.len() {
            running(self.stop)?;
            let entry = zip.by_index_raw(i).map_err(|_| ARCHIVE)?;
            if entry.is_symlink()
                || entry.enclosed_name().is_none()
                || !zip_name(entry.name())
                || !seen.insert(entry.name().to_ascii_lowercase())
            {
                return Err(ARCHIVE.into());
            }
        }
        // Alleen programmatisch vastgelegde namen. Een ZIP-pad wordt nooit een doelpad.
        for &name in wanted {
            let mut entry = zip
                .by_name(&format!("{prefix}{name}"))
                .map_err(|_| ARCHIVE)?;
            if !entry.is_file() || entry.size() > MAX_EXE {
                return Err(ARCHIVE.into());
            }
            let mut dst = NamedTempFile::new_in(self.tmp).map_err(|_| DISK)?;
            let hash = self.copy(&mut entry, &mut dst, MAX_EXE, EXTRACTING, name)?;
            if hash != self.hashes[name] {
                return Err(EXTRACTED_HASH.with(name));
            }
            staged.push((name, dst));
        }
        Ok(())
    }
}

fn check_dir(install: &Path, tools: &Path) -> Result<(), String> {
    if !tools.symlink_metadata().is_ok_and(|m| m.is_dir())
        || tools.canonicalize().map_err(|_| UNSAFE)?.parent()
            != Some(install.canonicalize().map_err(|_| UNSAFE)?.as_path())
    {
        return Err(UNSAFE.into());
    }
    Ok(())
}

pub fn prepare(
    install: &Path,
    offline: Option<&Path>,
    stop: &AtomicBool,
    progress: impl Fn(String),
) -> Result<(), String> {
    running(stop)?;
    if !install.is_absolute() || !install.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return Err(UNSAFE.into());
    }
    let tools = install.join("tools");
    match fs::create_dir(&tools) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
        Err(_) => return Err(DISK.into()),
    }
    check_dir(install, &tools)?;
    let tmp = tempfile::Builder::new()
        .prefix("controle-")
        .tempdir_in(install)
        .map_err(|_| DISK)?;
    let setup = Setup {
        tmp: tmp.path(),
        offline,
        stop,
        progress: &progress,
        manifest: serde_json::from_str(include_str!("../installer/toolchain.json"))
            .map_err(|_| CONFIG)?,
        hashes: serde_json::from_str(include_str!("../installer/hashes.json"))
            .map_err(|_| CONFIG)?,
    };
    let mut missing = Vec::new();
    for name in EXES {
        let expected = setup.hashes.get(name).ok_or(CONFIG)?;
        let target = tools.join(name);
        match target.symlink_metadata() {
            Ok(meta) if !meta.is_file() => return Err(UNSAFE.into()),
            Ok(meta) if meta.len() <= MAX_EXE => {
                let file = File::open(target).map_err(|_| DISK)?;
                let hash = setup.copy(file, io::sink(), MAX_EXE, CHECKING, name)?;
                if hash == *expected {
                    continue;
                }
            }
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(DISK.into()),
            _ => {}
        }
        missing.push(name);
    }
    let mut staged = Vec::new();
    if missing.contains(&"yt-dlp.exe") {
        let sums = setup.fetch("SHA2-256SUMS")?;
        let sig = setup.fetch("SHA2-256SUMS.sig")?;
        let engine = setup.fetch("yt-dlp.exe")?;
        progress(SIGNATURE_CHECK.into());
        let hash = crate::update::verify_release(sums.path(), sig.path(), engine.path())?;
        if hash != setup.hashes["yt-dlp.exe"] {
            return Err(CONFIG.into());
        }
        staged.push(("yt-dlp.exe", engine));
    }
    if missing.contains(&"deno.exe") {
        let zip = setup.fetch("deno-x86_64-pc-windows-msvc.zip")?;
        setup.extract(zip, "", &["deno.exe"], &mut staged)?;
    }
    let ff: Vec<_> = missing
        .iter()
        .copied()
        .filter(|name| name.starts_with("ff"))
        .collect();
    if !ff.is_empty() {
        let package = format!("ffmpeg-{}-essentials_build", setup.manifest.ffmpeg);
        let zip = setup.fetch(&format!("{package}.zip"))?;
        setup.extract(zip, &format!("{package}/bin/"), &ff, &mut staged)?;
    }
    // Pas na volledige verificatie begint de korte, niet-onderbreekbare plaatsing.
    // Bij een bezet bestand zijn de eerdere vervangingen al afzonderlijk geldig.
    if staged.len() != missing.len() {
        return Err(CONFIG.into());
    }
    for (_, tmp) in &staged {
        tmp.as_file().sync_all().map_err(|_| DISK)?;
    }
    running(stop)?;
    check_dir(install, &tools)?;
    for (name, tmp) in staged {
        let dst = tools.join(name);
        let result = match dst.symlink_metadata() {
            Ok(meta) if meta.is_file() => tmp.persist(&dst),
            Err(e) if e.kind() == io::ErrorKind::NotFound => tmp.persist_noclobber(&dst),
            _ => return Err(UNSAFE.into()),
        };
        result.map_err(|_| PLACE_FAILED.with(name))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_expected_zip_paths_and_repositories() {
        for path in [
            "../deno.exe",
            "bin/../tool.exe",
            "/bin/",
            "C:/file",
            "a//b",
            "a\\b",
            "a. /b",
            "a./b",
        ] {
            assert!(!zip_name(path));
        }
        assert!(zip_name("ffmpeg-9.1-essentials_build/bin/ffmpeg.exe"));
        let raw = "https://release-assets.githubusercontent.com/github-production-release-asset/133442384/id";
        assert!(redirect(&Url::parse(raw).unwrap(), "133442384"));
        assert!(!redirect(&Url::parse(raw).unwrap(), "307260205"));
        assert!(!redirect(
            &Url::parse(&raw.replace("https:", "http:")).unwrap(),
            "133442384"
        ));
        assert!(!redirect(
            &Url::parse(&raw.replace(".com", ".com.example")).unwrap(),
            "133442384"
        ));
    }

    #[test]
    fn corrupted_package_and_cancel_leave_files_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path();
        fs::write(base.join("SHA2-256SUMS"), b"fout").unwrap();
        let stop = AtomicBool::new(true);
        assert_eq!(
            prepare(base, None, &stop, |_| {}).unwrap_err(),
            "Tool installation canceled."
        );
        assert!(!base.join("tools").exists());
        stop.store(false, Ordering::Release);
        assert!(
            prepare(base, Some(base), &stop, |_| {})
                .unwrap_err()
                .contains("SHA-256")
        );
        assert_eq!(fs::read_dir(base.join("tools")).unwrap().count(), 0);
    }

    #[test]
    fn offline_install_repair_and_no_replacement() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Path::new(env!("CARGO_MANIFEST_DIR")).join(".cache");
        let stop = AtomicBool::new(false);
        let install = dir.path();
        assert!(required(install));
        prepare(install, Some(&cache), &stop, |_| {}).unwrap();
        assert!(!required(install));
        let deno = install.join("tools/deno.exe");
        let original = deno.metadata().unwrap().modified().unwrap();
        let yt = install.join("tools/yt-dlp.exe");
        fs::write(&yt, b"kapot").unwrap();
        prepare(install, Some(&cache), &stop, |_| {}).unwrap();
        assert_eq!(deno.metadata().unwrap().modified().unwrap(), original);
        crate::update::verify_release(
            &cache.join("SHA2-256SUMS"),
            &cache.join("SHA2-256SUMS.sig"),
            &yt,
        )
        .unwrap();
    }

    #[test]
    #[ignore = "Downloads the five official files from GitHub"]
    fn online_install() {
        let dir = tempfile::tempdir().unwrap();
        prepare(dir.path(), None, &AtomicBool::new(false), |message| {
            eprintln!("{message}")
        })
        .unwrap();
        assert!(!required(dir.path()));
    }
}
