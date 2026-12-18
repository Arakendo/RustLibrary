use rustlibrary_corpus_ui::{inspector::Inspector, model::Intent};
#[test]
fn keys_and_disclosure_are_checked_without_renderers() {
    let mut app = Inspector::default();
    app.execute("route", "actions").unwrap();
    assert!(
        app.execute("choose", "export")
            .unwrap_err()
            .contains("unavailable")
    );
    app.execute("route", "samples").unwrap();
    assert!(app.command(Intent::Select("revision", "1")).is_err());
    for (verb, key) in [
        ("choose", "6"),
        ("route", "revisions"),
        ("choose", "1"),
        ("route", "samples"),
    ] {
        app.execute(verb, key).unwrap();
    }
    assert_eq!(app.page().local[0].selected, "6");
    assert_eq!(
        app.execute("inspect", "digest").unwrap(),
        format!("{}1", "a".repeat(63))
    );
    assert_eq!(
        app.execute("copy", "reference").unwrap_err(),
        "Copy disabled"
    );
    assert_eq!(
        app.command(Intent::Inspect("reference")).unwrap_err(),
        "Exact value unavailable"
    );
    assert_eq!(
        app.execute("inspect", "unknown").unwrap_err(),
        "Unknown property"
    );
    let fields = app.page().properties;
    assert!(fields.iter().any(|p| p.display().contains("[shortened]")));
    assert!(
        fields
            .iter()
            .all(|p| !p.display().chars().any(char::is_control))
    );
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_ui-automation"))
        .args(["--inspector", "copy", "reference"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap().trim(),
        "Copy disabled"
    );
}
#[cfg(feature = "terminal")]
#[test]
fn terminal_return_resize_and_inspection() {
    use crossterm::event::{KeyCode::*, KeyEvent, KeyModifiers};
    use rustlibrary_corpus_ui::terminal::TerminalAdapter;
    let mut app = Inspector::default();
    let mut adapter = TerminalAdapter::default();
    let draw = |adapter: &mut TerminalAdapter, app: &Inspector, w, h| {
        let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
        t.draw(|f| adapter.render(f, &app.view())).unwrap();
        t.backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>()
    };
    let screen = draw(&mut adapter, &app, 80, 24);
    for expected in [
        "Record inspector",
        "[Samples]",
        "[empty]",
        "[omitted]",
        "[unavailable]",
        "Étiquette",
        "[shortened]",
    ] {
        assert!(screen.contains(expected), "{screen}");
    }
    for last in ['1', '2'] {
        assert!(screen.contains(&format!("{}{last}", "a".repeat(63))))
    }
    assert!(!screen.contains("Progress:"));
    for k in [Down, End, Up, Right, Down, Home, Up, Left] {
        if let Some(intent) = adapter.key(KeyEvent::new(k, KeyModifiers::NONE), &app.view()) {
            app.intent(intent)
        }
        draw(&mut adapter, &app, 80, 24);
    }
    assert_eq!(adapter.focused(), Some("sections"));
    assert_eq!(
        adapter.key(KeyEvent::new(Enter, KeyModifiers::NONE), &app.view()),
        None
    );
    assert_eq!(adapter.focused(), Some("sample"));
    assert!(draw(&mut adapter, &app, 32, 10).contains("Samples"));
    let screen = draw(&mut adapter, &app, 80, 24);
    assert!(screen.contains("Sample 6 / revision 1"), "{screen}");
    for k in [Down, Down, Enter, Down, Char('c')] {
        draw(&mut adapter, &app, 80, 24);
        if let Some(intent) = adapter.key(KeyEvent::new(k, KeyModifiers::NONE), &app.view()) {
            app.intent(intent)
        }
        if k == Enter {
            let top = draw(&mut adapter, &app, 24, 8);
            assert!(top.contains("PgUp/PgDn"));
            for _ in 0..5 {
                assert_eq!(
                    adapter.key(KeyEvent::new(PageDown, KeyModifiers::NONE), &app.view()),
                    None
                );
            }
            assert!(draw(&mut adapter, &app, 24, 8).contains("aaaa1"));
            assert_eq!(adapter.focused(), Some("digest"));
            for _ in 0..5 {
                adapter.key(KeyEvent::new(PageUp, KeyModifiers::NONE), &app.view());
            }
            assert_eq!(draw(&mut adapter, &app, 24, 8), top);
            assert_eq!(app.view().message, format!("{}1", "a".repeat(63)))
        }
    }
    assert!(draw(&mut adapter, &app, 80, 24).contains("Copy disabled"));
}
#[cfg(feature = "desktop-tests")]
#[test]
fn desktop_routes_preserve_local_keys_and_heading() {
    use eframe::egui;
    use egui_kittest::{Harness, kittest::Queryable};
    use rustlibrary_corpus_ui::{desktop, model::IntentBatch};
    for (w, h) in [(740., 500.), (1020., 620.), (1260., 620.)] {
        let mut gui = Harness::builder().with_size(egui::vec2(w, h)).build_state(
            |ctx, state: &mut (Inspector, IntentBatch)| {
                for i in state.1.begin(desktop::frame_id(ctx)) {
                    state.0.intent(i);
                }
                for i in desktop::render(ctx, &state.0.view()) {
                    state.1.push(i);
                }
                ctx.request_repaint();
            },
            (Inspector::default(), IntentBatch::default()),
        );
        gui.run_steps(3);
        for label in ["6", "Revisions", "1", "Samples", "Inspect exact"] {
            gui.get_by_label(label).click();
            gui.run_steps(4);
            for heading in [
                "Record inspector",
                "Samples",
                "Revisions",
                "Overview",
                "Details",
                "Actions",
            ] {
                let rect = gui.get_by_label(heading).raw_bounds().unwrap();
                assert!(
                    rect.y0 >= 0. && rect.y1 < f64::from(h) && rect.x1 <= f64::from(w),
                    "{heading} {rect:?}"
                );
            }
        }
        assert_eq!(gui.state().0.page().local[0].selected, "6");
        assert_eq!(
            gui.state().0.page().properties[0].display(),
            "Sample 6 / revision 1"
        );
        assert_eq!(gui.state().0.view().message, format!("{}1", "a".repeat(63)));
    }
}

#[cfg(feature = "terminal")]
#[test]
fn revisiting_details_keeps_section_focus_until_explicit_entry() {
    use crossterm::event::{KeyCode::*, KeyEvent, KeyModifiers};
    use rustlibrary_corpus_ui::terminal::TerminalAdapter;
    let mut app = Inspector::default();
    let mut adapter = TerminalAdapter::default();
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    for (key, route, focus) in [
        (Right, "revisions", "sections"),
        (Right, "overview", "sections"),
        (Right, "details", "sections"),
        (Down, "details", "record"),
        (Up, "details", "sections"),
        (Left, "overview", "sections"),
        (Right, "details", "sections"),
        (Right, "actions", "sections"),
        (Left, "details", "sections"),
        (Enter, "details", "record"),
        (Up, "details", "sections"),
        (BackTab, "details", "omitted"),
        (Tab, "details", "sections"),
        (Left, "overview", "sections"),
        (Right, "details", "sections"),
        (Enter, "details", "omitted"),
    ] {
        if let Some(intent) = adapter.key(KeyEvent::new(key, KeyModifiers::NONE), &app.view()) {
            app.intent(intent);
        }
        term.draw(|f| adapter.render(f, &app.view())).unwrap();
        assert_eq!(app.page().primary.selected, route);
        assert_eq!(adapter.focused(), Some(focus), "{key:?} on {route}");
    }
}

#[cfg(feature = "desktop-tests")]
#[test]
fn property_columns_reflow_and_copy_only_authorized_values() {
    use eframe::egui;
    use egui_kittest::{Harness, kittest::Queryable};
    use rustlibrary_corpus_ui::{desktop, model::IntentBatch};
    let mut app = Inspector::default();
    assert_eq!(app.copy_value("reference"), None);
    assert_eq!(app.view().message, "Copy disabled");
    let mut gui = Harness::builder()
        .with_size(egui::vec2(1260., 800.))
        .build_state(
            |ctx, state: &mut (Inspector, IntentBatch, Vec<String>)| {
                for event in state.1.begin(desktop::frame_id(ctx)) {
                    if let Intent::CopyValue(id) = event {
                        if let Some(value) = state.0.copy_value(id) {
                            state.2.push(value);
                        }
                    } else {
                        state.0.intent(event);
                    }
                }
                for event in desktop::render(ctx, &state.0.view()) {
                    state.1.push(event);
                }
                ctx.request_repaint();
            },
            (app, IntentBatch::default(), Vec::new()),
        );
    let digest = format!("{}1", "a".repeat(63));
    let reference = format!("{}2", "a".repeat(63));
    for width in [1260., 640., 390., 1020.] {
        gui.set_size(egui::vec2(width, 800.));
        gui.run_steps(5);
        let a = gui.get_by_label(&digest).raw_bounds().unwrap();
        let b = gui.get_by_label(&reference).raw_bounds().unwrap();
        let copy = gui.get_by_label("Copy").raw_bounds().unwrap();
        assert!((a.x0 - b.x0).abs() < 1.0);
        assert!(
            copy.x1 <= f64::from(width) - 19.0 && a.x1 <= f64::from(width) - 19.0,
            "{width} {a:?} {copy:?}"
        );
        if width > 900. {
            assert!(copy.x0 > a.x1)
        } else {
            assert!(copy.y0 >= a.y1)
        }
    }
    gui.get_by_label("Copy").click();
    gui.run_steps(5);
    assert_eq!(gui.state().2, vec![digest]);
}
#[test]
fn disclosure_checks_every_route_and_automation_diagnostics() {
    let mut app = Inspector::default();
    for route in ["samples", "revisions", "overview", "details", "actions"] {
        app.execute("route", route).unwrap();
        for key in ["reference", "omitted", "private"] {
            for (verb, intent, denial) in [
                ("copy", Intent::CopyValue(key), "Copy disabled"),
                ("inspect", Intent::Inspect(key), "Exact value unavailable"),
            ] {
                let expected = if route == "overview" || key == "private" {
                    "Unknown property"
                } else {
                    denial
                };
                assert_eq!(app.command(intent.clone()).unwrap_err(), expected);
                app.intent(intent);
                assert_eq!(app.view().message, expected);
                assert!(!format!("{:?}", app.view()).contains("WITHHELD"));
                assert_eq!(app.execute(verb, key).unwrap_err(), expected);
                let output = std::process::Command::new(env!("CARGO_BIN_EXE_ui-automation"))
                    .args(["--inspector", "route", route, verb, key])
                    .output()
                    .unwrap();
                assert_eq!(output.status.code(), Some(2));
                assert!(output.stdout.is_empty());
                assert_eq!(String::from_utf8(output.stderr).unwrap().trim(), expected);
            }
        }
    }
    let summary = app.execute("preview", "publication").unwrap();
    assert!(!summary.contains("WITHHELD"));
    assert!(!format!("{:?}", app.view()).contains("WITHHELD"));
    assert_eq!(app.copy_value("omitted"), None);
    assert!(app.history().is_empty());
}

#[cfg(feature = "terminal")]
#[test]
fn disclosure_terminal_shortcuts() {
    use crossterm::event::{KeyCode::*, KeyEvent, KeyModifiers};
    use rustlibrary_corpus_ui::terminal::TerminalAdapter;
    let mut app = Inspector::default();
    let mut adapter = TerminalAdapter::default();
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 32)).unwrap();
    let mut checked = vec![];
    for _ in 0..12 {
        term.draw(|f| adapter.render(f, &app.view())).unwrap();
        let screen = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(screen.contains("[omitted]") && !screen.contains("WITHHELD"));
        if let Some(id @ ("reference" | "omitted")) = adapter.focused() {
            for (key, reason) in [
                (Enter, "Exact value unavailable"),
                (Char('c'), "Copy disabled"),
            ] {
                let intent = adapter
                    .key(KeyEvent::new(key, KeyModifiers::NONE), &app.view())
                    .unwrap();
                app.intent(intent);
                assert_eq!(app.view().message, reason);
            }
            checked.push(id);
            if id == "omitted" {
                break;
            }
        }
        adapter.key(KeyEvent::new(Down, KeyModifiers::NONE), &app.view());
    }
    assert_eq!(checked, ["reference", "omitted"]);
}

#[cfg(feature = "desktop-tests")]
#[test]
fn disclosure_desktop_selection_and_accessibility() {
    use eframe::egui::{self, Event, Modifiers, OutputCommand, PointerButton};
    use rustlibrary_corpus_ui::desktop;
    let app = Inspector::default();
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let reference = format!("{}2", "a".repeat(63));
    let frame = |events| {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1260., 900.),
            )),
            events,
            ..Default::default()
        };
        let out = ctx.run(input, |ctx| {
            assert!(desktop::render(ctx, &app.view()).is_empty());
        });
        let tree = out.platform_output.accesskit_update.as_ref().unwrap();
        assert!(!format!("{tree:?}").contains("WITHHELD"));
        assert!(!format!("{:?}", out.shapes).contains("WITHHELD"));
        for cmd in &out.platform_output.commands {
            if let OutputCommand::CopyText(text) = cmd {
                assert!(!text.contains("WITHHELD"));
            }
        }
        out
    };
    frame(vec![]);
    let tree = frame(vec![]).platform_output.accesskit_update.unwrap();
    let click = |pos, button, pressed| Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let drag_copy = |value: &str| {
        let bounds = tree
            .nodes
            .iter()
            .find_map(|(_, node)| {
                (node.value() == Some(value))
                    .then(|| node.bounds())
                    .flatten()
            })
            .unwrap();
        let start = egui::pos2(bounds.x0 as f32 + 1., (bounds.y0 + bounds.y1) as f32 / 2.);
        let end = egui::pos2(bounds.x1 as f32 - 1., start.y);
        frame(vec![
            Event::PointerMoved(start),
            click(start, PointerButton::Primary, true),
        ]);
        frame(vec![Event::PointerMoved(end)]);
        frame(vec![click(end, PointerButton::Primary, false)]);
        let output = frame(vec![Event::Copy]);
        let copied = output
            .platform_output
            .commands
            .into_iter()
            .filter_map(|cmd| match cmd {
                OutputCommand::CopyText(text) => Some(text),
                _ => None,
            })
            .collect::<Vec<_>>();
        (end, copied)
    };
    let (end, copied) = drag_copy(&reference);
    assert!(copied.is_empty());
    assert!(
        !frame(vec![Event::Cut])
            .platform_output
            .commands
            .iter()
            .any(|cmd| matches!(cmd, OutputCommand::CopyText(_)))
    );
    frame(vec![
        click(end, PointerButton::Secondary, true),
        click(end, PointerButton::Secondary, false),
    ]);
    assert!(
        !frame(vec![])
            .platform_output
            .accesskit_update
            .unwrap()
            .nodes
            .iter()
            .any(|(_, n)| matches!(
                n.role(),
                egui::accesskit::Role::Menu | egui::accesskit::Role::MenuItem
            ))
    );

    // Positive control for the same gesture and platform output channel.
    let digest = format!("{}1", "a".repeat(63));
    let (_, copied) = drag_copy(&digest);
    assert_eq!(copied, [digest]);
}

#[cfg(feature = "desktop-tests")]
#[test]
fn desktop_keyboard_choices() {
    use eframe::egui;
    use egui_kittest::{Harness, kittest::Queryable};
    use rustlibrary_corpus_ui::{desktop, model::IntentBatch};
    for (w, h) in [(740., 500.), (1020., 620.), (1260., 620.)] {
        use egui::Key::*;
        let mut gui = Harness::builder().with_size(egui::vec2(w, h)).build_state(
            |ctx, state: &mut (Inspector, IntentBatch)| {
                for i in state.1.begin(desktop::frame_id(ctx)) {
                    state.0.intent(i);
                }
                for i in desktop::render(ctx, &state.0.view()) {
                    state.1.push(i);
                }
                ctx.request_repaint();
            },
            (Inspector::default(), IntentBatch::default()),
        );
        gui.run_steps(3);

        let press = |gui: &mut Harness<'_, (Inspector, IntentBatch)>, key| {
            gui.press_key(key);
            gui.run_steps(4);
        };
        press(&mut gui, End);
        assert!(gui.get_by_label("6").is_focused());
        press(&mut gui, Enter);
        assert_eq!(gui.state().0.page().local[0].selected, "6");
        press(&mut gui, ArrowUp);
        press(&mut gui, Home);
        press(&mut gui, ArrowRight);
        assert!(gui.get_by_label("Revisions").is_focused());
        press(&mut gui, Enter);
        press(&mut gui, Home);
        press(&mut gui, Enter);
        assert_eq!(gui.state().0.page().local[0].selected, "1");
        press(&mut gui, ArrowUp);
        press(&mut gui, Home);
        press(&mut gui, Enter);
        assert!(gui.get_by_label("6").is_focused());
        assert_eq!(
            gui.state().0.page().properties[0].display(),
            "Sample 6 / revision 1"
        );
        gui.set_size(egui::vec2(320., 500.));
        gui.run_steps(5);
        press(&mut gui, Enter);
        gui.run_steps(20);
        let selected = gui.get_by_label("6");
        assert!(selected.is_focused());
        let bounds = selected.raw_bounds().unwrap();
        assert!(bounds.y0 >= 0. && bounds.y1 <= 500., "{bounds:?}");
        press(&mut gui, Home);
        press(&mut gui, Escape);
        assert_eq!(gui.state().0.page().local[0].selected, "6");
        press(&mut gui, Enter);
        press(&mut gui, Home);
        press(&mut gui, ArrowDown);
        press(&mut gui, Enter);
        assert_eq!(gui.state().0.page().local[0].selected, "1");
        press(&mut gui, Enter);
        press(&mut gui, End);
        assert!(gui.get_by_label("6").is_focused());
        gui.set_size(egui::vec2(w, h));
        gui.run_steps(5);
        assert!(gui.get_by_label("1").is_focused());
        gui.set_size(egui::vec2(320., 500.));
        gui.run_steps(5);
        assert!(gui.query_by_label("6").is_none());
        assert_eq!(gui.state().0.page().local[0].selected, "1");
    }
}
