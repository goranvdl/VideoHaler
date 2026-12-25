use super::*;
use tempfile::tempdir;

const CURRENT: &str = "2026.12.12";
const PREVIOUS: &str = "2026.12.06";
const OLDER_SETUP: &str = "2026.11.23";

fn project() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn base() -> PathBuf {
    project().join("tools/yt-dlp.exe")
}

fn current() -> Package {
    Package {
        manifest: include_bytes!("../../tests/update/SHA2-256SUMS").to_vec(),
        signature: include_bytes!("../../tests/update/SHA2-256SUMS.sig").to_vec(),
        binary: fs::read(base()).expect("Download the pinned tools first."),
    }
}

#[test]
fn strict_versions() {
    for bad in [
        "..",
        "2026.03",
        "2026.1.1",
        "2026.02.29",
        "2026.12.12/evil",
        "v2026.12.12",
        "2026.12.12-nightly",
        "2026.12.12:stream",
    ] {
        assert!(version_key(bad).is_none());
    }
    assert!(version_key("2024.02.29").is_some());
    assert!(version_key("2026.12.12.10") > version_key("2026.12.12.2"));
    assert!(version_key(CURRENT) > version_key(PREVIOUS));
}

#[test]
fn offline_check_cooldown_and_bad_state() {
    let tmp = tempdir().unwrap();
    let mut m = Manager::open(tmp.path(), &base(), CURRENT);
    assert!(m.due());
    m.state.last_check = Some(now());
    m.save(&m.state).unwrap();
    let mut reopened = Manager::open(tmp.path(), &base(), CURRENT);
    assert!(!reopened.due());
    reopened.state.last_check = Some(now() - 86400);
    assert!(reopened.due());
    fs::write(m.root.join(STATE), b"malformed").unwrap();
    let m = Manager::open(tmp.path(), &base(), CURRENT);
    assert_eq!(m.engine(), base());
    assert!(!m.notice().is_empty());
}

#[test]
fn invalid_binary_and_downgrade_never_stage() {
    let tmp = tempdir().unwrap();
    let mut m = Manager::open(tmp.path(), &base(), PREVIOUS);
    assert!(m.stage(OLDER_SETUP, current()).is_err());
    assert!(m.stage("../../escape", current()).is_err());
    let mut corrupt = current();
    corrupt.binary[12] ^= 1;
    assert!(m.stage(CURRENT, corrupt).is_err());
    let mut unsigned = current();
    unsigned.signature.truncate(20);
    assert!(m.stage(CURRENT, unsigned).is_err());
    assert!(!m.pending());
    assert_eq!(m.engine(), base());
    assert!(!m.root.join(CURRENT).exists());
}

#[test]
fn real_download_probe_activation_and_setup_upgrade() {
    let tmp = tempdir().unwrap();
    // Simuleer alleen het versienummer van een oudere setup. De aangeboden
    // update, de bestandscontroles en alle subprocessen zijn echt.
    let mut m = Manager::open(tmp.path(), &base(), PREVIOUS);
    assert!(m.stage("2026.12.13", current()).is_err());
    assert!(!m.pending());
    m.stage(CURRENT, current()).unwrap();
    assert!(m.pending());
    assert_eq!(m.version(), PREVIOUS);
    let mut m = Manager::open(tmp.path(), &base(), PREVIOUS);
    assert!(m.pending());
    m.activate().unwrap();
    assert_eq!(m.version(), CURRENT);
    assert_ne!(m.engine(), base());
    assert!(!m.recover().unwrap());
    let m = Manager::open(tmp.path(), &base(), CURRENT);
    assert_eq!(m.version(), CURRENT);
    assert_eq!(m.verified_engine().unwrap(), base());
    assert!(!m.can_rollback());
    let newer = Manager::open(tmp.path(), &base(), "2027.01.01");
    assert_eq!(newer.engine(), base());
}

#[test]
fn interrupted_or_damaged_activation_keeps_verified_base() {
    let tmp = tempdir().unwrap();
    let mut m = Manager::open(tmp.path(), &base(), CURRENT);
    let future = "2027.01.01";
    let incomplete = m.root.join(future);
    fs::create_dir_all(&incomplete).unwrap();
    fs::write(incomplete.join(BINARY), b"not executable").unwrap();
    m.state.pending = Some(future.into());
    m.save(&m.state).unwrap();
    let mut m = Manager::open(tmp.path(), &base(), CURRENT);
    assert!(!m.pending());
    assert_eq!(m.engine(), base());
    m.state.active = Some(future.into());
    m.state.previous = Some(CURRENT.into());
    m.save(&m.state).unwrap();
    let m = Manager::open(tmp.path(), &base(), CURRENT);
    assert!(!m.can_rollback());
    assert_eq!(m.state.blocked.as_deref(), Some(future));
    assert_eq!(m.engine(), base());
    assert_eq!(m.notice(), format!("Restored yt-dlp {CURRENT}."));
}

fn with_previous(dir: &Path) -> Manager {
    let previous = Package {
        manifest: include_bytes!("../../tests/update/2026.12.06/SHA2-256SUMS").to_vec(),
        signature: include_bytes!("../../tests/update/2026.12.06/SHA2-256SUMS.sig").to_vec(),
        binary: fs::read(project().join(".cache/updater/2026.12.06/yt-dlp.exe"))
            .expect("Use tests/update/test-updates.ps1 to download the second version."),
    };
    let mut m = Manager::open(dir, &base(), OLDER_SETUP);
    m.stage(PREVIOUS, previous).unwrap();
    m.activate().unwrap();
    assert_eq!(m.version(), PREVIOUS);
    m
}

#[test]
#[ignore = "Requires a second signed release from tests/update/test-updates.ps1"]
fn two_releases() {
    let tmp = tempdir().unwrap();
    let mut m = with_previous(tmp.path());
    let previous = m.verified_engine().unwrap();
    m.stage(CURRENT, current()).unwrap();
    for file in [SUMS, SIGNATURE, BINARY] {
        fs::copy(
            m.root.join(PREVIOUS).join(file),
            m.root.join(CURRENT).join(file),
        )
        .unwrap();
    }
    assert!(m.activate().is_err());
    assert_eq!(m.verified_engine().unwrap(), previous);
    m.stage(CURRENT, current()).unwrap();
    m.activate().unwrap();
    assert_eq!(m.version(), CURRENT);
    let mut m = Manager::open(tmp.path(), &base(), OLDER_SETUP);
    assert_eq!(m.version(), CURRENT);
    m.rollback().unwrap();
    assert_eq!(m.verified_engine().unwrap(), previous);
    m.stage(CURRENT, current()).unwrap();
    m.activate().unwrap();
    fs::write(m.engine(), b"broken binary").unwrap();
    assert!(m.verified_engine().is_err());
    let m = Manager::open(tmp.path(), &base(), OLDER_SETUP);
    assert_eq!(m.verified_engine().unwrap(), previous);
    assert_eq!(m.version(), PREVIOUS);
    assert_eq!(m.state.blocked.as_deref(), Some(CURRENT));
}

#[test]
#[ignore = "Explicit online check via tests/update/test-updates.ps1 -Online"]
fn github_round_trip() {
    let tmp = tempdir().unwrap();
    let mut m = with_previous(tmp.path());
    assert!(m.check().unwrap());
    assert!(!m.due());
    assert_eq!(m.version(), PREVIOUS);
    m.activate().unwrap();
    eprintln!("Activated official stable release {}", m.version());
    assert!(version_key(m.version()) > version_key(PREVIOUS));
    m.rollback().unwrap();
    assert_eq!(m.version(), PREVIOUS);
}
