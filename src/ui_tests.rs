//! Dezelfde UI-code zonder besturingssysteemvenster of actieve downloadwerkers.
use super::*;

// The application language is shared across UI and worker threads.
static LANGUAGE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn first_launch_shows_both_choices_and_waits_for_permission() {
    let _guard = LANGUAGE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let ctx = Context::default();
    let dir = tempfile::tempdir().unwrap();
    let mut a = app(&ctx, dir.path());
    let mut setup = first_run::Setup::default();

    for (w, h) in [(480., 360.), (780., 540.)] {
        let mut visible = 0;
        for _ in 0..3 {
            let frame = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, h))),
                    ..Default::default()
                },
                |ctx| {
                    assert!(!setup.show(ctx, dir.path(), &a.logo, &mut a.prefs));
                },
            );
            visible = frame
                .shapes
                .iter()
                .filter(|s| {
                    matches!(&s.shape, Shape::Text(t)
                if matches!(t.galley.text(),"Install all tools"|"Choose local folder…") &&
                    s.clip_rect.contains(t.pos+t.galley.size()/2.0))
                })
                .count();
        }
        assert_eq!(visible, 2);
    }
    assert!(!dir.path().join("tools").exists());
    assert!(!a.prefs.auto_update);
}

fn app(ctx: &Context, dir: &std::path::Path) -> App {
    let (tx, rx) = mpsc::channel();
    let (save, _) = mpsc::channel();
    let mut prefs = Settings {
        auto_update: false,
        ..Settings::default()
    };
    prefs.output.folder = dir.to_owned();
    App {
        setup: None,
        queue: Queue::new(ctx, dir, dir),
        maintenance: Maintenance::new(ctx, dir, dir),
        prefs,
        install: dir.to_owned(),
        data: dir.to_owned(),
        logo: ctx.load_texture("test", ColorImage::filled([8, 8], BLUE), Default::default()),
        text: String::new(),
        note: String::new(),
        dialog: None,
        mark: None,
        request_focus: true,
        quitting: false,
        chooser_open: false,
        section: 0,
        tx,
        rx,
        save,
        last_save: None,
    }
}
fn frame(a: &mut App, ctx: &Context, events: Vec<Event>, size: Vec2, scale: f32) {
    let mut input = RawInput {
        events,
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
        ..Default::default()
    };
    input
        .viewports
        .get_mut(&ViewportId::ROOT)
        .unwrap()
        .native_pixels_per_point = Some(scale);
    let output = ctx.run(input, |ctx| {
        let panel = CentralPanel::default()
            .frame(Frame::central_panel(&ctx.style()).inner_margin(Margin::symmetric(22, 18)))
            .show(ctx, |ui| a.body(ui));
        assert!(
            panel.response.rect.width() <= size.x + 1.,
            "{:?}",
            panel.response.rect
        );
        a.modal(ctx);
    });
    assert_eq!(output.pixels_per_point, scale);
    assert!(!output.shapes.is_empty());
    assert!(!ctx.tessellate(output.shapes, scale).is_empty());
}
#[test]
fn settings_after_batch_still_show_all_controls() {
    let _guard = LANGUAGE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let ctx = Context::default();
    let dir = tempfile::tempdir().unwrap();
    let mut a = app(&ctx, dir.path());
    a.dialog = Some(Dialog::Batch(Batch::default()));
    let size = vec2(780., 540.);
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], size, 1.);
    }
    a.dialog = Some(Dialog::Settings);
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], size, 1.);
    }
    let output = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            ..Default::default()
        },
        |ctx| a.modal(ctx),
    );
    let last = output.shapes.iter().any(|s| {
        matches!(&s.shape,Shape::Text(t)
        if t.galley.text().contains("Start automatically") &&
        s.clip_rect.contains(t.pos+t.galley.size()/2.0))
    });
    let ypos = |name: &str| {
        output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == name => Some(t.pos.y),
                _ => None,
            })
            .unwrap_or_else(|| panic!("Geen tekst {name}"))
    };
    assert!(
        ypos("Video") > ypos("Maintenance") + 16.,
        "Eerste optie overlapt de tabbladen, {} / {}",
        ypos("Video"),
        ypos("Maintenance")
    );
    assert!(
        last,
        "Laatste instelling onzichtbaar na bevestigingsvenster"
    );
}
#[test]
fn paste_once_context_and_snapshot() {
    let _guard = LANGUAGE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let ctx = Context::default();
    let dir = tempfile::tempdir().unwrap();
    let mut a = app(&ctx, dir.path());
    let link = "https://example.test/clip.mp4?token=uiterstGevoelig";
    let p = Event::Paste(link.into());
    let draw = |a: &mut App, v| frame(a, &ctx, v, vec2(780., 540.), 1.);
    draw(&mut a, vec![]);
    draw(
        &mut a,
        vec![
            Event::Key {
                key: Key::V,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            },
            p.clone(),
            p.clone(),
        ],
    );
    assert_eq!(a.queue.tasks.len(), 1);
    assert!(a.note.is_empty() && a.text.is_empty());
    draw(&mut a, vec![p.clone()]);
    assert_eq!(a.note, input::duplicate());
    a.dialog = Some(Dialog::Settings);
    draw(
        &mut a,
        vec![Event::Paste("https://example.test/ignored".into())],
    );
    assert!(a.text.is_empty());
    assert_eq!(a.queue.tasks.len(), 1);
    a.dialog = None;
    a.prefs.output.mode = Mode::Mp3;
    a.prefs.auto_paste = false;
    draw(&mut a, vec![p]);
    assert_eq!(a.text, link);
    assert_eq!(a.queue.tasks.len(), 1);
    a.submit(None, true);
    assert_eq!(a.queue.tasks.len(), 2);
    assert_eq!(a.queue.tasks[0].options.mode, Mode::Video);
    assert_eq!(a.queue.tasks[1].options.mode, Mode::Mp3);
    assert!(
        !serde_json::to_string(&a.prefs)
            .unwrap()
            .contains("Gevoelig")
    );
    a.submit(
        Some(format!(
            "{link}\nfout\nhttps://example.test/nieuw\nhttps://example.test/nieuw"
        )),
        true,
    );
    assert!(matches!(
        a.dialog,
        Some(Dialog::Batch(Batch {
            duplicates: 2,
            invalid: 1,
            ..
        }))
    ));
    a.dialog = None;
    a.submit(Some("  ".into()), true);
    assert!(a.note.contains("clipboard"));
}
#[test]
fn hundred_rows_at_three_dpi_scales() {
    let _guard = LANGUAGE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let ctx = Context::default();
    let dir = tempfile::tempdir().unwrap();
    let mut a = app(&ctx, dir.path());
    for i in 0..100 {
        a.queue
            .add(format!("https://example.test/{i}"), a.prefs.output.clone());
        let t = a.queue.tasks.last_mut().unwrap();
        t.title = format!("{i} – {}", "lange titel ".repeat(45));
        t.status = match i % 5 {
            0 => Status::Done(videohaler::queue::Media {
                path: dir.path().join("clip.mp4"),
                width: 3840,
                height: 2160,
                size: 200_000_000,
                silent: false,
            }),
            1 => Status::Failed("Fout tijdens het samenvoegen".into()),
            2 => Status::Cancelled,
            3 => Status::Running,
            _ => Status::Waiting,
        }
    }
    for theme in [ThemePreference::Light, ThemePreference::Dark] {
        ctx.set_theme(theme);
        for scale in [1., 1.5, 2.] {
            for size in [vec2(480., 360.), vec2(780., 540.)] {
                frame(&mut a, &ctx, vec![], size, scale);
                assert_eq!(a.queue.tasks.len(), 100);
            }
        }
    }
}

#[test]
fn language_picker_changes_first_run_and_settings_without_restart() {
    let _guard = LANGUAGE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            i18n::set_language(Language::English);
        }
    }
    let _reset = Reset;
    let ctx = Context::default();
    let dir = tempfile::tempdir().unwrap();
    let mut a = app(&ctx, dir.path());
    let mut setup = first_run::Setup::default();
    let render = |a: &mut App, setup: &mut first_run::Setup, events: Vec<Event>| {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(780., 540.))),
                events,
                ..Default::default()
            },
            |ctx| {
                if a.dialog.is_some() {
                    a.modal(ctx);
                } else {
                    assert!(!setup.show(ctx, dir.path(), &a.logo, &mut a.prefs));
                }
            },
        )
    };
    let find = |output: &FullOutput, name: &str| {
        output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == name => {
                    let pos = t.pos + t.galley.size() / 2.;
                    s.clip_rect.contains(pos).then_some(pos)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("Missing control {name}"))
    };
    for (prev, label, lang, next) in [
        (
            "Install all tools",
            "Nederlands",
            Language::Dutch,
            "Alle hulpmiddelen installeren",
        ),
        ("Weergave", "English", Language::English, "Appearance"),
    ] {
        for _ in 0..3 {
            render(&mut a, &mut setup, vec![]);
        }
        let output = render(&mut a, &mut setup, vec![]);
        find(&output, prev);
        let pos = find(&output, label);
        for pressed in [true, false] {
            render(
                &mut a,
                &mut setup,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
        let output = render(&mut a, &mut setup, vec![]);
        find(&output, next);
        assert_eq!(a.prefs.language, lang);
        assert_eq!(i18n::language(), lang);
        a.prefs.save(dir.path()).unwrap();
        assert_eq!(Settings::load(dir.path()).0.language, lang);
        a.section = 1;
        a.dialog = Some(Dialog::Settings);
    }
    assert!(!dir.path().join("tools").exists());
}
