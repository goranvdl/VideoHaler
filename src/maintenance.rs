use eframe::egui;
use std::{
    path::Path,
    sync::mpsc,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use videohaler::{i18n::tr, queue::Queue, update::Manager};
#[derive(Clone, Copy, PartialEq)]
enum Op {
    Check,
    Activate,
    Rollback,
    Recover,
}
impl Op {
    fn label(self) -> &'static str {
        match self {
            Self::Check => tr("Checking for updates…", "Controleren op updates…"),
            Self::Rollback => tr(
                "Restoring the previous version…",
                "Vorige versie herstellen…",
            ),
            Self::Activate => tr("Activating the update…", "Update activeren…"),
            Self::Recover => tr("Checking yt-dlp…", "yt-dlp controleren…"),
        }
    }
}

fn last_checked(seconds: Option<u64>) -> String {
    let Some(s) = seconds else {
        return tr("Not checked yet", "Nog niet gecontroleerd").into();
    };
    let ago = match s {
        0..60 => tr("just now", "zojuist").into(),
        60..120 => tr("1 minute ago", "1 minuut geleden").into(),
        120..3600 => format!("{} {}", s / 60, tr("minutes ago", "minuten geleden")),
        3600..7200 => tr("1 hour ago", "1 uur geleden").into(),
        _ => format!("{} {}", s / 3600, tr("hours ago", "uur geleden")),
    };
    format!("{} {ago}", tr("Last checked", "Laatste controle"))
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
    pub fn idle(&self) -> bool {
        self.engine.is_some() && self.busy.is_none() && !self.pending_rollback
    }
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
        self.message.clear();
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
        ui.label(format!(
            "yt-dlp {}   ·   {}",
            m.version(),
            last_checked(since)
        ));
        ui.checkbox(
            auto,
            tr(
                "Update automatically via GitHub",
                "Automatisch bijwerken via GitHub",
            ),
        );
        let can = m.can_rollback() && !self.pending_rollback;
        ui.add_enabled_ui(self.busy.is_none(), |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("Check now", "Nu controleren")).clicked() {
                    self.launch(Op::Check)
                }
                if ui
                    .add_enabled(
                        can,
                        egui::Button::new(tr(
                            "Restore previous version",
                            "Vorige versie herstellen",
                        )),
                    )
                    .clicked()
                {
                    self.pending_rollback = true;
                    self.message.clear();
                }
            })
        });
        if let Some(op) = self.busy {
            ui.small(op.label());
        } else if self.pending_rollback {
            ui.small(tr(
                "The previous version will be restored when the queue is empty.",
                "Herstel zodra de wachtrij leeg is.",
            ));
        } else if !self.message.is_empty() {
            ui.small(&self.message);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::last_checked;

    #[test]
    fn relative_check_times() {
        assert_eq!(last_checked(None), "Not checked yet");
        assert_eq!(last_checked(Some(59)), "Last checked just now");
        assert_eq!(last_checked(Some(60)), "Last checked 1 minute ago");
        assert_eq!(last_checked(Some(120)), "Last checked 2 minutes ago");
        assert_eq!(last_checked(Some(3600)), "Last checked 1 hour ago");
        assert_eq!(last_checked(Some(7200)), "Last checked 2 hours ago");
    }
}
