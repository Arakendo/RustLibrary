use rustlibrary_corpus_ui::{
    inspector::Inspector,
    results::{Action, Table},
};
fn table(app: &Inspector) -> Table {
    app.page().results.unwrap()
}

#[test]
fn bounded_pages_and_duplicate_keys_survive_changes() {
    let mut app = Inspector::default();
    app.execute("route", "overview").unwrap();
    let mut keys = std::collections::HashSet::new();
    loop {
        let t = table(&app);
        assert_eq!(t.page.total, Some(454));
        assert!(t.page.rows.len() <= 8);
        for row in t.page.rows {
            assert!(keys.insert(row.key));
        }
        if t.page.next.is_none() {
            break;
        }
        app.execute("page", "next").unwrap();
    }
    assert_eq!(keys.len(), 454);
    assert!(app.execute("page", "next").is_err());
    app.execute("source", "Catalog").unwrap();
    let t = table(&app);
    assert_eq!(t.page.rows[0].cells[1..], t.page.rows[1].cells[1..]);
    app.execute("row", "C-002").unwrap();
    assert!(app.execute("open", "C-001").is_err());
    assert_eq!(
        app.execute("open", "C-002").unwrap(),
        "C-002 / Asset 1 / Block 1"
    );
    app.execute("sort", "reverse").unwrap();
    assert!(
        app.command(t.intent(Action::Select("C-001".into())))
            .is_err()
    );
    assert_eq!(table(&app).selected_index(), None);
    for _ in 0..4 {
        app.execute("page", "next").unwrap();
    }
    assert_eq!(table(&app).selected_index(), Some(3));
    app.execute("filter", "Odd").unwrap();
    assert_eq!(table(&app).selected.as_deref(), Some("C-002"));
    assert_eq!(table(&app).selected_index(), None);
    assert!(app.execute("open", "C-002").is_err());
    assert!(app.execute("open", "C-037").is_err());
    app.execute("source", "Transactions").unwrap();
    assert_eq!(table(&app).selected, None);
}

#[test]
fn return_to_identical_context_rejects_late_success_error_and_old_revision() {
    let mut app = Inspector::default();
    app.execute("route", "overview").unwrap();
    let mut t = table(&app);
    let mut old = t.page.clone();
    let current = old.clone();
    old.rows[0].key = "obsolete".into();
    old.total = Some(999);
    old.next = None;
    let a1 = t.begin(t.request.clone());
    let mut b = a1.clone();
    b.context = "Catalog".into();
    t.begin(b);
    let a2 = t.begin(a1.clone());
    assert_ne!(a1.serial, a2.serial);
    let mut wrong = a2.clone();
    wrong.revision -= 1;
    for pending in [true, false] {
        if !pending {
            assert!(t.deliver(&a2, Ok(current.clone())));
            t.selected = Some("T-002".into());
        }
        let before = t.clone();
        for stale in [&a1, &wrong] {
            assert!(!t.deliver(stale, Ok(old.clone())));
            assert!(!t.deliver(stale, Err("late error".into())));
            assert_eq!(t, before);
        }
    }
    assert!(!t.deliver(&a2, Err("duplicate".into())));
}

#[test]
fn headless_table_commands_use_the_same_identity() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_ui-automation"))
        .args([
            "--inspector",
            "route",
            "overview",
            "source",
            "Catalog",
            "row",
            "C-002",
            "open",
            "C-002",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        "C-002 / Asset 1 / Block 1"
    );
}

#[cfg(feature = "terminal")]
#[test]
fn terminal_keys_select_duplicate_page_and_refuse_retargeting() {
    use crossterm::event::{KeyCode::*, KeyEvent, KeyModifiers};
    use rustlibrary_corpus_ui::terminal::TerminalAdapter;
    let mut app = Inspector::default();
    let mut a = TerminalAdapter::default();
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    for key in [
        Right,
        Right,
        Down,
        Right,
        Down,
        Down,
        Enter,
        PageDown,
        Char('s'),
        Char('f'),
        Enter,
    ] {
        if let Some(i) = a.key(KeyEvent::new(key, KeyModifiers::NONE), &app.view()) {
            app.intent(i);
        }
        term.draw(|f| a.render(f, &app.view())).unwrap();
        let screen: String = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        if key == Enter && !table(&app).request.descending {
            assert!(screen.contains("C-002 / Asset 1 / Block 1"));
        }
        if key == PageDown {
            assert!(screen.contains("C-009"));
        }
    }
    assert_eq!(a.focused(), Some("results"));
    assert_eq!(table(&app).selected_index(), None);
    assert!(table(&app).summary().contains("selection off page"));
    assert!(app.view().message.is_empty());
}
#[cfg(feature = "desktop-tests")]
#[test]
fn desktop_selects_and_opens_by_key() {
    use eframe::egui;
    use egui_kittest::{Harness, kittest::Queryable};
    use rustlibrary_corpus_ui::{desktop, model::IntentBatch};
    let mut gui = Harness::builder()
        .with_size(egui::vec2(1020., 900.))
        .build_state(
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
    gui.run_steps(4);
    gui.set_size(egui::vec2(920., 680.));
    gui.run_steps(4);
    for label in ["Overview", "Next"] {
        gui.get_by_label(label).click();
        gui.run_steps(5);
    }
    let row = gui.get_by_label("T-009").raw_bounds().unwrap();
    let open = gui.get_by_label("Open").raw_bounds().unwrap();
    assert!(open.y0 > row.y1 && open.y1 <= 680.0, "{open:?}");
    gui.get_by_label("Open").click();
    gui.run_steps(4);
    assert!(gui.state().0.view().message.is_empty());
    for key in ["T-009", "T-010"] {
        gui.get_by_label(key).click();
        gui.run_steps(5);
        assert_eq!(gui.get_by_label("T-009").raw_bounds().unwrap(), row);
        let button = gui
            .get_by_label(&format!("Open {key}"))
            .raw_bounds()
            .unwrap();
        assert_eq!(open, button);
    }
    gui.get_by_label("Next").click();
    gui.run_steps(5);
    assert_eq!(gui.get_by_label("Open").raw_bounds().unwrap(), open);
    for label in [
        "Catalog",
        "C-002",
        "Open C-002",
        "Next",
        "Key ascending",
        "Odd",
    ] {
        gui.get_by_label(label).click();
        gui.run_steps(5);
        if label == "Open C-002" {
            assert_eq!(gui.state().0.view().message, "C-002 / Asset 1 / Block 1");
        }
        if label == "Next" {
            assert_eq!(table(&gui.state().0).request.cursor, 8);
        }
    }
    assert_eq!(table(&gui.state().0).selected.as_deref(), Some("C-002"));
    assert!(table(&gui.state().0).request.descending);
    assert_eq!(table(&gui.state().0).selected_index(), None);
}

#[cfg(feature = "desktop-tests")]
#[test]
fn desktop_keyboard_pages_do_not_retarget_selection() {
    use eframe::egui;
    use egui_kittest::{Harness, kittest::Queryable};
    use rustlibrary_corpus_ui::{desktop, model::IntentBatch};
    let mut gui = Harness::builder()
        .with_size(egui::vec2(1020., 900.))
        .build_state(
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
    gui.run_steps(4);

    use egui::Key::*;
    let press = |gui: &mut Harness<'_, (Inspector, IntentBatch)>, key| {
        gui.press_key(key);
        gui.run_steps(20);
    };
    for label in ["Overview", "Catalog", "C-002"] {
        gui.get_by_label(label).click();
        gui.run_steps(5);
    }
    for width in [740., 390.] {
        gui.set_size(egui::vec2(width, 540.));
        gui.run_steps(5);
        assert!(gui.get_by_label("C-002").is_focused());
        press(&mut gui, End);
        let last = gui.get_by_label("C-008");
        assert!(last.is_focused());
        let bounds = last.raw_bounds().unwrap();
        let open = gui.get_by_label("Open C-002").raw_bounds().unwrap();
        assert!(
            bounds.y1 < open.y0 && open.y1 <= 540.,
            "{width}: {bounds:?} {open:?}"
        );
        press(&mut gui, PageDown);
        assert!(gui.get_by_label("C-009").is_focused());
        assert_eq!(table(&gui.state().0).selected_index(), None);
        assert_eq!(table(&gui.state().0).selected.as_deref(), Some("C-002"));
        assert!(gui.get_by_label("Open").is_disabled());
        press(&mut gui, PageUp);
        assert!(gui.get_by_label("C-001").is_focused());
        press(&mut gui, ArrowDown);
        assert!(gui.get_by_label("C-002").is_focused());
        press(&mut gui, Enter);
        assert_eq!(gui.state().0.view().message, "C-002 / Asset 1 / Block 1");
        press(&mut gui, Home);
        press(&mut gui, Enter);
        assert_eq!(gui.state().0.view().message, "Selected C-001");
        press(&mut gui, ArrowDown);
        press(&mut gui, Enter);
        assert_eq!(gui.state().0.view().message, "Selected C-002");
    }

    gui.get_by_label("Key ascending").focus();
    gui.run_steps(4);
    press(&mut gui, Enter);
    assert!(table(&gui.state().0).request.descending);
    gui.get_by_label("Odd").focus();
    gui.run_steps(4);
    press(&mut gui, Enter);
    let filtered = table(&gui.state().0);
    assert_eq!(filtered.request.query, "Odd");
    assert_eq!(filtered.selected.as_deref(), Some("C-002"));
    assert_eq!(filtered.selected_index(), None);
    assert!(gui.get_by_label("Open").is_disabled());
}

#[cfg(all(feature = "desktop-tests", feature = "terminal"))]
#[test]
fn stale_delivery_preserves_focus_while_pending_and_after_selection() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use egui_kittest::{Harness, kittest::Queryable};
    use rustlibrary_corpus_ui::{desktop, model::View, terminal::TerminalAdapter};
    let mut app = Inspector::default();
    app.execute("route", "overview").unwrap();
    let mut t = table(&app);
    let current = t.page.clone();
    let mut late = current.clone();
    late.rows[0].key = "obsolete".into();
    late.total = Some(999);
    late.next = None;
    let a1 = t.begin(t.request.clone());
    let mut b = a1.clone();
    b.context = "Catalog".into();
    t.begin(b);
    let a2 = t.begin(a1.clone());
    let mut wrong = a2.clone();
    wrong.revision -= 1;
    let snapshot = |t: &Table| {
        let mut v = app.view();
        v.inspection.as_mut().unwrap().results = Some(t.clone());
        v
    };
    let mut gui = Harness::builder()
        .with_size(eframe::egui::vec2(1020., 900.))
        .build_state(
            |ctx, v: &mut View| {
                assert!(desktop::render(ctx, v).is_empty());
                ctx.request_repaint();
            },
            snapshot(&t),
        );
    let mut adapter = TerminalAdapter::default();
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    adapter.key(
        KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
        &snapshot(&t),
    );
    for label in ["Transactions", "T-002"] {
        if label == "T-002" {
            assert!(t.deliver(&a2, Ok(current.clone())));
            t.apply(&mut a2.clone(), Action::Select(label.into()))
                .unwrap();
        }
        *gui.state_mut() = snapshot(&t);
        gui.run_steps(4);
        gui.get_by_label(label).focus();
        gui.run_steps(3);
        assert!(gui.get_by_label(label).is_focused());
        term.draw(|f| adapter.render(f, &snapshot(&t))).unwrap();
        let screen = term.backend().buffer().clone();
        let before = t.clone();
        for stale in [&a1, &wrong] {
            for result in [Ok(late.clone()), Err("late error".into())] {
                assert!(!t.deliver(stale, result));
                assert_eq!(t, before);
                *gui.state_mut() = snapshot(&t);
                gui.run_steps(3);
                assert!(gui.get_by_label(label).is_focused());
                term.draw(|f| adapter.render(f, &snapshot(&t))).unwrap();
                assert_eq!(adapter.focused(), Some("results"));
                assert_eq!(term.backend().buffer(), &screen);
            }
        }
    }
}
