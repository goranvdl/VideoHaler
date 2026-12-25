//! Uitzonderingspaden in de productieadapter en echte Windows Job Objects.
use std::{
    fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};
use tempfile::{TempDir, tempdir};
use videohaler::{
    engine::{self, Event, Mode, Outcome, Tools},
    i18n::tr,
    process::{self, Timeout},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::Threading::{CREATE_NO_WINDOW, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
};

struct Fixture {
    root: TempDir,
    tools: Tools,
}

impl Fixture {
    fn new() -> Self {
        let root = tempdir().unwrap();
        let dir = root.path().join("gereedschap Zoë");
        fs::create_dir(&dir).unwrap();
        let ytdlp = dir.join("yt-dlp.exe");
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/process.rs");
        let status = Command::new("rustc")
            .arg(source)
            .args(["--edition=2024", "-C", "target-feature=+crt-static", "-o"])
            .arg(&ytdlp)
            .status()
            .unwrap();
        assert!(status.success());
        for name in ["ffprobe.exe", "ffmpeg.exe"] {
            fs::copy(&ytdlp, dir.join(name)).unwrap();
        }
        fs::write(root.path().join("bron0.mp4"), b"bestaand bestand").unwrap();
        Self {
            root,
            tools: Tools { ytdlp, dir },
        }
    }

    fn work(&self, scenario: &str) -> PathBuf {
        let work = self.root.path().join(scenario);
        fs::create_dir(&work).unwrap();
        fs::write(work.join("scenario"), scenario).unwrap();
        work
    }

    fn engine(
        &self,
        work: &Path,
        stop: &AtomicBool,
        log: &mut Vec<Event>,
    ) -> Result<Outcome, String> {
        engine::run(
            &self.tools,
            work,
            "https://example.invalid/test?a=1&sig=TESTTOKEN#fragment",
            Mode::Video,
            None,
            None,
            stop,
            &mut |event| log.push(event),
        )
    }

    fn intact(&self) {
        assert_eq!(
            fs::read(self.root.path().join("bron0.mp4")).unwrap(),
            b"bestaand bestand"
        );
    }
}

fn alive(path: &Path) -> bool {
    let pid: u32 = fs::read_to_string(path).unwrap().parse().unwrap();
    // De PID is uitsluitend afkomstig uit deze proef. Er wordt alleen gewacht.
    unsafe {
        let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if handle.is_null() {
            assert_eq!(std::io::Error::last_os_error().raw_os_error(), Some(87));
            return false;
        }
        let result = WaitForSingleObject(handle, 0);
        CloseHandle(handle);
        assert!(matches!(result, WAIT_OBJECT_0 | WAIT_TIMEOUT));
        result == WAIT_TIMEOUT
    }
}

fn assert_tree_closed(work: &Path) {
    for pid in ["parent.pid", "child.pid"] {
        assert!(!alive(&work.join(pid)), "{pid} is nog actief");
    }
}

#[test]
fn cancellation_stops_only_its_own_tree() {
    let fixture = Fixture::new();
    let control = fixture.work("control");
    // Dezelfde executable blijft buiten het Job Object als onafhankelijke controlegroep.
    let mut separate = Command::new(&fixture.tools.ytdlp)
        .arg("fixture-child")
        .current_dir(control)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .unwrap();
    for (scenario, phase) in [
        ("metadata", tr("Fetching information", "Informatie ophalen")),
        ("transfer", tr("Downloading video", "Video downloaden")),
        ("merge", tr("Merging", "Samenvoegen")),
    ] {
        let work = fixture.work(scenario);
        let stop = AtomicBool::new(false);
        let mut events = Vec::new();
        let error = thread::scope(|scope| {
            scope.spawn(|| {
                let start = Instant::now();
                while !work.join("ready").exists() || !work.join("child.pid").exists() {
                    assert!(
                        start.elapsed() < Duration::from_secs(8),
                        "Testproces niet gestart: {scenario}"
                    );
                    thread::sleep(Duration::from_millis(10));
                }
                assert!(alive(&work.join("child.pid")));
                stop.store(true, Ordering::Release);
            });
            fixture.engine(&work, &stop, &mut events).unwrap_err()
        });
        assert!(
            error.starts_with(tr("Cancelled", "Geannuleerd")),
            "{scenario}: {error}"
        );
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::Stage(s) if s == phase))
        );
        assert_tree_closed(&work);
        fixture.intact();
        assert!(separate.try_wait().unwrap().is_none());
    }
    separate.kill().unwrap();
    separate.wait().unwrap();
}

#[test]
fn timeout_or_early_exit_closes_inherited_pipes() {
    let fixture = Fixture::new();
    let stop = AtomicBool::new(false);
    for case in ["timeout", "orphan", "flood"] {
        let work = fixture.work(case);
        let before = Instant::now();
        let timeout = if case == "timeout" {
            Timeout::Idle(2)
        } else {
            Timeout::Fixed(5)
        };
        let result = process::run(
            &fixture.tools.ytdlp,
            &[],
            &work,
            &stop,
            timeout,
            &mut |_| {},
        );
        assert!(before.elapsed() < Duration::from_secs(8));
        match case {
            "timeout" => assert!(result.unwrap_err().contains(tr("Timeout", "Time-out"))),
            "orphan" => assert!(!result.unwrap().success),
            _ => {
                let output = result.unwrap();
                assert!(output.success);
                assert!(output.stdout.len() > 1_000_000);
                assert_eq!(output.stderr.len(), 65536);
                continue;
            }
        }
        assert_tree_closed(&work);
    }
}

#[test]
fn progress_or_file_notification_is_never_success_by_itself() {
    let fixture = Fixture::new();
    for (scenario, expected) in [
        ("bad-info", tr("source information", "broninformatie")),
        ("bad-probe", tr("media file", "mediabestand")),
        ("exit-after-100", tr("failed", "mislukt")),
        ("outside", tr("media file", "mediabestand")),
        ("empty", tr("media file", "mediabestand")),
        ("executable", tr("media file", "mediabestand")),
        ("diskfull", tr("disk is full", "schijf is vol")),
        ("denied", tr("write permission", "schrijfrechten")),
        (
            "merge-fails",
            tr("Merging failed", "Samenvoegen is mislukt"),
        ),
    ] {
        let work = fixture.work(scenario);
        let mut log = Vec::new();
        let error = fixture
            .engine(&work, &AtomicBool::new(false), &mut log)
            .unwrap_err();
        assert!(error.contains(expected), "{scenario}: {error}");
        assert!(!error.contains("TESTTOKEN"));
        assert!(!format!("{log:?}").contains("TESTTOKEN"));
        if scenario != "bad-info" {
            assert!(log.iter().any(|v| matches!(
                v,
                Event::Progress {
                    bytes: 10,
                    total: Some(10),
                    ..
                }
            )));
        }
        assert_eq!(
            work.join("probe.called").exists(),
            matches!(scenario, "bad-probe" | "merge-fails")
        );
        assert_eq!(
            work.join("merge.called").exists(),
            scenario == "merge-fails"
        );
        fixture.intact();
    }
}
