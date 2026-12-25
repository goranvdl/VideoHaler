//! De productieadapter, echte Windows-binaries en eigen testbeelden op loopback.
//! De tijdelijke map en server bestaan alleen tijdens deze integratietest.
use serde_json::Value;
use std::{
    fs,
    io::{self, BufRead, BufReader, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
use tempfile::TempDir;
use videohaler::{
    engine::{self, Choice, Event, Mode, Outcome, Tools},
    i18n::tr,
    storage,
};

struct Server {
    address: SocketAddr,
    worker: Option<thread::JoinHandle<()>>,
    requests: Arc<Mutex<Vec<String>>>,
    files: TempDir,
    tools: Tools,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = TcpStream::connect(self.address);
        if let Some(worker) = self.worker.take() {
            worker.join().unwrap();
        }
    }
}

fn respond(mut stream: TcpStream, dir: &Path, history: &Mutex<Vec<String>>) -> io::Result<bool> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new(&stream);
    let mut first = String::new();
    if reader.read_line(&mut first)? == 0 {
        return Ok(false);
    }
    for line in reader.lines() {
        if line?.is_empty() {
            break;
        }
    }
    let request = first.split_whitespace().nth(1).unwrap_or("/");
    let first_try = {
        let mut history = history.lock().unwrap();
        let first = history.iter().all(|previous| previous != request);
        history.push(request.to_string());
        first
    };
    let file = request
        .split('?')
        .next()
        .unwrap_or("")
        .trim_start_matches('/');
    let status = match file {
        "herstel.mp4" if first_try => "403 Forbidden",
        "403.mp4" => "403 Forbidden",
        "429.mp4" => "429 Too Many Requests",
        _ => "200 OK",
    };
    let kind = match file {
        "test.mpd" | "live.mpd" => "application/dash+xml",
        "toon.m4a" => "audio/mp4",
        "lijst.rss" => "application/rss+xml",
        "download" => "application/octet-stream",
        "kopie.mkv" => "video/x-matroska",
        _ => "video/mp4",
    };
    let body = match file {
        "403.mp4" | "429.mp4" => Vec::new(),
        "lijst.rss" => {
            let here = stream.local_addr()?;
            format!(
                r#"<?xml version="1.0"?><rss version="2.0"><channel>
                <title>Lokale afspeellijst</title>
                <item><title>Een</title><link>http://{here}/lijst1.mp4</link></item>
                <item><title>Twee</title><link>http://{here}/lijst2.mp4</link></item>
                </channel></rss>"#
            )
            .into_bytes()
        }
        "onbekend.mp4" | "herstel.mp4" | "download" => fs::read(dir.join("clip.mp4"))?,
        "clip.mp4" | "hd.mp4" | "hq.mp4" | "test.mpd" | "live.mpd" | "toon.m4a" | "stil.mp4"
        | "verticaal.mp4" | "kopie.mkv" | "leeg.mp4" | "ongeldig.mp4" => fs::read(dir.join(file))?,
        _ => {
            stream.write_all(b"HTTP/1.1 404 Not Found\r\nConnection: close\r\n\r\n")?;
            return Ok(true);
        }
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Type: {kind}\r\n"
    )?;
    if file != "onbekend.mp4" {
        write!(stream, "Content-Length: {}\r\n", body.len())?;
    }
    stream.write_all(b"\r\n")?;
    if first.starts_with("GET ") {
        stream.write_all(&body)?;
    }
    Ok(true)
}

impl Server {
    fn start() -> Self {
        Self::with_tools(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools"))
    }
    fn with_tools(dir: PathBuf) -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let tools = Tools {
            ytdlp: dir.join("yt-dlp.exe"),
            dir,
        };
        let files = tempfile::tempdir().unwrap();
        let create = Command::new("pwsh")
            .args(["-NoProfile", "-NonInteractive", "-File"])
            .arg(root.join("scripts/media-fixtures.ps1"))
            .arg("-Tools")
            .arg(&tools.dir)
            .arg("-Out")
            .arg(files.path())
            .status()
            .unwrap();
        assert!(create.success());
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let log = requests.clone();
        let path = files.path().to_owned();
        let worker = thread::spawn(move || {
            for incoming in listener.incoming().flatten() {
                if let Ok(false) = respond(incoming, &path, &log) {
                    break;
                }
            }
        });
        Self {
            address,
            worker: Some(worker),
            requests,
            files,
            tools,
        }
    }

    fn task(&self, name: &str, mode: Mode, cap: Option<u32>) -> Task<'_> {
        Task {
            server: self,
            name: name.to_owned(),
            mode,
            cap,
            work: tempfile::Builder::new()
                .prefix("Zoë 🙂 ")
                .tempdir()
                .unwrap(),
            events: Vec::new(),
        }
    }

    fn audio_hash(&self, path: &Path) -> Vec<u8> {
        let hash = Command::new(self.tools.dir.join("ffmpeg.exe"))
            .args(["-v", "error", "-nostdin", "-i"])
            .arg(path)
            .args([
                "-map", "0:a:0", "-c:a", "copy", "-f", "hash", "-hash", "sha256", "pipe:1",
            ])
            .output()
            .unwrap();
        assert!(hash.status.success() && hash.stdout.starts_with(b"SHA256="));
        hash.stdout
    }
}

struct Task<'a> {
    server: &'a Server,
    name: String,
    mode: Mode,
    cap: Option<u32>,
    work: TempDir,
    events: Vec<Event>,
}

impl Task<'_> {
    fn run(&mut self, choice: Option<Choice>) -> Result<Outcome, String> {
        let url = format!("http://{}/{}", self.server.address, self.name);
        engine::run(
            &self.server.tools,
            self.work.path(),
            &url,
            self.mode,
            self.cap,
            choice,
            &AtomicBool::new(false),
            &mut |e| self.events.push(e),
        )
    }

    fn check(
        &mut self,
        choice: Option<Choice>,
        size: (u32, u32),
        silent: bool,
        ext: &str,
    ) -> PathBuf {
        let outcome = self
            .run(choice)
            .unwrap_or_else(|e| panic!("{} ({:?}) {e}", self.name, self.mode));
        let Outcome::Ready {
            path,
            width,
            height,
            silent: actual,
        } = outcome
        else {
            panic!("Onverwachte keuze {outcome:?}")
        };
        assert_eq!((width, height), size);
        assert_eq!(actual, silent);
        assert_eq!(path.extension().unwrap(), ext);
        assert!(matches!(
            self.events.last(),
            Some(Event::Stage(s)) if s == tr("Checking file", "Bestand controleren")
        ));
        assert!(
            self.events
                .iter()
                .any(|e| matches!(e,Event::Info{title,thumbnail:None,..} if !title.is_empty()))
        );
        assert!(
            self.events
                .iter()
                .any(|e| matches!(e,Event::Progress{bytes,..} if *bytes>0))
        );
        storage::validate(self.work.path(), &path).unwrap();
        let decoded = Command::new(self.server.tools.dir.join("ffmpeg.exe"))
            .args(["-v", "error", "-xerror", "-nostdin", "-i"])
            .arg(&path)
            .args(["-f", "null", "-"])
            .status()
            .unwrap();
        assert!(decoded.success());
        path
    }

    fn probe(&self, path: &Path) -> Value {
        let result = Command::new(self.server.tools.dir.join("ffprobe.exe"))
            .args([
                "-v",
                "error",
                "-of",
                "json",
                "-show_entries",
                "stream=codec_name,codec_type,width,height",
                "-i",
            ])
            .arg(path)
            .output()
            .unwrap();
        assert!(result.status.success());
        serde_json::from_slice(&result.stdout).unwrap()
    }
}

fn video(server: &Server) {
    for (cap, w, h, codec) in [(None, 3840, 2160, "hevc"), (Some(1080), 1920, 1080, "h264")] {
        let mut task = server.task("test.mpd", Mode::Video, cap);
        let path = task.check(None, (w, h), false, "mp4");
        let data = task.probe(&path);
        let v = &data["streams"][0];
        assert_eq!(v["width"], w);
        assert_eq!(v["height"], h);
        assert_eq!(v["codec_name"], codec);
        assert_eq!(data["streams"][1]["codec_name"], "aac");
        let stages: Vec<_> = task
            .events
            .iter()
            .filter_map(|e| {
                if let Event::Stage(s) = e {
                    Some(s.as_str())
                } else {
                    None
                }
            })
            .collect();
        for required in [
            tr("Downloading video", "Video downloaden"),
            tr("Downloading audio", "Audio downloaden"),
            tr("Finishing transfer", "Overdracht afronden"),
            tr("Merging", "Samenvoegen"),
        ] {
            assert!(stages.contains(&required));
        }
        println!(
            "DASH {w} × {h}, {codec} + AAC, {} bytes, volledig gedecodeerd.",
            path.metadata().unwrap().len()
        );
    }
    let mut portrait = server.task("verticaal.mp4", Mode::Video, Some(720));
    portrait.check(None, (720, 1280), false, "mp4");
    let mut mkv = server.task("kopie.mkv", Mode::Video, None);
    let Outcome::Choose(mut choices) = mkv.run(None).unwrap() else {
        panic!("MKV-keuze ontbreekt")
    };
    assert!(choices[0].label.contains("MKV"));
    let count = || {
        server
            .requests
            .lock()
            .unwrap()
            .iter()
            .filter(|s| s.starts_with("/kopie.mkv"))
            .count()
    };
    let before = count();
    mkv.check(Some(choices.remove(0)), (640, 360), false, "mkv");
    assert_eq!(
        count(),
        before,
        "De bron mag niet nogmaals worden opgehaald"
    );
}

fn audio(server: &Server) {
    let source = server.audio_hash(&server.files.path().join("clip.mp4"));
    for (mode, ext, codec) in [
        (Mode::M4a, "m4a", "aac"),
        (Mode::Mp3, "mp3", "mp3"),
        (Mode::Original, "m4a", "aac"),
    ] {
        let mut task = server.task("clip.mp4", mode, None);
        let path = task.check(None, (0, 0), false, ext);
        let result = task.probe(&path);
        assert_eq!(result["streams"].as_array().unwrap().len(), 1);
        assert_eq!(result["streams"][0]["codec_name"], codec);
        if mode != Mode::Mp3 {
            assert_eq!(server.audio_hash(&path), source);
        }
    }
    let mut silent = server.task("stil.mp4", Mode::Video, None);
    silent.check(None, (640, 360), true, "mp4");
    let err = server
        .task("stil.mp4", Mode::M4a, None)
        .run(None)
        .unwrap_err();
    assert!(err.contains(tr("no audio", "geen geluid")));
}

fn safety(server: &Server) {
    let mut untyped = server.task("download", Mode::Video, None);
    untyped.check(None, (640, 360), false, "mp4");
    assert!(
        untyped
            .events
            .iter()
            .any(|e| matches!(e,Event::Info{duration:Some(d),..} if *d>=2.))
    );
    let mut direct = server.task("onbekend.mp4?a=1&b=2&list=test", Mode::Video, Some(2160));
    direct.check(None, (640, 360), false, "mp4");
    assert!(
        direct
            .events
            .iter()
            .any(|e| matches!(e, Event::Progress { total: None, .. }))
    );
    assert!(
        server
            .requests
            .lock()
            .unwrap()
            .iter()
            .any(|s| s == "/onbekend.mp4?a=1&b=2&list=test")
    );
    for (name, cause) in [
        ("live.mpd", "live"),
        ("lijst.rss", tr("Playlists", "afspeellijst")),
        ("403.mp4?t=PLAKTOKEN", "403"),
        ("429.mp4", tr("limiting requests", "beperkt")),
        ("leeg.mp4", ""),
        ("ongeldig.mp4", ""),
    ] {
        let err = server.task(name, Mode::Video, None).run(None).unwrap_err();
        assert!(err.contains(cause), "{name} gaf {err}");
        assert!(!err.contains("PLAKTOKEN"));
    }
    assert!(
        !server
            .requests
            .lock()
            .unwrap()
            .iter()
            .any(|s| s.starts_with("/lijst1.") || s.starts_with("/lijst2."))
    );
    let stop = AtomicBool::new(false);
    let work = tempfile::tempdir().unwrap();
    let url = format!("http://{}/clip.mp4", server.address);
    let cancelled = engine::run(
        &server.tools,
        work.path(),
        &url,
        Mode::Video,
        None,
        None,
        &stop,
        &mut |e| {
            if matches!(e, Event::Progress { .. }) {
                stop.store(true, Ordering::Release);
            }
        },
    );
    assert!(
        cancelled
            .unwrap_err()
            .contains(tr("Cancelled", "Geannuleerd"))
    );
}

#[test]
#[ignore = "Alleen tijdens de gemarkeerde proefinstallatie in scripts/test-install.ps1"]
fn installed_public_setup() {
    use videohaler::provision;
    let root = PathBuf::from(std::env::var_os("VIDEOHALER_INSTALL_TEST").unwrap());
    assert!(root.is_absolute() && root.join(".videohaler-installtest").is_file());
    let install = root.join("program");
    let cache = Path::new(env!("CARGO_MANIFEST_DIR")).join(".cache");
    let tools = install.join("tools");
    assert!(install.join("VideoHaler.exe").is_file());
    assert_eq!(fs::read_dir(&tools).unwrap().count(), 0);
    assert!(provision::required(&install));
    provision::prepare(&install, Some(&cache), &AtomicBool::new(false), |_| {}).unwrap();
    assert!(!provision::required(&install));
    let server = Server::with_tools(tools);
    let mut video = server.task("test.mpd", Mode::Video, None);
    let path = video.check(None, (3840, 2160), false, "mp4");
    let data = video.probe(&path);
    assert_eq!(data["streams"][0]["codec_name"], "hevc");
    assert_eq!(data["streams"][1]["codec_name"], "aac");
    let mut audio = server.task("clip.mp4", Mode::M4a, None);
    let path = audio.check(None, (0, 0), false, "m4a");
    let data = audio.probe(&path);
    assert_eq!(data["streams"].as_array().unwrap().len(), 1);
    assert_eq!(data["streams"][0]["codec_name"], "aac");
}

#[test]
fn echte_werktuigen_op_loopback() {
    let server = Server::start();
    thread::scope(|s| {
        s.spawn(|| video(&server));
        s.spawn(|| audio(&server));
        safety(&server);
    });
}

#[test]
fn tien_taken_met_fout_annuleren_en_nieuwe_pogingen() {
    use std::{collections::HashSet, time::Instant};
    use videohaler::{
        queue::{Queue, Status},
        settings::Options,
        update::Manager,
    };

    let server = Server::start();
    let data = tempfile::tempdir().unwrap();
    let download = tempfile::Builder::new()
        .prefix("Mijn eigen Zoë 🙂 ")
        .tempdir()
        .unwrap();
    let pinned: Value = serde_json::from_str(include_str!("../installer/toolchain.json")).unwrap();
    let manager = Manager::open(
        data.path(),
        &server.tools.ytdlp,
        pinned["engine"].as_str().unwrap(),
    );
    let mut queue = Queue::new(
        &eframe::egui::Context::default(),
        server.tools.dir.parent().unwrap(),
        data.path(),
    );
    let opt = Options {
        mode: Mode::Video,
        folder: download.path().to_owned(),
        limit: None,
    };
    for i in 0..10 {
        let path = if i == 0 {
            "herstel.mp4".into()
        } else {
            format!("clip.mp4?taak={i}")
        };
        queue.add(format!("http://{}/{path}", server.address), opt.clone());
    }
    let start = Instant::now();
    for attempt in 0..2 {
        let mut peak = 0;
        while queue.active() {
            queue.poll();
            queue.schedule(2, &manager);
            if attempt == 0
                && queue.tasks[1].stage == tr("Fetching information", "Informatie ophalen")
            {
                queue.tasks[1].cancel();
            }
            peak = peak.max(queue.running());
            assert!(peak <= 2);
            for t in &queue.tasks {
                match &t.status {
                    Status::Failed(message) if t.id != queue.tasks[0].id || attempt > 0 => {
                        panic!("{message}")
                    }
                    Status::Relocate(message) => panic!("{message}"),
                    Status::Choosing(_) => panic!("Onverwachte formaatkeuze"),
                    _ => {}
                }
            }
            assert!(
                start.elapsed() < Duration::from_secs(300),
                "De wachtrij bleef bezet"
            );
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(peak, 2);
        let unique = queue
            .tasks
            .iter()
            .filter_map(|task| {
                if let Status::Done(media) = &task.status {
                    assert_eq!((media.width, media.height, media.silent), (640, 360, false));
                    assert!(media.path.is_file() && media.size > 0);
                    Some(&media.path)
                } else {
                    None
                }
            })
            .collect::<HashSet<_>>();
        let expected = if attempt == 0 { 8 } else { 10 };
        assert_eq!(unique.len(), expected);
        assert_eq!(fs::read_dir(download.path()).unwrap().count(), expected);
        if attempt == 0 {
            assert!(matches!(&queue.tasks[0].status,Status::Failed(s) if s.contains("403")));
            assert!(matches!(queue.tasks[1].status, Status::Cancelled));
            queue.tasks[0].retry(None);
            queue.tasks[1].retry(None);
        }
    }
    println!(
        "10 unieke MP4-bestanden na 1 fout, 1 annulering en 2 nieuwe pogingen, maximaal 2 gelijktijdige taken."
    );
}
