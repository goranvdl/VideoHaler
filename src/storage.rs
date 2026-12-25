use crate::i18n::tr;
use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Read, Write},
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    ptr::null_mut,
};
use tempfile::{NamedTempFile, TempDir};
use windows_sys::Win32::{
    Storage::FileSystem::{GetDiskFreeSpaceExW, MOVEFILE_WRITE_THROUGH, MoveFileExW},
    System::Com::CoTaskMemFree,
    UI::Shell::{FOLDERID_Downloads, SHGetKnownFolderPath},
};

pub fn wide(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain([0]).collect()
}
pub fn downloads() -> Option<PathBuf> {
    unsafe {
        let mut p = null_mut();
        let hr = SHGetKnownFolderPath(&FOLDERID_Downloads, 0, null_mut(), &mut p);
        if p.is_null() {
            return None;
        }
        let mut len = 0;
        while *p.add(len) != 0 {
            len += 1
        }
        let path = PathBuf::from(OsString::from_wide(std::slice::from_raw_parts(p, len)));
        CoTaskMemFree(p.cast());
        (hr >= 0).then_some(path)
    }
}
pub fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(parent)?;
    let mut tmp = NamedTempFile::new_in(parent)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}
fn wrong() -> &'static str {
    tr(
        "Unsafe or invalid media file. The task has stopped.",
        "Onveilig of ongeldig mediabestand. De taak is gestopt.",
    )
}

fn directory() -> &'static str {
    tr(
        "The destination folder is unavailable. Choose another folder.",
        "De doelmap is niet beschikbaar. Kies een andere map.",
    )
}
pub const FINAL: &[&str] = &["mp4", "mkv", "m4a", "mp3", "mka", "opus", "ogg", "flac"];
const INPUT: &[&str] = &[
    "unknown_video",
    "webm",
    "wav",
    "ts",
    "mov",
    "avi",
    "flv",
    "aac",
    "3gp",
    "m4v",
    "m4s",
    "mpg",
    "wmv",
    "asf",
    "vob",
    "m4b",
    "m2ts",
    "weba",
    "mpeg",
    "oga",
    "mpga",
];
pub fn validate(work: &Path, file: &Path) -> Result<(), String> {
    let ext = file
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let check = || -> Option<()> {
        if !file.is_absolute()
            || !(FINAL.contains(&ext.as_str()) || INPUT.contains(&ext.as_str()))
            || file.file_name()?.to_str()?.contains(':')
        {
            return None;
        }
        let info = fs::symlink_metadata(file).ok()?;
        if !info.is_file()
            || !work.symlink_metadata().ok()?.is_dir()
            || info.len() == 0
            || file.canonicalize().ok()?.parent()? != work.canonicalize().ok()?
        {
            return None;
        }
        let mut magic = [0; 2];
        File::open(file).ok()?.read_exact(&mut magic).ok()?;
        (magic != *b"MZ" && magic != *b"#!").then_some(())
    };
    check().ok_or_else(|| wrong().into())
}
pub fn space(dir: &Path, needed: u64) -> Result<(), String> {
    let mut free = 0u64;
    if unsafe { GetDiskFreeSpaceExW(wide(dir).as_ptr(), &mut free, null_mut(), null_mut()) } == 0 {
        return Err(directory().into());
    }
    if free < needed {
        return Err(tr(
            "Not enough disk space. Free up space or choose another folder.",
            "Onvoldoende schijfruimte. Maak ruimte vrij of kies een andere map.",
        )
        .into());
    }
    Ok(())
}
fn disk_error(e: io::Error) -> String {
    match e.raw_os_error() {
        Some(39 | 112) => tr(
            "The disk is full. Free up space or choose another folder.",
            "De schijf is vol. Maak ruimte vrij of kies een andere map.",
        ),
        Some(5 | 19 | 32) => tr(
            "The file is in use or you do not have write permission. Choose another folder.",
            "Geen schrijfrechten of het bestand is bezet. Kies een andere map.",
        ),
        _ => directory(),
    }
    .into()
}
pub fn destination(dir: &Path, managed: &[PathBuf]) -> Result<(), String> {
    if !dir.is_absolute()
        || !dir.is_dir()
        || wide(dir).len() > 210
        || dir.as_os_str().encode_wide().any(|u| u == 0)
    {
        return Err(directory().into());
    }
    let real = dir.canonicalize().map_err(disk_error)?;
    let lower = PathBuf::from(real.to_string_lossy().to_lowercase());
    if managed
        .iter()
        .filter_map(|m| m.canonicalize().ok())
        .any(|m| lower.starts_with(m.to_string_lossy().to_lowercase()))
        || real.components().any(|x| {
            x.as_os_str()
                .to_string_lossy()
                .to_ascii_lowercase()
                .starts_with(".videohaler-")
        })
    {
        return Err(tr(
            "Choose a folder outside the VideoHaler program folders.",
            "Kies een map buiten de programmamappen van VideoHaler.",
        )
        .into());
    }
    space(dir, 1024 * 1024)
}
pub fn workdir(dir: &Path, managed: &[PathBuf]) -> Result<TempDir, String> {
    destination(dir, managed)?;
    tempfile::Builder::new()
        .prefix(".videohaler-")
        .rand_bytes(16)
        .tempdir_in(dir)
        .map_err(disk_error)
}
pub fn safe_title(title: &str, budget: usize) -> String {
    let text: String = title
        .chars()
        .map(|c| {
            if c.is_control()
                || "<>:\"/\\|?*".contains(c)
                || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
            {
                ' '
            } else {
                c
            }
        })
        .collect();
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut remaining = budget.saturating_sub(1);
    let mut name: String = text
        .trim_matches([' ', '.'])
        .chars()
        .take_while(|c| {
            if let Some(len) = remaining.checked_sub(c.len_utf16()) {
                remaining = len;
                true
            } else {
                false
            }
        })
        .collect();
    name.truncate(name.trim_end_matches([' ', '.']).len());
    if name.is_empty() {
        return "Video".into();
    }
    let base = name.split('.').next().unwrap().trim_end().to_uppercase();
    if matches!(
        base.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CLOCK$" | "CONIN$" | "CONOUT$"
    ) || (["COM", "LPT"].iter().any(|p| base.starts_with(p))
        && base.chars().count() == 4
        && base.ends_with([
            '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '¹', '²', '³',
        ]))
    {
        name.insert(0, '_');
    }
    name
}
pub fn place(
    work: &Path,
    file: &Path,
    target: &Path,
    title: &str,
    managed: &[PathBuf],
) -> Result<PathBuf, String> {
    validate(work, file)?;
    let ext = file
        .extension()
        .and_then(|s| s.to_str())
        .ok_or_else(wrong)?;
    if !FINAL.contains(&ext) {
        return Err(wrong().into());
    }
    destination(target, managed)?;
    let stem = safe_title(title, 240 - wide(target).len() - 12);
    let tmp;
    let src = if work.parent() == Some(target) {
        file
    } else {
        let mut src = File::open(file).map_err(disk_error)?;
        let len = src.metadata().map_err(disk_error)?.len();
        space(target, len)?;
        let mut copy = NamedTempFile::new_in(target).map_err(disk_error)?;
        if io::copy(&mut src, &mut copy).map_err(disk_error)? != len {
            return Err(wrong().into());
        }
        copy.as_file().sync_all().map_err(disk_error)?;
        tmp = copy.into_temp_path();
        tmp.as_ref()
    };
    let from = wide(src);
    for n in 1..=99999 {
        let suffix = if n == 1 {
            String::new()
        } else {
            format!(" ({n})")
        };
        let path = target.join(format!("{stem}{suffix}.{ext}"));
        // Nooit MOVEFILE_REPLACE_EXISTING. Ook twee werkers die tegelijk eindigen zijn veilig.
        if unsafe { MoveFileExW(from.as_ptr(), wide(&path).as_ptr(), MOVEFILE_WRITE_THROUGH) } != 0
        {
            return Ok(path);
        }
        let e = io::Error::last_os_error();
        if e.kind() != io::ErrorKind::AlreadyExists {
            return Err(disk_error(e));
        }
    }
    Err(tr(
        "Too many files have this title. Choose another folder.",
        "Te veel bestanden met deze titel. Kies een andere map.",
    )
    .into())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_names() {
        for name in ["CON", "cOn.txt", "AUX", "LPT²", "COM9.blah"] {
            assert!(safe_title(name, 99).starts_with('_'))
        }
        assert_eq!(safe_title(" ..Zoë: 😀?. ", 90), "Zoë 😀");
        assert!(safe_title(&"🎞".repeat(900), 55).encode_utf16().count() <= 55);
        assert_eq!(safe_title("../..", 20), "Video")
    }
    #[test]
    fn no_escape_or_executable() {
        let dir = tempfile::tempdir().unwrap();
        let work = workdir(dir.path(), &[]).unwrap();
        for (root, name, data) in [
            (dir.path(), "a.mp4", "outside"),
            (work.path(), "a.exe", "file"),
            (work.path(), "a.mp4", "MZexe"),
            (work.path(), "nulbytes.m4a", ""),
        ] {
            let file = root.join(name);
            fs::write(&file, data).unwrap();
            assert!(validate(work.path(), &file).is_err());
        }
        assert!(destination(work.path(), &[dir.path().to_owned()]).is_err());
        assert!(space(dir.path(), u64::MAX).is_err());
    }
    #[test]
    fn simultaneous() {
        let dir = tempfile::tempdir().unwrap();
        thread_scope(dir.path());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
        assert!(dir.path().join("Zoë 😀 (2).mp4").is_file());
    }
    #[test]
    fn new_destination_after_failed_move_keeps_original() {
        let root = tempfile::tempdir().unwrap();
        let w = workdir(root.path(), &[]).unwrap();
        let file = w.path().join("result.mp4");
        fs::write(&file, b"testdata").unwrap();
        let target = root.path().join("Zoë 💾");
        assert!(place(w.path(), &file, &target, "CON", &[]).is_err());
        assert_eq!(fs::read(&file).unwrap(), b"testdata");
        fs::create_dir(&target).unwrap();
        let path = place(w.path(), &file, &target, "CON", &[]).unwrap();
        assert!(path.ends_with("_CON.mp4"));
        assert_eq!(fs::read(&path).unwrap(), b"testdata");
        assert!(
            place(w.path(), &file, &target, &"🎬".repeat(400), &[])
                .unwrap()
                .exists()
        );
    }
    fn thread_scope(dir: &Path) {
        std::thread::scope(|s| {
            for _ in 0..2 {
                s.spawn(|| {
                    let w = workdir(dir, &[]).unwrap();
                    let f = w.path().join("file.mp4");
                    fs::write(&f, b"test").unwrap();
                    place(w.path(), &f, dir, "Zoë 😀", &[]).unwrap()
                });
            }
        });
    }
}
