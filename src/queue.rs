use crate::{
    engine::{self, Choice, Event, Outcome, Tools},
    i18n::{Language, language, tr},
    settings::Options,
    storage,
    update::Manager,
};
use eframe::egui;
use sha2::{Digest, Sha256};
use std::{
    io::Read,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
use tempfile::TempDir;

pub struct Media {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub silent: bool,
    pub size: u64,
}
#[derive(Default)]
pub struct Progress {
    pub bytes: u64,
    pub total: Option<u64>,
    pub speed: Option<f64>,
    pub eta: Option<f64>,
}
pub enum Status {
    Waiting,
    Running,
    Choosing(Vec<Choice>),
    Relocate(String),
    Done(Media),
    Failed(String),
    Cancelled,
}
impl Status {
    pub fn active(&self) -> bool {
        matches!(
            self,
            Self::Waiting | Self::Running | Self::Choosing(_) | Self::Relocate(_)
        )
    }
}
#[derive(Default)]
struct Resume {
    work: Option<TempDir>,
    choice: Option<Choice>,
    ready: Option<Media>,
}
pub struct Task {
    pub id: u64,
    pub options: Options,
    pub title: String,
    pub source: String,
    pub duration: Option<f64>,
    pub status: Status,
    pub stage: String,
    pub progress: Option<Progress>,
    pub image: Option<egui::TextureHandle>,
    url: String,
    attempt: u64,
    stop: Arc<AtomicBool>,
    resume: Resume,
}
impl Task {
    pub fn stopping(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }
    pub fn cancel(&mut self) {
        if !self.status.active() {
            return;
        }
        self.stop.store(true, Ordering::Release);
        if !matches!(self.status, Status::Running) {
            self.status = Status::Cancelled;
            let discard = std::mem::take(&mut self.resume);
            if discard.work.is_some() {
                thread::spawn(move || drop(discard));
            }
        }
    }
    pub fn retry(&mut self, choice: Option<Choice>) {
        self.resume.choice = choice;
        self.status = Status::Waiting;
        self.progress = None;
        self.stop = Arc::new(AtomicBool::new(false));
    }
}
enum Msg {
    Report(u64, Event),
    Finish(u64, Status, Resume),
    Image(u64, egui::ColorImage),
}
struct Preview {
    attempt: u64,
    url: String,
    stop: Arc<AtomicBool>,
}
pub struct Queue {
    pub tasks: Vec<Task>,
    next: u64,
    tx: mpsc::Sender<Msg>,
    rx: mpsc::Receiver<Msg>,
    previews: mpsc::SyncSender<Preview>,
    managed: Vec<PathBuf>,
    tools: PathBuf,
    ctx: egui::Context,
    pub check_engine: bool,
}
fn thumbnail(raw: &str) -> Option<egui::ColorImage> {
    let url = url::Url::parse(crate::input::parse(raw).ok()?).ok()?;
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(5))
        .redirect(reqwest::redirect::Policy::limited(3))
        .build()
        .ok()?;
    let response = client.get(url).send().ok()?.error_for_status().ok()?;
    const MAX: u64 = 3 * 1024 * 1024;
    if response.content_length().is_some_and(|n| n > MAX) {
        return None;
    }
    let mut data = Vec::new();
    response.take(MAX + 1).read_to_end(&mut data).ok()?;
    if data.len() > MAX as usize {
        return None;
    }
    let mut reader = image::ImageReader::new(std::io::Cursor::new(data))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(2304);
    limits.max_alloc = Some(48 * 1024 * 1024);
    reader.limits(limits);
    let img = reader.decode().ok()?.thumbnail(240, 136).to_rgba8();
    Some(egui::ColorImage::from_rgba_unmultiplied(
        [img.width() as usize, img.height() as usize],
        &img,
    ))
}
impl Queue {
    pub fn new(ctx: &egui::Context, install: &Path, data: &Path) -> Self {
        let (tx, rx) = mpsc::channel();
        let (previews, requests) = mpsc::sync_channel::<Preview>(16);
        let replies = tx.clone();
        let context = ctx.clone();
        thread::spawn(move || {
            for request in requests {
                if !request.stop.load(Ordering::Acquire)
                    && let Some(i) = thumbnail(&request.url)
                {
                    let _ = replies.send(Msg::Image(request.attempt, i));
                    context.request_repaint();
                }
            }
        });
        Self {
            tasks: Vec::new(),
            next: 0,
            tx,
            rx,
            previews,
            managed: vec![install.to_owned(), data.to_owned()],
            tools: install.join("tools"),
            ctx: ctx.clone(),
            check_engine: false,
        }
    }
    pub fn active(&self) -> bool {
        self.tasks.iter().any(|t| t.status.active())
    }
    pub fn running(&self) -> usize {
        self.tasks
            .iter()
            .filter(|t| matches!(t.status, Status::Running))
            .count()
    }
    pub fn duplicate(&self, link: &str, opt: &Options) -> Option<u64> {
        self.tasks
            .iter()
            .find(|t| t.status.active() && t.url == link && t.options.equivalent(opt))
            .map(|t| t.id)
    }
    pub fn add(&mut self, url: String, options: Options) {
        if self.duplicate(&url, &options).is_some() {
            return;
        }
        self.next += 1;
        let source = url::Url::parse(&url)
            .ok()
            .and_then(|u| u.host_str().map(String::from))
            .unwrap_or_default();
        self.tasks.push(Task {
            id: self.next,
            options,
            title: "Video".into(),
            source,
            duration: None,
            status: Status::Waiting,
            stage: String::new(),
            progress: None,
            image: None,
            url,
            attempt: 0,
            stop: Arc::default(),
            resume: Resume::default(),
        })
    }
    pub fn poll(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            let id = match &msg {
                Msg::Report(a, _) | Msg::Image(a, _) | Msg::Finish(a, _, _) => *a,
            };
            let Some(task) = self.tasks.iter_mut().find(|t| t.attempt == id) else {
                continue;
            };
            match msg {
                Msg::Report(_, e) if matches!(task.status, Status::Running) && !task.stopping() => {
                    match e {
                        Event::Info {
                            title,
                            source,
                            duration,
                            thumbnail,
                        } => {
                            task.title = title;
                            task.source = source;
                            task.duration = duration;
                            if let Some(url) = thumbnail {
                                let _ = self.previews.try_send(Preview {
                                    attempt: id,
                                    url,
                                    stop: task.stop.clone(),
                                });
                            }
                        }
                        Event::Stage(s) => {
                            task.stage = s;
                            task.progress = None;
                        }
                        Event::Progress {
                            bytes,
                            total,
                            speed,
                            eta,
                        } => {
                            task.progress = Some(Progress {
                                bytes,
                                total,
                                speed,
                                eta,
                            })
                        }
                    }
                }
                Msg::Image(_, image) if !task.stopping() => {
                    task.image = Some(self.ctx.load_texture(
                        format!("thumb-{id}"),
                        image,
                        egui::TextureOptions::LINEAR,
                    ));
                    if self.tasks.iter().filter(|t| t.image.is_some()).count() > 64
                        && let Some(old) = self.tasks.iter_mut().find(|t| t.image.is_some())
                    {
                        old.image = None
                    }
                }
                Msg::Finish(_, status, resume) if matches!(task.status, Status::Running) => {
                    if let Status::Failed(_) = status {
                        self.check_engine = true
                    }
                    task.progress = None;
                    if task.stopping() && !matches!(status, Status::Done(_)) {
                        task.status = Status::Cancelled
                    } else {
                        task.status = status;
                        task.resume = resume;
                    }
                }
                _ => {}
            }
        }
    }
    fn reserve(&mut self, limit: usize) -> Vec<usize> {
        let available = limit.saturating_sub(self.running());
        let mut jobs = vec![];
        for (i, t) in self
            .tasks
            .iter_mut()
            .enumerate()
            .filter(|(_, t)| matches!(t.status, Status::Waiting))
            .take(available)
        {
            self.next += 1;
            t.attempt = self.next;
            t.status = Status::Running;
            t.stage = tr("Preparing", "Voorbereiden").into();
            jobs.push(i);
        }
        jobs
    }
    pub fn schedule(&mut self, limit: usize, manager: &Manager) {
        for i in self.reserve(limit) {
            let t = &mut self.tasks[i];
            let tx = self.tx.clone();
            let id = t.attempt;
            let mut runner = Worker {
                manager: manager.clone(),
                dir: self.tools.clone(),
                managed: self.managed.clone(),
                stop: t.stop.clone(),
                url: t.url.clone(),
                options: t.options.clone(),
                resume: std::mem::take(&mut t.resume),
                title: t.title.clone(),
                ctx: self.ctx.clone(),
                id,
                tx: tx.clone(),
            };
            thread::spawn(move || {
                let result =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| runner.process()));
                let status = match result {
                    Ok(Ok(s)) => s,
                    Ok(Err(e)) => Status::Failed(e),
                    Err(_) => Status::Failed(
                        tr(
                            "An unexpected error occurred during processing. Try again.",
                            "Onverwachte fout tijdens de verwerking. Probeer opnieuw.",
                        )
                        .into(),
                    ),
                };
                if !matches!(status, Status::Choosing(_) | Status::Relocate(_)) {
                    runner.resume = Resume::default()
                }
                let _ = tx.send(Msg::Finish(id, status, runner.resume));
                runner.ctx.request_repaint();
            });
        }
    }
}
struct Worker {
    manager: Manager,
    dir: PathBuf,
    managed: Vec<PathBuf>,
    stop: Arc<AtomicBool>,
    url: String,
    options: Options,
    resume: Resume,
    title: String,
    ctx: egui::Context,
    id: u64,
    tx: mpsc::Sender<Msg>,
}

fn verify_tools(dir: &Path) -> Result<(), String> {
    let hashes: std::collections::BTreeMap<String, String> =
        serde_json::from_str(include_str!("../installer/hashes.json")).unwrap();
    for (name, expected) in hashes {
        if name == "yt-dlp.exe" {
            continue;
        }
        let err = match language() {
            Language::English => format!(
                "{name} is missing or damaged. Choose Settings → Maintenance → Repair tools…"
            ),
            Language::Dutch => format!(
                "{name} ontbreekt of is beschadigd. Kies Instellingen → Onderhoud → Hulpmiddelen herstellen…"
            ),
        };
        let path = dir.join(name);
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            return Err(err);
        }
        let mut hash = Sha256::new();
        let mut file = std::fs::File::open(path).map_err(|_| err.clone())?;
        std::io::copy(&mut file, &mut hash).map_err(|_| err.clone())?;
        if format!("{:x}", hash.finalize()) != expected {
            return Err(err);
        }
    }
    Ok(())
}
impl Worker {
    fn process(&mut self) -> Result<Status, String> {
        let target = &self.options.folder;
        if self.resume.work.is_none() {
            self.resume.work = Some(storage::workdir(target, &self.managed)?)
        }
        let work = self.resume.work.as_ref().unwrap().path();
        if self.resume.ready.is_none() {
            let tools = Tools {
                ytdlp: self.manager.verified_engine()?,
                dir: self.dir.clone(),
            };
            verify_tools(&self.dir)?;
            let mut last = None;
            let result = engine::run(
                &tools,
                work,
                &self.url,
                self.options.mode,
                self.options.limit,
                self.resume.choice.take(),
                &self.stop,
                &mut |event| {
                    if let Event::Info { title, .. } = &event {
                        self.title.clone_from(title)
                    }
                    if matches!(event, Event::Progress { .. }) {
                        if last.is_some_and(|t: Instant| t.elapsed() < Duration::from_millis(70)) {
                            return;
                        }
                        last = Some(Instant::now())
                    } else {
                        last = None
                    }
                    let _ = self.tx.send(Msg::Report(self.id, event));
                    self.ctx.request_repaint();
                },
            )?;
            match result {
                Outcome::Choose(c) => return Ok(Status::Choosing(c)),
                Outcome::Ready {
                    path,
                    width,
                    height,
                    silent,
                } => {
                    storage::validate(work, &path)?;
                    let size = path
                        .metadata()
                        .map_err(|_| {
                            tr(
                                "The media file is no longer available.",
                                "Het mediabestand is niet meer beschikbaar.",
                            )
                        })?
                        .len();
                    self.resume.ready = Some(Media {
                        path,
                        width,
                        height,
                        silent,
                        size,
                    });
                }
            }
        }
        if self.stop.load(Ordering::Acquire) {
            return Ok(Status::Cancelled);
        }
        let mut media = self.resume.ready.take().unwrap();
        let _ = self.tx.send(Msg::Report(
            self.id,
            Event::Stage(tr("Saving file", "Bestand opslaan").into()),
        ));
        match storage::place(work, &media.path, target, &self.title, &self.managed) {
            Ok(path) => {
                media.path = path;
                Ok(Status::Done(media))
            }
            Err(e) => {
                self.resume.ready = Some(media);
                Ok(Status::Relocate(e))
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;
    #[test]
    fn fifo_limits_events_and_retries() {
        let mut q = Queue::new(&egui::Context::default(), Path::new("x"), Path::new("y"));
        let opt = Settings::default().output;
        for i in 0..10 {
            q.add(format!("https://example.test/{i}"), opt.clone())
        }
        q.add("https://example.test/0".into(), opt.clone());
        assert_eq!(q.tasks.len(), 10);
        assert_eq!(q.reserve(2), [0, 1]);
        let old = q.tasks[0].attempt;
        q.tasks[1].cancel();
        q.tx.send(Msg::Finish(
            old,
            Status::Failed("Netwerk".into()),
            Resume::default(),
        ))
        .unwrap();
        q.tx.send(Msg::Finish(
            q.tasks[1].attempt,
            Status::Cancelled,
            Resume::default(),
        ))
        .unwrap();
        q.poll();
        assert_eq!(q.running(), 0);
        for i in (2..10).step_by(2) {
            assert_eq!(q.reserve(2), [i, i + 1]);
            assert!(q.reserve(2).is_empty());
            for t in &mut q.tasks[i..i + 2] {
                t.status = Status::Cancelled
            }
        }
        q.tasks[0].retry(None);
        assert_eq!(q.reserve(2), [0]);
        q.tx.send(Msg::Finish(old, Status::Cancelled, Resume::default()))
            .unwrap();
        q.poll();
        assert_eq!(q.running(), 1);
    }
}
