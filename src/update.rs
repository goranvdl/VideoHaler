//! De UI houdt één beheerder aan. Controleren mag tijdens een download, wisselen
//! gebeurt op de achtergrond onder de startblokkade van de wachtrij.
mod github;
mod probe;
mod verify;

use crate::storage::atomic_write;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
pub use verify::verify_release;
use verify::{MAX_EXE, check_binary, read_file, regular, signed_hash};

const BINARY: &str = "yt-dlp.exe";
const SUMS: &str = "SHA2-256SUMS";
const SIGNATURE: &str = "SHA2-256SUMS.sig";
const STATE: &str = "active.json";
const STORAGE: &str =
    "Kan de lokale updatemap niet veilig bijwerken. Controleer ruimte en rechten.";
const INVALID: &str = "Ongeldige of oudere update geweigerd.";

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// Alleen stabiele datumnamen zijn bruikbaar als mapnaam. Vergelijk ook revisies numeriek.
fn version_key(version: &str) -> Option<(u16, u8, u8, u32)> {
    if !version.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return None;
    }
    let mut parts = version.split('.');
    let y = parts.next()?.parse::<u16>().ok()?;
    let m = parts.next()?.parse::<u8>().ok()?;
    let d = parts.next()?.parse::<u8>().ok()?;
    let mut expected = format!("{y:04}.{m:02}.{d:02}");
    let rev = if let Some(rev) = parts.next() {
        let n = rev.parse::<u32>().ok()?;
        expected.push_str(&format!(".{n}"));
        n
    } else {
        0
    };
    let leap = y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    (expected == version && y >= 2020 && d > 0 && d <= days).then_some((y, m, d, rev))
}

struct Package {
    manifest: Vec<u8>,
    signature: Vec<u8>,
    binary: Vec<u8>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct State {
    active: Option<String>,
    previous: Option<String>,
    pending: Option<String>,
    // Na herstel dezelfde defecte versie niet steeds opnieuw activeren.
    blocked: Option<String>,
    last_check: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct Manager {
    root: PathBuf,
    base: PathBuf,
    base_version: String,
    current: PathBuf,
    state: State,
    notice: String,
    // Koppel ook tijdens het wachten op een vrije wachtrij de geteste versie aan de
    // geteste bytes. Een andere, op zichzelf geldig ondertekende release is geen vervanger.
    tested: BTreeMap<String, String>,
}

impl Manager {
    pub fn open(data: &Path, base_exe: &Path, base_version: &str) -> Self {
        let mut manager = Self {
            root: data.join("engines"),
            base: base_exe.to_owned(),
            base_version: base_version.to_owned(),
            current: base_exe.to_owned(),
            state: State::default(),
            notice: String::new(),
            tested: BTreeMap::new(),
        };
        if let Err(message) = manager.load() {
            manager.notice = message;
        }
        manager
    }

    fn load(&mut self) -> Result<(), String> {
        let path = self.root.join(STATE);
        if !path.exists() {
            return Ok(());
        }
        if !regular(&self.root, true) || !regular(&path, false) {
            return Err(STORAGE.into());
        }
        let mut state: State = serde_json::from_slice(&read_file(&path, 8192)?).map_err(
            |_| "Lokale updategegevens zijn beschadigd. De meegeleverde versie is actief.",
        )?;
        let base_key = version_key(&self.base_version);
        if let Some(active) = &state.active {
            if version_key(active) <= base_key {
                state.active = None;
                state.previous = None;
                self.notice = "De meegeleverde versie van yt-dlp is actief.".into();
            } else {
                self.current = self.root.join(active).join(BINARY);
            }
        }
        if let Some(active) = &state.active {
            if !state
                .previous
                .as_deref()
                .is_some_and(|p| version_key(p) >= base_key && version_key(p) < version_key(active))
            {
                state.previous = Some(self.base_version.clone());
            }
        } else {
            state.previous = None;
        }
        if state.pending.as_deref().and_then(version_key)
            <= state.active.as_deref().and_then(version_key).or(base_key)
        {
            state.pending = None;
        }
        self.state = state;
        self.recover()?;
        // Na een onderbroken wissel is eerst de oude versie hersteld. Een eventuele
        // klaargezette versie wordt opnieuw volledig getest vóór hervatting.
        if let Some(pending) = self.state.pending.clone()
            && self.test(&pending).is_err()
        {
            self.state.pending = None;
            self.notice =
                "Onvolledige update overgeslagen. De huidige versie blijft actief.".into();
            self.save(&self.state)?;
        }
        Ok(())
    }

    fn save(&self, state: &State) -> Result<(), String> {
        fs::create_dir_all(&self.root).map_err(|_| STORAGE)?;
        let path = self.root.join(STATE);
        if !regular(&self.root, true) || (path.exists() && !regular(&path, false)) {
            return Err(STORAGE.into());
        }
        let data = serde_json::to_vec(state).map_err(|_| STORAGE)?;
        atomic_write(&path, &data).map_err(|_| STORAGE.into())
    }

    pub fn version(&self) -> &str {
        self.state.active.as_deref().unwrap_or(&self.base_version)
    }

    pub fn engine(&self) -> &Path {
        &self.current
    }

    pub fn notice(&self) -> &str {
        &self.notice
    }

    pub fn last_check(&self) -> Option<u64> {
        self.state.last_check
    }

    pub fn due(&self) -> bool {
        self.last_check()
            .is_none_or(|t| now().saturating_sub(t) >= 86400)
    }

    pub fn pending(&self) -> bool {
        self.state.pending.is_some()
    }

    pub fn can_rollback(&self) -> bool {
        self.state.active.is_some()
    }

    fn verified(&self, version: &str) -> Result<(PathBuf, String), String> {
        if version == self.base_version {
            if !self.base.symlink_metadata().is_ok_and(|m| m.is_file()) {
                return Err("yt-dlp ontbreekt. Voer de installatie opnieuw uit.".into());
            }
            let hashes: serde_json::Value =
                serde_json::from_str(include_str!("../installer/hashes.json"))
                    .map_err(|_| INVALID)?;
            let hash = hashes[BINARY].as_str().ok_or(INVALID)?;
            check_binary(&read_file(&self.base, MAX_EXE)?, hash)?;
            return Ok((self.base.clone(), hash.to_owned()));
        }
        if version_key(version) <= version_key(&self.base_version) {
            return Err(INVALID.into());
        }
        let dir = self.root.join(version);
        if !regular(&self.root, true)
            || !regular(&dir, true)
            || [SUMS, SIGNATURE, BINARY]
                .iter()
                .any(|name| !regular(&dir.join(name), false))
        {
            return Err(STORAGE.into());
        }
        let path = dir.join(BINARY);
        let hash = verify_release(&dir.join(SUMS), &dir.join(SIGNATURE), &path)?;
        if self
            .tested
            .get(version)
            .is_some_and(|expected| expected != &hash)
        {
            return Err("De versie van yt-dlp is na de controle veranderd.".into());
        }
        Ok((path, hash))
    }

    pub fn verified_engine(&self) -> Result<PathBuf, String> {
        self.verified(self.version()).map(|(path, _)| path)
    }

    fn test(&mut self, version: &str) -> Result<PathBuf, String> {
        let (path, hash) = self.verified(version)?;
        probe::compatibility(
            &path,
            version,
            self.base.parent().ok_or(STORAGE)?,
            &self.root,
        )?;
        self.tested.insert(version.to_owned(), hash);
        Ok(path)
    }

    /// Registreer ook mislukte pogingen om herhaald contact bij netwerkfouten te vermijden.
    pub fn check(&mut self) -> Result<bool, String> {
        self.state.last_check = Some(now());
        self.save(&self.state)?;
        let github = github::Github::new()?;
        let version = github.latest()?;
        if version_key(&version) <= version_key(self.version()) {
            self.notice = "Er is geen nieuwere downloadengine beschikbaar.".into();
            return Ok(false);
        }
        if self.state.blocked.as_deref().and_then(version_key) >= version_key(&version) {
            self.notice =
                "De teruggezette versie blijft actief tot een nieuwere update verschijnt.".into();
            return Ok(false);
        }
        let package = github.download(&version)?;
        self.stage(&version, package)?;
        Ok(true)
    }

    fn stage(&mut self, version: &str, package: Package) -> Result<(), String> {
        if version_key(version) <= version_key(self.version()) {
            return Err(INVALID.into());
        }
        let hash = signed_hash(&package.manifest, &package.signature)?;
        check_binary(&package.binary, &hash)?;
        let dir = self.root.join(version);
        fs::create_dir_all(&self.root).map_err(|_| STORAGE)?;
        if !regular(&self.root, true) {
            return Err(STORAGE.into());
        }
        fs::create_dir_all(&dir).map_err(|_| STORAGE)?;
        if !regular(&dir, true) {
            return Err(STORAGE.into());
        }
        for (name, data) in [
            (SUMS, &package.manifest),
            (SIGNATURE, &package.signature),
            (BINARY, &package.binary),
        ] {
            let path = dir.join(name);
            if path.exists() && !regular(&path, false) {
                return Err(STORAGE.into());
            }
            atomic_write(&path, data).map_err(|_| STORAGE)?;
        }
        self.test(version)?;
        let mut next = self.state.clone();
        next.pending = Some(version.into());
        self.save(&next)?;
        self.state = next;
        self.notice = "Update gecontroleerd. De wissel volgt zodra de wachtrij vrij is.".into();
        Ok(())
    }

    pub fn activate(&mut self) -> Result<(), String> {
        let Some(version) = self.state.pending.clone() else {
            return Ok(());
        };
        let path = match self.verified(&version) {
            Ok((path, _)) => path,
            Err(message) => {
                self.state.pending = None;
                self.save(&self.state)?;
                return Err(message);
            }
        };
        let mut next = self.state.clone();
        next.previous = Some(self.version().to_owned());
        next.active = next.pending.take();
        next.blocked = None;
        self.save(&next)?;
        self.state = next;
        self.current = path;
        self.notice = format!("yt-dlp {version} is actief.");
        Ok(())
    }

    pub fn rollback(&mut self) -> Result<(), String> {
        if !self.can_rollback() {
            return Err("Er is geen eerdere versie beschikbaar.".into());
        }
        let base = self.base_version.clone();
        let previous = self.state.previous.clone().unwrap_or_else(|| base.clone());
        let (version, path) = match self.test(&previous) {
            Ok(path) => (previous, path),
            Err(_) if previous != base => (base.clone(), self.test(&base)?),
            Err(error) => return Err(error),
        };
        let mut next = self.state.clone();
        next.blocked = next.active.take();
        if version != self.base_version {
            next.active = Some(version.clone());
            next.previous = Some(self.base_version.clone());
        } else {
            next.previous = None;
        }
        next.pending = None;
        self.save(&next)?;
        self.current = path;
        self.state = next;
        self.notice = format!("yt-dlp {version} is hersteld.");
        Ok(())
    }

    /// Een mislukte webaanvraag alleen is geen reden om terug te zetten.
    pub fn recover(&mut self) -> Result<bool, String> {
        let version = self.version().to_owned();
        if !self.can_rollback() || self.test(&version).is_ok() {
            return Ok(false);
        }
        if let Err(error) = self.rollback() {
            // Ook bij een volle schijf nooit verder met de afgekeurde versie.
            self.state.active = None;
            self.state.pending = None;
            self.state.previous = None;
            self.current = self.base.clone();
            return Err(error);
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests;
