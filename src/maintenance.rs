use eframe::egui;
use std::{
    path::Path,
    sync::mpsc,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use videohaler::{queue::Queue, update::Manager};
#[derive(Clone, Copy, PartialEq)]
enum Op {
    Check,
    Activate,
    Rollback,
    Recover,
}
pub struct Maintenance {
    engine: Option<Manager>,
    busy: Option<Op>,
    start: Instant,
    auto_attempt: Option<Instant>,
    tx: mpsc::Sender<(Manager, String)>,
    rx: mpsc::Receiver<(Manager, String)>,
    message: String,
    ctx: egui::Context,
    pending_rollback: bool,
    activation_failed: bool,
}
impl Maintenance {
    pub fn new(ctx: &egui::Context, install: &Path, data: &Path) -> Self {
        let (tx, rx) = mpsc::channel();
        let base = install.join("tools/yt-dlp.exe");
        let sender = tx.clone();
        let context = ctx.clone();
        let data = data.to_owned();
        thread::spawn(move || {
            let manifest: serde_json::Value =
                serde_json::from_str(include_str!("../installer/toolchain.json")).unwrap();
            let m = Manager::open(&data, &base, manifest["engine"].as_str().unwrap());
            let notice = m.notice().to_string();
            let _ = sender.send((m, notice));
            context.request_repaint()
        });
        Self {
            engine: None,
            busy: None,
            start: Instant::now(),
            auto_attempt: None,
            tx,
            rx,
            message: String::new(),
            ctx: ctx.clone(),
            pending_rollback: false,
            activation_failed: false,
        }
    }
    fn launch(&mut self, op: Op) {
        let Some(mut m) = self.engine.clone() else {
            return;
        };
        if self.busy.is_some() {
            return;
        }
        self.busy = Some(op);
        self.message = match op {
            Op::Check => "Controleren op updates…",
            Op::Rollback => "Vorige versie herstellen…",
            _ => "Engine controleren…",
        }
        .into();
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        thread::spawn(move || {
            let result = match op {
                Op::Check => m.check().map(|_| ()),
                Op::Activate => m.activate(),
                Op::Rollback => m.rollback(),
                Op::Recover => m.recover().map(|_| ()),
            };
            let msg = match result {
                Err(e) => e,
                Ok(()) => m.notice().to_owned(),
            };
            let _ = tx.send((m, msg));
            ctx.request_repaint();
        });
    }
    pub fn tick(&mut self, auto: bool, queue: &mut Queue) {
        if let Ok((m, msg)) = self.rx.try_recv() {
            self.message = msg;
            self.activation_failed = self.busy == Some(Op::Activate) && m.pending();
            self.engine = Some(m);
            self.busy = None;
        }
        let Some(m) = self.engine.as_ref() else {
            return;
        };
        if self.busy.is_none() {
            if !queue.active() {
                if self.pending_rollback {
                    self.pending_rollback = false;
                    self.launch(Op::Rollback);
                    return;
                }
                if queue.check_engine {
                    queue.check_engine = false;
                    if m.can_rollback() {
                        self.launch(Op::Recover);
                        return;
                    }
                }
                if m.pending() && !self.activation_failed {
                    self.launch(Op::Activate);
                    return;
                }
            }
            if auto
                && m.due()
                && self
                    .auto_attempt
                    .is_none_or(|t| t.elapsed().as_secs() >= 86400)
            {
                if self.start.elapsed().as_secs() >= 3 {
                    self.auto_attempt = Some(Instant::now());
                    self.launch(Op::Check);
                } else {
                    self.ctx.request_repaint_after(Duration::from_secs(3))
                }
            } else if auto {
                self.ctx.request_repaint_after(Duration::from_secs(1800))
            }
        }
    }
    pub fn schedule(&self, queue: &mut Queue, workers: usize) {
        if matches!(self.busy, None | Some(Op::Check))
            && let Some(m) = &self.engine
        {
            queue.schedule(workers, m)
        }
    }
    pub fn view(&mut self, ui: &mut egui::Ui, auto: &mut bool) {
        let Some(m) = self.engine.as_ref() else {
            ui.spinner();
            return;
        };
        let since = m.last_check().map(|t| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
                .saturating_sub(t)
        });
        let ago = match since {
            None => "nog niet gecontroleerd".into(),
            Some(0..60) => "zojuist".into(),
            Some(s @ 60..3600) => format!("{} min geleden", s / 60),
            Some(s) => format!("{} uur geleden", s / 3600),
        };
        ui.label(format!(
            "yt-dlp {}   ·   Laatste controle {ago}",
            m.version()
        ));
        ui.checkbox(auto, "Automatisch bijwerken via GitHub");
        let can = m.can_rollback() && !self.pending_rollback;
        ui.add_enabled_ui(self.busy.is_none(), |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Nu controleren").clicked() {
                    self.launch(Op::Check)
                }
                if ui
                    .add_enabled(can, egui::Button::new("Vorige versie herstellen"))
                    .clicked()
                {
                    self.pending_rollback = true;
                    self.message = "Herstel zodra de wachtrij leeg is.".into();
                }
            })
        });
        if !self.message.is_empty() {
            ui.small(&self.message);
        }
    }
}
