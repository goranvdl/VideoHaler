use crate::{
    engine::Mode,
    i18n::{Language, tr},
    storage,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
pub const LIMITS: [Option<u32>; 5] = [None, Some(2160), Some(1440), Some(1080), Some(720)];
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    Windows,
    Licht,
    Donker,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Options {
    pub folder: PathBuf,
    pub mode: Mode,
    pub limit: Option<u32>,
}
impl Options {
    pub fn format(&self) -> &'static str {
        match self.mode {
            Mode::Video => "MP4",
            Mode::M4a => "M4A",
            Mode::Mp3 => "MP3",
            Mode::Original => tr("Original", "Origineel"),
        }
    }
    pub fn quality(&self) -> String {
        self.limit.map_or_else(
            || tr("Best quality", "Beste kwaliteit").into(),
            |l| format!("{} {l}p", tr("Up to", "Maximaal")),
        )
    }
    pub fn equivalent(&self, other: &Self) -> bool {
        self.mode == other.mode
            && (self.mode != Mode::Video || self.limit == other.limit)
            && self.folder.to_string_lossy().to_lowercase()
                == other.folder.to_string_lossy().to_lowercase()
    }
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub schema: u32,
    pub language: Language,
    pub output: Options,
    pub audio: Mode,
    pub theme: Theme,
    pub auto_paste: bool,
    pub auto_update: bool,
    pub workers: usize,
    pub window: Option<[f32; 4]>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            schema: 1,
            language: Language::default(),
            output: Options {
                folder: storage::downloads().unwrap_or_default(),
                mode: Mode::Video,
                limit: None,
            },
            audio: Mode::M4a,
            theme: Theme::Windows,
            auto_paste: true,
            auto_update: true,
            workers: 2,
            window: None,
        }
    }
}
impl Settings {
    pub fn load(data: &Path) -> (Self, String) {
        let file = data.join("settings.json");
        if !file.exists() {
            return (Self::default(), String::new());
        }
        if let Some(s) = std::fs::read(file)
            .ok()
            .filter(|b| b.len() < 32768)
            .and_then(|b| serde_json::from_slice::<Self>(&b).ok())
            && s.schema == 1
            && LIMITS.contains(&s.output.limit)
            && (1..=4).contains(&s.workers)
            && s.audio != Mode::Video
            && s.output.folder.is_absolute()
        {
            return (s, String::new());
        }
        let s = Self::default();
        let _ = s.save(data);
        (
            s,
            tr(
                "Could not read settings. Defaults have been restored.",
                "Instellingen konden niet worden gelezen. De standaardwaarden zijn hersteld.",
            )
            .into(),
        )
    }
    pub fn save(&self, data: &Path) -> std::io::Result<()> {
        storage::atomic_write(
            &data.join("settings.json"),
            &serde_json::to_vec_pretty(self)?,
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn language_migration_and_roundtrip() {
        let d = tempfile::tempdir().unwrap();
        let file = d.path().join("settings.json");
        let mut prefs = Settings {
            workers: 4,
            ..Default::default()
        };
        prefs.output.folder = d.path().to_owned();
        assert_eq!(prefs.language, Language::English);
        let mut old = serde_json::to_value(&prefs).unwrap();
        old.as_object_mut().unwrap().remove("language");
        std::fs::write(&file, old.to_string()).unwrap();
        assert_eq!(Settings::load(d.path()), (prefs.clone(), String::new()));
        for lang in [Language::Dutch, Language::English] {
            prefs.language = lang;
            prefs.save(d.path()).unwrap();
            assert_eq!(Settings::load(d.path()), (prefs.clone(), String::new()));
        }
        old["language"] = "unknown".into();
        std::fs::write(file, old.to_string()).unwrap();
        assert_eq!(Settings::load(d.path()), (prefs, String::new()));
    }
    #[test]
    fn corrupt() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("settings.json");
        std::fs::write(&p, "{testtoken").unwrap();
        let (mut prefs, msg) = Settings::load(d.path());
        assert!(!msg.is_empty());
        assert!(!std::fs::read_to_string(p).unwrap().contains("testtoken"));
        prefs.auto_update = false;
        prefs.output.folder = d.path().join("Zoë 💾");
        prefs.save(d.path()).unwrap();
        assert_eq!(prefs, Settings::load(d.path()).0);
    }
}
