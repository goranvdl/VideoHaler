use eframe::egui::{self, *};
use std::path::PathBuf;
use videohaler::{
    engine::{Choice, Mode},
    i18n::{Language, language, tr},
    queue::{Status, Task},
};
pub enum Action {
    Cancel,
    Retry,
    Choose(Choice),
    Details(String),
    Remove,
    Open(PathBuf, bool),
    Relocate,
}
fn amount(n: f64) -> String {
    let (value, unit) = if n >= 1e9 {
        (n / 1e9, "GB")
    } else if n >= 1e6 {
        (n / 1e6, "MB")
    } else if n >= 1e3 {
        (n / 1e3, "kB")
    } else {
        (n, "B")
    };
    let text = format!("{value:.1} {unit}");
    match language() {
        Language::English => text,
        Language::Dutch => text.replace('.', ","),
    }
}
fn duration(t: f64) -> String {
    let t = t as u64;
    if t < 3600 {
        format!("{}:{:02}", t / 60, t % 60)
    } else {
        format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
    }
}
fn placeholder(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(82., 50.), Sense::hover());
    let p = ui.painter();
    p.rect_filled(
        rect,
        7,
        if ui.visuals().dark_mode {
            Color32::from_rgb(44, 55, 80)
        } else {
            Color32::from_rgb(227, 235, 251)
        },
    );
    let c = rect.center();
    p.add(Shape::convex_polygon(
        vec![c + vec2(-5., -8.), c + vec2(-5., 8.), c + vec2(8., 0.)],
        ui.visuals().hyperlink_color,
        Stroke::NONE,
    ));
}
fn progress(ui: &mut Ui, t: &Task) {
    let Some(p) = &t.progress else {
        ui.horizontal_wrapped(|ui| {
            ui.add(Spinner::new().size(14.));
            ui.label(&t.stage);
        });
        return;
    };
    let mut line = t.stage.clone();
    if let Some(total) = p.total.filter(|&x| x > 0) {
        let portion = (p.bytes as f32 / total as f32).clamp(0., 1.);
        ui.add(
            ProgressBar::new(portion)
                .fill(crate::BLUE)
                .desired_height(5.),
        );
        line += &format!(
            "  ·  {:.0}%  ·  {} {} {}",
            portion * 100.,
            amount(p.bytes as f64),
            tr("of", "van"),
            amount(total as f64)
        );
    } else {
        ui.add(Spinner::new().size(14.));
        line += &format!("  ·  {}", amount(p.bytes as f64))
    }
    if let Some(speed) = p.speed.filter(|s| s.is_finite() && *s > 0.) {
        line += &format!("  ·  {}/s", amount(speed))
    }
    if let Some(eta) = p.eta.filter(|s| s.is_finite() && *s >= 0.) {
        let remaining = if eta < 60. {
            format!("{eta:.0} {}", tr("s", "sec"))
        } else {
            duration(eta)
        };
        line += &match language() {
            Language::English => format!("  ·  {remaining} left"),
            Language::Dutch => format!("  ·  nog {remaining}"),
        };
    }
    ui.label(RichText::new(line).size(13.));
}
pub fn row(ui: &mut Ui, t: &Task, mark: bool) -> Option<Action> {
    let mut action = None;
    let border = if mark {
        Stroke::new(2_f32, crate::BLUE)
    } else {
        ui.visuals().widgets.noninteractive.bg_stroke
    };
    let frame = Frame::new()
        .fill(ui.visuals().extreme_bg_color)
        .stroke(border)
        .corner_radius(10)
        .inner_margin(13);
    let response = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            if ui.available_width() >= 410. {
                if let Some(i) = &t.image {
                    ui.add(
                        egui::Image::new(i)
                            .fit_to_exact_size(vec2(82., 50.))
                            .corner_radius(6),
                    );
                } else {
                    placeholder(ui)
                }
                ui.add_space(4.);
            }
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 5.;
                let mut meta = format!(
                    "{}  ·  {}",
                    t.source,
                    if t.options.mode == Mode::Video {
                        "Video"
                    } else {
                        tr("Audio only", "Alleen audio")
                    }
                );
                if t.options.mode != Mode::Video {
                    meta += &format!("  ·  {}", t.options.format())
                }
                if let Some(secs) = t.duration {
                    meta += &format!("  ·  {}", duration(secs))
                }
                ui.horizontal(|ui| {
                    let cancel = matches!(t.status, Status::Running | Status::Waiting);
                    let w = (ui.available_width() - if cancel { 110. } else { 0. }).max(70.);
                    ui.allocate_ui_with_layout(
                        vec2(w, 22.),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.set_width(w);
                            ui.add(
                                Label::new(RichText::new(&t.title).size(16.).strong()).truncate(),
                            )
                            .on_hover_text(&t.title);
                        },
                    );
                    if cancel
                        && ui
                            .add_enabled(!t.stopping(), Button::new(tr("Cancel", "Annuleren")))
                            .clicked()
                    {
                        action = Some(Action::Cancel)
                    }
                });
                ui.add(Label::new(RichText::new(meta).size(13.).weak()).truncate());
                match &t.status {
                    Status::Waiting => {
                        ui.label(tr("Queued", "In wachtrij"));
                    }
                    Status::Running if t.stopping() => {
                        ui.label(tr("Cancelling…", "Bezig met annuleren…"));
                    }
                    Status::Running => progress(ui, t),
                    Status::Done(m) => {
                        let dim = if m.width > 0 {
                            format!("{} × {}  ·  ", m.width, m.height)
                        } else {
                            String::new()
                        };
                        let ext = m
                            .path
                            .extension()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_uppercase();
                        ui.horizontal_wrapped(|ui| {
                            let green = if ui.visuals().dark_mode {
                                Color32::from_rgb(108, 228, 190)
                            } else {
                                Color32::from_rgb(0, 116, 85)
                            };
                            let (area, _) = ui.allocate_exact_size(vec2(14., 16.), Sense::hover());
                            let c = area.center();
                            ui.painter().add(Shape::line(
                                vec![c + vec2(-6., 0.), c + vec2(-2., 4.), c + vec2(6., -5.)],
                                Stroke::new(2_f32, green),
                            ));
                            ui.label(
                                RichText::new(tr("Completed", "Voltooid"))
                                    .color(green)
                                    .strong(),
                            );
                            ui.label(format!("{dim}{ext}  ·  {}", amount(m.size as f64)));
                            if m.silent {
                                ui.label(tr(
                                    "This source has no audio.",
                                    "Deze bron heeft geen geluid.",
                                ));
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .button(tr("Open file", "Bestand openen"))
                                .on_hover_text(m.path.display().to_string())
                                .clicked()
                            {
                                action = Some(Action::Open(m.path.clone(), false))
                            }
                            if ui
                                .button(tr("Show in File Explorer", "In Verkenner tonen"))
                                .clicked()
                            {
                                action = Some(Action::Open(m.path.clone(), true))
                            }
                            if ui.link(tr("Remove from list", "Uit lijst")).clicked() {
                                action = Some(Action::Remove)
                            }
                        });
                    }
                    Status::Cancelled | Status::Failed(_) => {
                        if let Status::Failed(reason) = &t.status {
                            ui.label(
                                RichText::new(format!("{}  ·  {reason}", tr("Failed", "Mislukt")))
                                    .color(ui.visuals().error_fg_color),
                            );
                        } else {
                            ui.label(tr("Cancelled", "Geannuleerd"));
                        }
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(tr("Retry", "Opnieuw proberen")).clicked() {
                                action = Some(Action::Retry)
                            }
                            if matches!(t.status, Status::Failed(_))
                                && ui.link(tr("Change folder", "Andere map")).clicked()
                            {
                                action = Some(Action::Relocate);
                            }
                            if let Status::Failed(msg) = &t.status
                                && ui.link("Details").clicked()
                            {
                                action = Some(Action::Details(format!(
                                    "{}  ·  {}\n{} · {}\n{}\n\n{}",
                                    t.source,
                                    t.options.format(),
                                    tr("Stage", "Fase"),
                                    t.stage,
                                    msg,
                                    t.options.quality()
                                )))
                            }
                            if ui.link(tr("Remove from list", "Uit lijst")).clicked() {
                                action = Some(Action::Remove)
                            }
                        });
                    }
                    Status::Choosing(choices) => {
                        ui.strong(tr("Choose a format", "Keuze nodig"));
                        for c in choices {
                            if ui.button(&c.label).clicked() {
                                action = Some(Action::Choose(c.clone()))
                            }
                        }
                        if ui.link(tr("Cancel", "Annuleren")).clicked() {
                            action = Some(Action::Cancel)
                        }
                    }
                    Status::Relocate(reason) => {
                        ui.label(format!(
                            "{}  ·  {reason}",
                            tr("Choose a folder", "Keuze nodig")
                        ));
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .button(tr("Choose another folder", "Andere map kiezen"))
                                .clicked()
                            {
                                action = Some(Action::Relocate)
                            }
                            if ui.link(tr("Cancel", "Annuleren")).clicked() {
                                action = Some(Action::Cancel)
                            }
                        });
                    }
                }
            });
        });
    });
    if mark {
        response.response.scroll_to_me(Some(Align::Center))
    }
    action
}
