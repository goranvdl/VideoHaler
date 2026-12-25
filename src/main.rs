#![windows_subsystem = "windows"]
mod desktop;
mod maintenance;
mod rows;
#[cfg(test)]
mod ui_tests;

use eframe::egui::{self, *};
use maintenance::Maintenance;
use rows::Action;
use std::{
    path::PathBuf,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
use videohaler::{
    engine::Mode,
    input::{self, Batch},
    queue::{Queue, Status},
    settings::{LIMITS, Settings, Theme},
    storage,
};

const BLUE: Color32 = Color32::from_rgb(39, 87, 212);
const NAME: &str = env!("PRODUCT");
fn main() {
    let Some(_instance) = desktop::instance() else {
        return;
    };
    if let Err(message) = launch() {
        rfd::MessageDialog::new()
            .set_title(NAME)
            .set_description(format!("VideoHaler kon niet starten.\n{message}"))
            .set_level(rfd::MessageLevel::Error)
            .show();
    }
}
fn launch() -> Result<(), String> {
    let data =
        PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Lokale appgegevens niet gevonden.")?)
            .join(NAME);
    let install = std::env::current_exe()
        .map_err(|_| "Programmamap ontbreekt.")?
        .parent()
        .unwrap()
        .to_path_buf();
    let (prefs, mut note) = Settings::load(&data);
    let broken = storage::workdir(&prefs.output.folder, &[install.clone(), data.clone()]).is_err();
    if broken {
        note = "Kies een beschikbare downloadmap bij Instellingen.".into()
    }
    let icon =
        eframe::icon_data::from_png_bytes(include_bytes!("../assets/VideoHaler.png")).unwrap();
    let mut viewport = ViewportBuilder::default()
        .with_app_id(NAME)
        .with_min_inner_size([480., 360.])
        .with_icon(icon);
    if let Some([x, y, w, h]) = prefs.window.filter(desktop::valid_window) {
        viewport = viewport.with_inner_size([w, h]).with_position([x, y])
    } else {
        viewport = viewport.with_inner_size([780., 540.])
    }
    eframe::run_native(
        NAME,
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            let logo = image::load_from_memory(include_bytes!("../assets/VideoHaler.png"))
                .unwrap()
                .to_rgba8();
            let texture = ctx.load_texture(
                "logo",
                ColorImage::from_rgba_unmultiplied([256, 256], &logo),
                TextureOptions::LINEAR,
            );
            ctx.all_styles_mut(|s| {
                s.spacing.item_spacing = vec2(8., 8.);
                s.spacing.button_padding = vec2(10., 6.);
                s.spacing.interact_size.y = 26.;
                s.text_styles
                    .insert(TextStyle::Body, FontId::proportional(14.5));
                s.text_styles
                    .insert(TextStyle::Button, FontId::proportional(14.));
                s.text_styles
                    .insert(TextStyle::Small, FontId::proportional(12.5));
                s.visuals.widgets.inactive.corner_radius = 6.into();
                s.visuals.widgets.hovered.corner_radius = 6.into();
                s.visuals.widgets.active.corner_radius = 6.into();
                s.visuals.selection.bg_fill = BLUE;
                s.visuals.selection.stroke = Stroke::new(1.5_f32, Color32::WHITE);
                if s.visuals.dark_mode {
                    s.visuals.weak_text_color = Some(Color32::from_rgb(175, 190, 214));
                    s.visuals.widgets.noninteractive.fg_stroke.color =
                        Color32::from_rgb(229, 234, 244);
                    s.visuals.widgets.inactive.fg_stroke.color = Color32::from_rgb(221, 230, 246);
                    s.visuals.window_fill = Color32::from_rgb(28, 34, 46);
                    s.visuals.panel_fill = Color32::from_rgb(24, 28, 38);
                    s.visuals.extreme_bg_color = Color32::from_rgb(33, 39, 52);
                    s.visuals.hyperlink_color = Color32::from_rgb(134, 177, 255);
                    s.visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(47, 55, 72);
                    s.visuals.widgets.noninteractive.bg_stroke =
                        Stroke::new(1_f32, Color32::from_rgb(60, 70, 88));
                } else {
                    s.visuals.panel_fill = Color32::from_rgb(246, 248, 252);
                    s.visuals.window_fill = Color32::WHITE;
                    s.visuals.extreme_bg_color = Color32::WHITE;
                    s.visuals.hyperlink_color = BLUE;
                    s.visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(231, 236, 246);
                    s.visuals.widgets.noninteractive.bg_stroke =
                        Stroke::new(1_f32, Color32::from_rgb(215, 223, 236));
                    s.visuals.widgets.noninteractive.fg_stroke.color =
                        Color32::from_rgb(24, 36, 61);
                    s.visuals.widgets.inactive.fg_stroke.color = Color32::from_rgb(33, 47, 72);
                    s.visuals.weak_text_color = Some(Color32::from_rgb(85, 101, 127));
                }
            });
            let (tx, rx) = mpsc::channel();
            let save = settings_worker(data.clone(), ctx.clone(), tx.clone());
            let app = App {
                queue: Queue::new(ctx, &install, &data),
                maintenance: Maintenance::new(ctx, &install, &data),
                logo: texture,
                text: String::new(),
                dialog: broken.then_some(Dialog::Settings),
                note,
                mark: None,
                request_focus: true,
                quitting: false,
                tx,
                rx,
                save,
                prefs,
                install,
                data,
                last_save: None,
                chooser_open: false,
                section: 0,
            };
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| e.to_string())
}
enum Dialog {
    Settings,
    Batch(Batch),
    Details(String),
    Exit,
}
enum Reply {
    Problem(String),
    Folder(Option<u64>, Option<PathBuf>),
}
fn settings_worker(data: PathBuf, ctx: Context, tx: mpsc::Sender<Reply>) -> mpsc::Sender<Settings> {
    let (s, r) = mpsc::channel::<Settings>();
    thread::spawn(move || {
        while let Ok(mut prefs) = r.recv() {
            for next in r.try_iter() {
                prefs = next
            }
            if prefs.save(&data).is_err() {
                let _ = tx.send(Reply::Problem(
                    "Instellingen opslaan mislukt. Controleer uw schrijfrechten.".into(),
                ));
                ctx.request_repaint()
            }
        }
    });
    s
}
struct App {
    queue: Queue,
    maintenance: Maintenance,
    logo: TextureHandle,
    prefs: Settings,
    install: PathBuf,
    data: PathBuf,
    text: String,
    note: String,
    dialog: Option<Dialog>,
    mark: Option<(u64, Instant)>,
    request_focus: bool,
    quitting: bool,
    chooser_open: bool,
    section: u8,
    tx: mpsc::Sender<Reply>,
    rx: mpsc::Receiver<Reply>,
    save: mpsc::Sender<Settings>,
    last_save: Option<Instant>,
}
fn primary(text: &str) -> Button<'static> {
    Button::new(
        RichText::new(text.to_owned())
            .color(Color32::WHITE)
            .strong()
            .size(14.5),
    )
    .fill(BLUE)
    .corner_radius(8)
}
fn mode(prefs: &mut Settings, ui: &mut Ui) {
    if ui
        .selectable_label(prefs.output.mode == Mode::Video, "Video")
        .clicked()
    {
        prefs.output.mode = Mode::Video
    }
    if ui
        .selectable_label(prefs.output.mode != Mode::Video, "Alleen audio")
        .clicked()
    {
        prefs.output.mode = prefs.audio
    }
}
impl App {
    fn open(&self, ctx: &Context, path: PathBuf, folder: bool, select: bool) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            if let Err(msg) = desktop::open(&path, folder, select) {
                let _ = tx.send(Reply::Problem(msg));
                ctx.request_repaint();
            }
        });
    }
    fn pick(&mut self, ctx: &Context, id: Option<u64>) {
        if self.chooser_open {
            return;
        }
        self.chooser_open = true;
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let managed = [self.install.clone(), self.data.clone()];
        let folder = self.prefs.output.folder.clone();
        thread::spawn(move || {
            let path = rfd::FileDialog::new()
                .set_title("Downloadmap kiezen")
                .set_directory(folder)
                .pick_folder();
            if let Some(p) = path.as_ref()
                && let Err(e) = storage::workdir(p, &managed)
            {
                let _ = tx.send(Reply::Problem(e));
                let _ = tx.send(Reply::Folder(id, None));
            } else {
                let _ = tx.send(Reply::Folder(id, path));
            }
            ctx.request_repaint();
        });
    }
    fn enqueue(&mut self, links: Vec<String>) {
        for link in links {
            self.queue.add(link, self.prefs.output.clone());
        }
        self.text.clear();
        self.request_focus = true;
    }
    fn submit(&mut self, paste: Option<String>, explicit: bool) {
        self.note.clear();
        if let Some(text) = paste {
            if text.trim().is_empty() {
                self.note = "Geen tekst op het klembord. Typ een link of probeer opnieuw.".into();
                return;
            }
            if text.len() > 1024 * 1024 {
                self.note = "De invoer is te lang. Plak minder links tegelijk.".into();
                return;
            }
            self.text = text;
            if !explicit && !self.prefs.auto_paste {
                return;
            }
        }
        let b = input::batch(&self.text, |url| {
            self.queue.duplicate(url, &self.prefs.output)
        });
        if let Some(id) = b.highlight {
            self.mark = Some((id, Instant::now()));
        }
        if self.text.trim().lines().count() > 1 {
            self.text.clear();
            self.dialog = Some(Dialog::Batch(b))
        } else if b.duplicates > 0 {
            self.note = input::DUPLICATE.into();
            self.text.clear();
            self.request_focus = true;
        } else if b.links.is_empty() {
            self.note = input::INVALID.into();
        } else {
            self.enqueue(b.links)
        }
    }
    fn clipboard(&mut self, explicit: bool) {
        match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
            Ok(raw) => self.submit(Some(raw), explicit),
            Err(_) => {
                self.note =
                    "Geen tekst beschikbaar op het klembord. Typ een link of probeer opnieuw."
                        .into()
            }
        }
    }
    fn entry(&mut self, ui: &mut Ui) {
        let id = Id::new("videolink");
        let focused = ui.memory(|m| m.has_focus(id));
        if self.dialog.is_some() || self.chooser_open {
            ui.input_mut(|i| i.events.retain(|e| !matches!(e, Event::Paste(_))));
        }
        if self.dialog.is_none()
            && !self.chooser_open
            && let Some(s) = ui.input_mut(|i| {
                let mut first = None;
                i.events.retain(|e| {
                    if let Event::Paste(value) = e {
                        if first.is_none() {
                            first = Some(value.clone())
                        }
                        false
                    } else {
                        true
                    }
                });
                first
            })
        {
            self.submit(Some(s), false)
        }
        let manual = !self.text.trim().is_empty();
        let narrow = ui.available_width() < 545.;
        let button_width = if manual { 145. } else { 233. };
        let edit_width = ui.available_width() - if narrow { 0. } else { button_width + 10. };
        let mut start = false;
        let mut paste = false;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 10.;
            let edit = TextEdit::singleline(&mut self.text)
                .id(id)
                .hint_text("Plak hier een videolink")
                .font(FontId::proportional(16.))
                .vertical_align(Align::Center)
                .margin(Margin::symmetric(12, 9))
                .desired_width((edit_width - 24.).max(60.))
                .char_limit(1024 * 1024);
            let edit = ui.add_sized([edit_width, 44.], edit);
            if self.request_focus && self.dialog.is_none() {
                edit.request_focus();
                self.request_focus = false;
            }
            if edit.changed() {
                self.note.clear()
            }
            if self.dialog.is_none()
                && (focused || edit.lost_focus())
                && ui.input(|i| i.key_pressed(Key::Enter))
            {
                start = true
            }
            edit.context_menu(|ui| {
                if ui.button("Plakken").clicked() {
                    paste = true;
                    ui.close()
                }
                if ui.button("Plakken en downloaden").clicked() {
                    self.clipboard(true);
                    ui.close()
                }
                if ui.button("Wissen").clicked() {
                    self.text.clear();
                    ui.close()
                }
            });
            let button = if manual {
                primary("Downloaden")
            } else {
                primary("      Plakken en downloaden")
            };
            let response = ui
                .add_sized(
                    [
                        if narrow {
                            ui.available_width().max(edit_width)
                        } else {
                            button_width
                        },
                        44.,
                    ],
                    button,
                )
                .on_hover_text(if manual {
                    "Download de ingevulde link (Enter)"
                } else {
                    "Lees de link van het klembord en start direct"
                });
            if !manual {
                let c = response.rect.center() + vec2(-91., 0.);
                let stroke = Stroke::new(1.6_f32, Color32::WHITE);
                ui.painter().rect_stroke(
                    Rect::from_center_size(c + vec2(0., 1.), vec2(13., 16.)),
                    2,
                    stroke,
                    StrokeKind::Inside,
                );
                ui.painter().rect(
                    Rect::from_center_size(c - vec2(0., 7.), vec2(7., 4.)),
                    1,
                    BLUE,
                    stroke,
                    StrokeKind::Middle,
                );
                ui.painter()
                    .line_segment([c + vec2(-3., 0.), c + vec2(3., 0.)], stroke);
                ui.painter()
                    .line_segment([c + vec2(-3., 4.), c + vec2(2., 4.)], stroke);
            }
            if response.clicked() {
                if manual {
                    start = true
                } else {
                    self.clipboard(true)
                }
            }
        });
        if paste {
            self.clipboard(false)
        } else if start {
            self.submit(None, true)
        }
        ui.horizontal_wrapped(|ui| {
            mode(&mut self.prefs, ui);
            let opt = &self.prefs.output;
            let info = if opt.mode == Mode::Video {
                format!("·   {}   ·   MP4   ·", opt.quality())
            } else {
                format!("·   {}   ·", opt.format())
            };
            ui.weak(info);
            let folder = opt.folder.file_name().unwrap_or_default().to_string_lossy();
            let label = if folder.chars().count() > 24 {
                folder.chars().take(21).collect::<String>() + "…"
            } else {
                folder.to_string()
            };
            if ui
                .link(if label.is_empty() {
                    "Map kiezen".into()
                } else {
                    label
                })
                .on_hover_text(opt.folder.display().to_string())
                .clicked()
            {
                if opt.folder.as_os_str().is_empty() {
                    self.pick(ui.ctx(), None)
                } else {
                    self.open(ui.ctx(), opt.folder.clone(), true, false)
                }
            }
        });
        if !self.note.is_empty() {
            ui.horizontal_wrapped(|ui| {
                let color = if ui.visuals().dark_mode {
                    Color32::from_rgb(255, 208, 129)
                } else {
                    Color32::from_rgb(139, 72, 5)
                };
                ui.label(RichText::new(&self.note).color(color));
                if ui.small_button("Sluiten").clicked() {
                    self.note.clear()
                }
            });
        }
    }
    fn body(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.add(egui::Image::new(&self.logo).fit_to_exact_size(vec2(35., 35.)));
            ui.label(RichText::new(NAME).size(24.).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add(Button::new(RichText::new("⚙  Instellingen").size(14.)).frame(false))
                    .on_hover_text("Instellingen")
                    .clicked()
                {
                    self.dialog = Some(Dialog::Settings)
                }
            });
        });
        ui.add_space(10.);
        self.entry(ui);
        ui.add_space(10.);
        ui.separator();
        ui.add_space(2.);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Wachtrij").size(17.).strong());
            if !self.queue.tasks.is_empty() {
                ui.weak(self.queue.tasks.len().to_string());
            }
            if self
                .queue
                .tasks
                .iter()
                .any(|t| matches!(t.status, Status::Done(_)))
            {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .link("Voltooide taken wissen")
                        .on_hover_text("Bestanden blijven bewaard")
                        .clicked()
                    {
                        self.queue
                            .tasks
                            .retain(|t| !matches!(t.status, Status::Done(_)))
                    }
                });
            }
        });
        if self.queue.tasks.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(((ui.available_height() - 132.) / 2.).max(0.));
                if ui.available_height() > 120. {
                    let (r, _) = ui.allocate_exact_size(vec2(60., 60.), Sense::hover());
                    let c = r.center();
                    let p = ui.painter();
                    p.circle_filled(
                        c,
                        30.,
                        if ui.visuals().dark_mode {
                            Color32::from_rgb(37, 54, 93)
                        } else {
                            Color32::from_rgb(227, 236, 255)
                        },
                    );
                    let s = Stroke::new(2.5_f32, ui.visuals().hyperlink_color);
                    p.line_segment([c + vec2(0., -13.), c + vec2(0., 5.)], s);
                    p.add(Shape::line(
                        vec![c + vec2(-7., -2.), c + vec2(0., 5.), c + vec2(7., -2.)],
                        s,
                    ));
                    p.add(Shape::line(
                        vec![
                            c + vec2(-13., 5.),
                            c + vec2(-13., 12.),
                            c + vec2(13., 12.),
                            c + vec2(13., 5.),
                        ],
                        s,
                    ));
                    ui.add_space(2.);
                }
                ui.label(RichText::new("Je wachtrij is leeg").strong().size(17.));
                ui.weak(if self.prefs.auto_paste {
                    "Kopieer een videolink en druk hier op Ctrl+V."
                } else {
                    "Plak een videolink en klik op Downloaden."
                });
            });
        } else {
            let mut next = None;
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for (i, t) in self.queue.tasks.iter().enumerate() {
                        let mark = self
                            .mark
                            .is_some_and(|(id, when)| id == t.id && when.elapsed().as_secs() < 3);
                        if let Some(a) = ui.push_id(t.id, |ui| rows::row(ui, t, mark)).inner {
                            next = Some((i, a))
                        }
                    }
                });
            if let Some((i, action)) = next {
                match action {
                    Action::Cancel => self.queue.tasks[i].cancel(),
                    Action::Retry => self.queue.tasks[i].retry(None),
                    Action::Choose(choice) => self.queue.tasks[i].retry(Some(choice)),
                    Action::Remove => {
                        self.queue.tasks.remove(i);
                    }
                    Action::Open(path, select) => self.open(ui.ctx(), path, false, select),
                    Action::Details(s) => self.dialog = Some(Dialog::Details(s)),
                    Action::Relocate => self.pick(ui.ctx(), Some(self.queue.tasks[i].id)),
                }
            }
        }
    }
    fn downloads(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            mode(&mut self.prefs, ui);
        });
        let video = self.prefs.output.mode == Mode::Video;
        if video {
            ui.horizontal_wrapped(|ui| {
                ui.label("Kwaliteit");
                ComboBox::from_id_salt("kwaliteit")
                    .selected_text(self.prefs.output.quality())
                    .show_ui(ui, |ui| {
                        for l in LIMITS {
                            ui.selectable_value(
                                &mut self.prefs.output.limit,
                                l,
                                l.map_or_else(
                                    || "Beste kwaliteit".into(),
                                    |x| format!("Maximaal {x}p"),
                                ),
                            );
                        }
                    });
                ui.weak("Bij voorkeur MP4");
            });
        } else {
            ui.horizontal_wrapped(|ui| {
                for (v, s) in [
                    (Mode::M4a, "M4A"),
                    (Mode::Mp3, "MP3"),
                    (Mode::Original, "Originele audio"),
                ] {
                    if ui.selectable_value(&mut self.prefs.audio, v, s).clicked() {
                        self.prefs.output.mode = v;
                    }
                }
            });
        }
        ui.add(Label::new(self.prefs.output.folder.display().to_string()).truncate())
            .on_hover_text(self.prefs.output.folder.display().to_string());
        ui.horizontal_wrapped(|ui| {
            if ui.button("Map kiezen…").clicked() {
                self.pick(ui.ctx(), None)
            }
            if ui.button("Map openen").clicked() {
                self.open(ui.ctx(), self.prefs.output.folder.clone(), true, false)
            }
        });
        if !self.note.is_empty() {
            ui.label(&self.note);
        }
        ui.horizontal_wrapped(|ui| {
            ui.label("Gelijktijdige taken");
            for n in 1..=4 {
                ui.selectable_value(&mut self.prefs.workers, n, n.to_string());
            }
        });
        ui.checkbox(
            &mut self.prefs.auto_paste,
            "Automatisch starten bij plakken",
        );
    }
    fn appearance(&mut self, ui: &mut Ui) {
        ui.label("Thema");
        ui.horizontal_wrapped(|ui| {
            for (theme, label) in [
                (Theme::Windows, "Windows volgen"),
                (Theme::Licht, "Licht"),
                (Theme::Donker, "Donker"),
            ] {
                ui.selectable_value(&mut self.prefs.theme, theme, label);
            }
        });
    }
    fn maintenance(&mut self, ui: &mut Ui) {
        self.maintenance.view(ui, &mut self.prefs.auto_update);
        ui.collapsing("Over VideoHaler",|ui|{
            ui.label(format!("{NAME} {}",env!("CARGO_PKG_VERSION")));
            ui.label("Download alleen als je daarvoor toestemming hebt en de voorwaarden dit toestaan. De bron ontvangt je verzoek. Updatecontroles maken contact met GitHub. Ondersteuning van websites kan veranderen.");
            if ui.link("Licenties bekijken").clicked(){self.open(ui.ctx(),self.install.join("licenses"),true,false)}
        });
    }
    fn modal(&mut self, ctx: &Context) {
        let Some(dialog) = self.dialog.take() else {
            return;
        };
        let mut close = false;
        let width = (ctx.content_rect().width() - 90.).clamp(280., 475.);
        // egui onthoudt per Area de vorige afmetingen. Deel de hoogte van
        // de korte bevestigingen niet met het venster met tabbladen.
        let resp = Modal::new(Id::new(("dialog", std::mem::discriminant(&dialog))))
            .frame(
                Frame::window(&ctx.style())
                    .inner_margin(20)
                    .corner_radius(13),
            )
            .show(ctx, |ui| {
                ui.set_width(width);
                match &dialog {
                    Dialog::Settings => {
                        ui.horizontal(|ui| {
                            ui.heading("Instellingen");
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.add(primary("Gereed")).clicked() {
                                    close = true;
                                }
                            });
                        });
                        ui.horizontal_wrapped(|ui| {
                            for (i, s) in ["Downloads", "Weergave", "Onderhoud"]
                                .into_iter()
                                .enumerate()
                            {
                                ui.selectable_value(&mut self.section, i as u8, s);
                            }
                        });
                        ui.separator();
                        let h = (ctx.content_rect().height() - 170.).clamp(125., 250.);
                        ScrollArea::vertical()
                            .id_salt(self.section)
                            .max_height(h)
                            .min_scrolled_height(h)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.set_min_height(h.min(225.));
                                match self.section {
                                    1 => self.appearance(ui),
                                    2 => self.maintenance(ui),
                                    _ => self.downloads(ui),
                                }
                            });
                    }
                    Dialog::Batch(b) => {
                        ui.heading("Meerdere links");
                        ui.label(format!(
                            "{} geldig   ·   {} dubbel   ·   {} ongeldig",
                            b.links.len(),
                            b.duplicates,
                            b.invalid
                        ));
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !b.links.is_empty(),
                                    primary("Geldige links toevoegen"),
                                )
                                .clicked()
                            {
                                self.enqueue(b.links.clone());
                                close = true;
                            }
                            if ui.button("Annuleren").clicked() {
                                self.text.clear();
                                close = true;
                            }
                        });
                    }
                    Dialog::Details(msg) => {
                        ui.heading("Details");
                        ui.label(msg);
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Details kopiëren").clicked() {
                                ctx.copy_text(msg.clone())
                            }
                            if ui.button("Sluiten").clicked() {
                                close = true
                            }
                        });
                    }
                    Dialog::Exit => {
                        ui.heading("Er staan nog taken in de wachtrij");
                        ui.label("Bij stoppen gaan onvoltooide downloads verloren.");
                        ui.horizontal_wrapped(|ui| {
                            if ui.add(primary("Doorgaan met downloaden")).clicked() {
                                close = true
                            }
                            if ui.button("Taken stoppen en afsluiten").clicked() {
                                self.quitting = true;
                                for task in &mut self.queue.tasks {
                                    task.cancel()
                                }
                                close = true
                            }
                        });
                    }
                }
            });
        if !close && !resp.should_close() {
            self.dialog = Some(dialog)
        } else {
            self.request_focus = true;
            ctx.request_repaint()
        }
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let before = self.prefs.clone();
        self.queue.poll();
        while let Ok(reply) = self.rx.try_recv() {
            match reply {
                Reply::Problem(e) => self.note = e,
                Reply::Folder(id, path) => {
                    self.chooser_open = false;
                    if let Some(p) = path {
                        self.note.clear();
                        if let Some(id) = id {
                            if let Some(t) = self.queue.tasks.iter_mut().find(|t| {
                                t.id == id
                                    && matches!(t.status, Status::Relocate(_) | Status::Failed(_))
                            }) {
                                t.options.folder = p;
                                t.retry(None)
                            }
                        } else {
                            self.prefs.output.folder = p
                        }
                    }
                }
            }
        }
        if ctx.input(|i| i.viewport().close_requested()) && self.queue.active() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if !self.quitting {
                self.dialog = Some(Dialog::Exit)
            }
        }
        if self.quitting && !self.queue.active() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        ctx.set_theme(match self.prefs.theme {
            Theme::Windows => ThemePreference::System,
            Theme::Licht => ThemePreference::Light,
            Theme::Donker => ThemePreference::Dark,
        });
        CentralPanel::default()
            .frame(Frame::central_panel(&ctx.style()).inner_margin(Margin::symmetric(22, 18)))
            .show(ctx, |ui| {
                if self.quitting {
                    ui.disable()
                }
                self.body(ui)
            });
        self.modal(ctx);
        if !self.quitting {
            self.maintenance
                .tick(self.prefs.auto_update, &mut self.queue);
            self.maintenance
                .schedule(&mut self.queue, self.prefs.workers);
        }
        let view = ctx.input(|i| i.viewport().clone());
        if let (Some(r), Some(bounds)) = (view.inner_rect, view.outer_rect)
            && view.maximized != Some(true)
            && view.minimized != Some(true)
        {
            let a = [bounds.left(), bounds.top(), r.width(), r.height()];
            if a != self.prefs.window.unwrap_or_default() && desktop::valid_window(&a) {
                self.prefs.window = Some(a);
            }
        }
        if self.prefs != before {
            self.last_save = Some(Instant::now());
            ctx.request_repaint_after(Duration::from_millis(450))
        }
        if self
            .last_save
            .is_some_and(|t| t.elapsed() >= Duration::from_millis(400))
        {
            let _ = self.save.send(self.prefs.clone());
            self.last_save = None
        }
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        let _ = self.prefs.save(&self.data);
    }
}
