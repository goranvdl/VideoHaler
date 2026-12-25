//! De openbare setup maakt zelf geen netwerkverbinding. De eerste keuze is
//! expliciet, ook op een pc waar nog geen downloadmap is ingesteld.
use crate::{NAME, primary};
use eframe::egui::*;
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};
use videohaler::{i18n::tr, provision, settings::Settings};

enum Event {
    Progress(String),
    Done(Result<(), String>),
    Dismissed,
}
struct Pending {
    stop: Arc<AtomicBool>,
    rx: mpsc::Receiver<Event>,
    local: bool,
    progress: Option<String>,
}

enum Problem {
    Interrupted,
    Install(String),
}

#[derive(Default)]
pub struct Setup {
    task: Option<Pending>,
    problem: Option<Problem>,
    repair: bool,
    closing: bool,
}

impl Setup {
    pub fn repair() -> Self {
        Self {
            repair: true,
            ..Default::default()
        }
    }

    fn start(&mut self, ctx: &Context, install: &Path, local: bool) {
        if self.task.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        self.problem = None;
        self.task = Some(Pending {
            stop: stop.clone(),
            rx,
            local,
            progress: None,
        });
        let install = install.to_owned();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let from = if local {
                let Some(dir) = rfd::FileDialog::new()
                    .set_title(tr(
                        "Choose the folder with the original downloads",
                        "Kies de map met de originele downloads",
                    ))
                    .pick_folder()
                else {
                    let _ = tx.send(Event::Dismissed);
                    ctx.request_repaint();
                    return;
                };
                Some(dir)
            } else {
                None
            };
            let result = provision::prepare(&install, from.as_deref(), &stop, |msg| {
                let _ = tx.send(Event::Progress(msg));
                ctx.request_repaint();
            });
            let _ = tx.send(Event::Done(result));
            ctx.request_repaint();
        });
    }

    fn poll(&mut self) -> bool {
        while let Some(task) = &mut self.task {
            match task.rx.try_recv() {
                Ok(Event::Progress(text)) => task.progress = Some(text),
                Ok(Event::Done(Ok(()))) => {
                    self.task = None;
                    return true;
                }
                Ok(Event::Dismissed) => self.task = None,
                Ok(Event::Done(Err(error))) => {
                    if !task.stop.load(Ordering::Relaxed) {
                        self.problem = Some(Problem::Install(error));
                    }
                    self.task = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.problem = Some(Problem::Interrupted);
                    self.task = None;
                }
                Err(mpsc::TryRecvError::Empty) => break,
            }
        }
        false
    }

    fn controls(&mut self, ui: &mut Ui, install: &Path, prefs: &mut Settings) -> bool {
        if let Some(task) = &self.task {
            let status = match task.progress.as_deref() {
                Some(progress) => progress,
                None if task.local => tr(
                    "Choose the folder with the five files…",
                    "Kies de map met de vijf bestanden…",
                ),
                None => tr("Connecting to GitHub…", "Verbinding maken met GitHub…"),
            };
            ui.horizontal_wrapped(|ui| {
                ui.spinner();
                ui.label(status);
            });
            if task.stop.load(Ordering::Relaxed) {
                ui.weak(tr("Stopping…", "Bezig met stoppen…"));
            } else if ui.button(tr("Cancel", "Annuleren")).clicked() {
                task.stop.store(true, Ordering::Relaxed);
            }
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(250));
            return false;
        }

        if let Some(problem) = &self.problem {
            let message = match problem {
                Problem::Interrupted => tr(
                    "Setup was interrupted. Please try again.",
                    "De installatie is afgebroken. Probeer het opnieuw.",
                ),
                Problem::Install(error) => error.as_str(),
            };
            ui.colored_label(ui.visuals().error_fg_color, message);
        }

        ui.horizontal_wrapped(|ui| {
            if ui
                .add_sized(
                    [238., 40.],
                    primary(tr("Install all tools", "Alle hulpmiddelen installeren")),
                )
                .clicked()
            {
                self.start(ui.ctx(), install, false);
            }
            if ui
                .link(tr("Choose local folder…", "Lokale map kiezen…"))
                .on_hover_text(tr(
                    "Install offline using the five original files",
                    "Installeer offline met de vijf originele bestanden",
                ))
                .clicked()
            {
                self.start(ui.ctx(), install, true);
            }
        });
        ui.checkbox(
            &mut prefs.auto_update,
            tr(
                "Automatically update yt-dlp from GitHub",
                "yt-dlp automatisch bijwerken via GitHub",
            ),
        );
        CollapsingHeader::new(tr(
            "Which files do I need for offline setup?",
            "Welke bestanden heb ik offline nodig?",
        ))
        .id_salt("offline-files")
        .show(ui, |ui| {
            ui.label(tr(
                "Save these five files in one folder. Leave the ZIP files compressed.",
                "Bewaar deze vijf bestanden samen in één map. Laat de zipbestanden ingepakt.",
            ));
            let manifest: serde_json::Value =
                serde_json::from_str(include_str!("../installer/toolchain.json")).unwrap();
            for item in manifest["downloads"].as_array().unwrap() {
                let name = item["file"].as_str().unwrap();
                if !name.starts_with("nsis-") {
                    ui.hyperlink_to(name, item["url"].as_str().unwrap());
                }
            }
        });
        self.repair
            && ui
                .button(tr("Back to settings", "Terug naar instellingen"))
                .clicked()
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        install: &Path,
        logo: &TextureHandle,
        prefs: &mut Settings,
    ) -> bool {
        let done = self.poll();
        if self.task.is_none() && self.closing {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return false;
        }
        if done {
            return true;
        }
        if ctx.input(|i| i.viewport().close_requested())
            && let Some(task) = &self.task
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.closing = true;
            task.stop.store(true, Ordering::Relaxed);
        }
        let mut leave = false;
        CentralPanel::default()
            .frame(Frame::central_panel(&ctx.style()).inner_margin(Margin::symmetric(22, 14)))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 6.;
                ui.horizontal(|ui| {
                    ui.add(Image::new(logo).fit_to_exact_size(vec2(35., 35.)));
                    ui.label(RichText::new(NAME).size(24.).strong());
                    ui.weak(env!("CARGO_PKG_VERSION"));
                });
                ui.separator();
                ScrollArea::vertical().show(ui, |ui| {
                    let width = ui.available_width().min(545.);
                    let gap = ((ui.available_height() - 320.) / 2.).clamp(0., 48.);
                    ui.add_space(gap);
                    ui.vertical_centered(|ui| {
                        ui.allocate_ui_with_layout(vec2(width, 0.), Layout::top_down(Align::Min), |ui| {
                            ui.set_width(width);
                            crate::language_picker(ui, prefs);
                            ui.heading(if self.repair {
                                tr("Repair tools", "Hulpmiddelen herstellen")
                            } else {
                                tr("Set up VideoHaler", "VideoHaler klaarmaken")
                            });
                            ui.label(tr(
                                "VideoHaler downloads yt-dlp, Deno, FFmpeg and FFprobe from GitHub, verifies them and installs them automatically.",
                                "VideoHaler haalt yt-dlp, Deno, FFmpeg en FFprobe op via GitHub, controleert ze en installeert ze automatisch.",
                            ));
                            ui.weak(tr(
                                "About 187 MB to download · 600 MB free space required",
                                "Circa 187 MB downloaden · 600 MB vrije ruimte nodig",
                            ));
                            ui.add_space(4.);
                            leave = self.controls(ui, install, prefs);
                        });
                    });
                });
            });
        leave
    }
}
