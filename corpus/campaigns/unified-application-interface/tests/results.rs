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
        Esc,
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
            gui.get_by_label("Back").click();
            gui.run_steps(4);
            assert!(gui.get_by_label("C-002").is_focused());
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
        press(&mut gui, Escape);
        assert!(gui.get_by_label("C-002").is_focused());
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

use rustlibrary_corpus_ui::{
    browser::Fixture,
    model::{DisplayValue, Property, View},
};
fn combined(f: Fixture, n: usize) -> View {
    use rustlibrary_corpus_ui::results::Row;
    let mut consumer = f.build();
    consumer
        .execute(
            "route",
            if f == Fixture::Records {
                "overview"
            } else {
                "library"
            },
        )
        .unwrap();
    let mut v = consumer.view();
    v.message.clear();
    let p = v.inspection.as_mut().unwrap();
    p.primary.options.retain(|o| o.key == p.primary.selected);
    p.local.clear();
    let t = p.results.as_mut().unwrap();
    t.columns = vec!["Key".into(), "Name".into()];
    t.sources.clear();
    t.limit = n;
    t.filters = vec!["All".into()];
    t.page.total = Some(n);
    t.page.next = None;
    t.page.rows = (0..n)
        .map(|i| {
            let key = format!("key{i:02}");
            Row {
                disabled: None,
                cells: vec![key.clone(), "data".into()],
                key,
            }
        })
        .collect();
    t.selected = Some("key00".into());
    p.properties = vec![Property {
        id: "detail",
        label: "Detail".into(),
        value: DisplayValue::Text("SENTINEL".into()),
        inspect: true,
        copy: false,
        unit: None,
        qualification: None,
    }];
    v
}

#[test]
fn disabled_results_reject_select_and_activate() {
    let mut t = combined(Fixture::Assets, 2)
        .inspection
        .unwrap()
        .results
        .unwrap();
    t.page.rows[0].disabled = Some("Permission required".into());
    let before = t.clone();
    assert!(t.openable().is_none());
    for action in [
        Action::Select("key00".into()),
        Action::Activate("key00".into()),
    ] {
        assert_eq!(
            t.apply(&mut t.request.clone(), action).unwrap_err(),
            "Permission required"
        );
        assert_eq!(t, before);
    }
}

#[cfg(feature = "terminal")]
mod visible_focus {
    use super::*;
    use crossterm::event::{
        KeyCode::{self, *},
        KeyEvent, KeyModifiers,
    };
    use rustlibrary_corpus_ui::{model::*, terminal::TerminalAdapter};

    fn draw(a: &mut TerminalAdapter, v: &View, w: u16, h: u16) -> String {
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
        term.draw(|f| a.render(f, v)).unwrap();
        term.backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect()
    }
    fn press(a: &mut TerminalAdapter, v: &View, k: KeyCode) -> Option<Intent> {
        a.key(KeyEvent::new(k, KeyModifiers::NONE), v)
    }
    #[test]
    fn terminal_rows_fit_and_keep_selection() {
        for f in [Fixture::Records, Fixture::Assets] {
            for n in [2, 12, 100] {
                let mut v = combined(f, n);
                let t = v.inspection.as_mut().unwrap().results.as_mut().unwrap();
                t.page.total = None;
                let key = format!("{}-99", "long".repeat(30));
                let last = t.page.rows.last_mut().unwrap();
                last.key = key.clone();
                last.cells = vec![key.clone(), "東京".repeat(80)];
                t.page.rows[0].disabled = Some("Offline".into());
                let mut a = TerminalAdapter::default();
                draw(&mut a, &v, 80, 24);
                press(&mut a, &v, Tab);
                assert!(draw(&mut a, &v, 80, 24).contains("[disabled] Offline"));
                assert_eq!(press(&mut a, &v, Enter), None);
                let Intent::Results(mut req, action) = press(&mut a, &v, End).unwrap() else {
                    panic!()
                };
                let t = v.inspection.as_mut().unwrap().results.as_mut().unwrap();
                t.apply(&mut req, action).unwrap();
                let before = t.clone();
                for (w, h) in [(80, 24), (32, 10), (140, 30)] {
                    let mut term =
                        ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
                    // Check the painted frame before the backend skips continuation
                    // cells of double-width glyphs during its terminal diff.
                    let frame = term.draw(|f| a.render(f, &v)).unwrap();
                    let row = frame
                        .buffer
                        .content
                        .chunks(w as usize)
                        .find(|line| line[0].symbol() == "*")
                        .unwrap();
                    let text = row.iter().map(|c| c.symbol()).collect::<String>();
                    assert!(text.contains("…") && text.contains("-99"), "{text}");
                    assert!(
                        row.iter()
                            .all(|c| c.modifier.contains(ratatui::style::Modifier::REVERSED))
                    );
                    assert_eq!(
                        press(&mut a, &v, Enter),
                        Some(before.intent(Action::Activate(key.clone())))
                    );
                }
                assert_eq!(v.inspection.unwrap().results.unwrap(), before);
            }
        }
    }

    #[test]
    fn activation_requires_the_displayed_request_and_key() {
        let mut v = combined(Fixture::Records, 12);
        let mut a = TerminalAdapter::default();
        draw(&mut a, &v, 80, 24);
        press(&mut a, &v, Tab);
        draw(&mut a, &v, 80, 24);
        let table = v.inspection.as_mut().unwrap().results.as_mut().unwrap();
        table.request.serial += 1;
        assert_eq!(press(&mut a, &v, Enter), None);
        draw(&mut a, &v, 80, 24);
        v.inspection
            .as_mut()
            .unwrap()
            .results
            .as_mut()
            .unwrap()
            .selected = Some("key11".into());
        assert_eq!(press(&mut a, &v, Enter), None);
        assert!(draw(&mut a, &v, 32, 10).contains("* key11"));
        assert!(
            matches!(press(&mut a, &v, Enter), Some(Intent::Results(_, Action::Activate(key))) if key == "key11")
        );
    }

    #[test]
    fn results_exclude_hidden_properties_and_actions() {
        for f in [Fixture::Records, Fixture::Assets] {
            for n in [2, 12] {
                for action in [false, true] {
                    let mut v = combined(f, n);
                    let p = v.inspection.as_mut().unwrap();
                    let primary = p.primary.id;
                    let table = p.results.as_ref().unwrap().id;
                    if action {
                        p.properties.clear();
                        p.action = Some(("publish", "Publish".into()));
                    }
                    let mut a = TerminalAdapter::default();
                    let screen = draw(&mut a, &v, 80, 24);
                    assert!(
                        screen.contains("* key00")
                            && !screen.contains("SENTINEL")
                            && !screen.contains("Publish")
                    );
                    for (key, expected) in [
                        (Tab, table),
                        (Tab, primary),
                        (Enter, table),
                        (BackTab, primary),
                        (BackTab, table),
                        (Up, primary),
                        (Down, table),
                    ] {
                        assert_eq!(press(&mut a, &v, key), None);
                        let screen = draw(&mut a, &v, 80, 24);
                        assert_eq!(a.focused(), Some(expected), "{f:?} {n} {key:?}");
                        assert!(screen.contains("> "));
                        assert_eq!(press(&mut a, &v, Char('c')), None);
                    }
                    assert!(
                        matches!(press(&mut a,&v,Enter),Some(Intent::Results(_,Action::Activate(k))) if k=="key00")
                    );
                    draw(&mut a, &v, 12, 5);
                    assert_eq!(press(&mut a, &v, Enter), None);
                    assert_eq!(press(&mut a, &v, Char('c')), None);
                    let results = v.inspection.as_mut().unwrap().results.take();
                    let screen = draw(&mut a, &v, 80, 24);
                    assert!(screen.contains(if action { "Publish" } else { "SENTINEL" }));
                    press(&mut a, &v, Tab);
                    draw(&mut a, &v, 80, 24);
                    assert_eq!(
                        press(&mut a, &v, Enter),
                        Some(if action {
                            Intent::Activate("publish")
                        } else {
                            Intent::Inspect("detail")
                        })
                    );
                    let page = v.inspection.as_mut().unwrap();
                    if action {
                        page.action = Some(("publish", "Replace".into()));
                    } else {
                        page.properties[0].value = DisplayValue::Text("Changed".into());
                    }
                    assert_eq!(press(&mut a, &v, Enter), None);
                    assert_eq!(press(&mut a, &v, Char('c')), None);
                    v.inspection.as_mut().unwrap().results = results;
                    assert_eq!(press(&mut a, &v, Enter), None);
                    draw(&mut a, &v, 32, 10);
                    assert_eq!(a.focused(), Some(table));
                    assert_eq!(press(&mut a, &v, Char('c')), None);
                }
            }
        }
    }
}

#[cfg(feature = "desktop-tests")]
#[test]
fn pointer_activation_is_bound_to_one_enabled_row_and_request() {
    use eframe::egui::{self, Event, Modifiers, PointerButton};
    use egui_kittest::{Harness, kittest::Queryable};
    use rustlibrary_corpus_ui::{
        browser::Fixture,
        desktop,
        model::{Intent, IntentBatch, View},
    };
    #[derive(Debug, Clone, Copy)]
    enum Case {
        Same,
        Different,
        Changed,
        Disabled,
        Reordered,
    }
    for (fixture, route) in [(Fixture::Records, "overview"), (Fixture::Assets, "library")] {
        for case in [
            Case::Same,
            Case::Different,
            Case::Changed,
            Case::Disabled,
            Case::Reordered,
        ] {
            let mut app = fixture.build();
            app.execute("route", route).unwrap();
            if fixture == Fixture::Records {
                app.execute("source", "Catalog").unwrap();
            }
            let mut view = app.view();
            let t = view.inspection.as_mut().unwrap().results.as_mut().unwrap();
            let first = t.page.rows[0].key.clone();
            let second = t.page.rows[1].key.clone();
            assert_eq!(t.page.rows[0].cells[1..], t.page.rows[1].cells[1..]);
            if matches!(case, Case::Disabled) {
                t.page.rows[0].disabled = Some("Offline".into());
                t.selected = Some(first.clone());
            }
            let mut gui = Harness::builder()
                .with_step_dt(1. / 60.)
                .with_size(egui::vec2(1000., 660.))
                .build_state(
                    |ctx, s: &mut (View, IntentBatch, Vec<Action>)| {
                        for intent in s.1.begin(desktop::frame_id(ctx)) {
                            if let Intent::Results(mut req, action) = intent {
                                let t = s.0.inspection.as_mut().unwrap().results.as_mut().unwrap();
                                t.apply(&mut req, action.clone()).unwrap();
                                s.2.push(action);
                            }
                        }
                        for intent in desktop::render(ctx, &s.0) {
                            s.1.push(intent);
                        }
                        if ctx.output(|o| o.num_completed_passes) == 0 {
                            ctx.request_discard("repeat row pass");
                        }
                        ctx.request_repaint();
                    },
                    (view, IntentBatch::default(), vec![]),
                );
            gui.run_steps(4);
            for click in 0..2 {
                let label = if click == 1 && matches!(case, Case::Different | Case::Reordered) {
                    &second
                } else {
                    &first
                };
                let rect = gui.get_by_label(label).raw_bounds().unwrap();
                assert!(rect.x1 - rect.x0 > 850.);
                let pos = egui::pos2(rect.x1 as f32 - 30., (rect.y0 + rect.y1) as f32 * 0.5);
                for pressed in [true, false] {
                    gui.input_mut().events.extend([
                        Event::PointerMoved(pos),
                        Event::PointerButton {
                            pos,
                            button: PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ]);
                    gui.step();
                }
                gui.run_steps(2);
                if click == 0 {
                    if !matches!(case, Case::Disabled) {
                        assert_eq!(gui.state().2, [Action::Select(first.clone())], "{case:?}");
                    }
                    let t = gui
                        .state_mut()
                        .0
                        .inspection
                        .as_mut()
                        .unwrap()
                        .results
                        .as_mut()
                        .unwrap();
                    match case {
                        Case::Changed => t.request.serial += 1,
                        Case::Reordered => {
                            t.page.rows.swap(0, 1);
                            t.request.serial += 1;
                            t.request.descending = true;
                        }
                        _ => {}
                    }
                    gui.run_steps(2);
                }
            }
            let expected = match case {
                Case::Same => vec![Action::Select(first.clone()), Action::Activate(first)],
                Case::Different | Case::Reordered => {
                    vec![Action::Select(first), Action::Select(second)]
                }
                Case::Changed => vec![Action::Select(first.clone()), Action::Select(first)],
                Case::Disabled => {
                    assert!(gui.get_by_label("Open").is_disabled());
                    vec![]
                }
            };
            assert_eq!(gui.state().2, expected, "{case:?}");
        }
    }
}

#[cfg(feature = "desktop-tests")]
#[test]
fn desktop_capacity_is_local_to_the_pane() {
    use eframe::egui;
    use egui_kittest::{Harness, kittest::Queryable};
    use rustlibrary_corpus_ui::desktop;
    for f in [Fixture::Records, Fixture::Assets] {
        for n in [2, 12, 100] {
            let mut v = combined(f, n);
            let page = v.inspection.as_mut().unwrap();
            page.properties.clear();
            let t = page.results.as_mut().unwrap();
            let last = format!("key{:02}", n - 1);
            let key = format!("{}-00", "long".repeat(20));
            t.page.rows[0].key = key.clone();
            t.page.rows[0].cells = vec![key.clone(), "wrapped value ".repeat(7)];
            t.page.total = None;
            t.selected = Some(key.clone());
            let expected = t.page.clone();
            let mut gui = Harness::builder()
                .with_size(egui::vec2(1000., 660.))
                .build_state(
                    |ctx, v: &mut View| {
                        assert!(
                            desktop::render(ctx, v).is_empty(),
                            "resize or focus emitted an intent"
                        );
                        ctx.request_repaint();
                    },
                    v,
                );
            gui.run_steps(4);
            let t = gui
                .state_mut()
                .inspection
                .as_mut()
                .unwrap()
                .results
                .as_mut()
                .unwrap();
            let a1 = t.begin(t.request.clone());
            let mut other = a1.clone();
            other.context = "Other".into();
            t.begin(other);
            let a2 = t.begin(a1.clone());
            for w in [390., 1200., 1000.] {
                gui.set_size(egui::vec2(w, 660.));
                gui.run_steps(4);
                assert!(gui.get_by_label("Open").is_disabled());
            }
            let t = gui
                .state_mut()
                .inspection
                .as_mut()
                .unwrap()
                .results
                .as_mut()
                .unwrap();
            assert!(t.busy);
            assert!(!t.deliver(&a1, Err("stale".into())));
            assert!(t.deliver(&a2, Ok(expected.clone())));
            t.selected = Some(key.clone());
            assert!(!t.deliver(&a1, Ok(expected)));
            let before = t.clone();
            for (w, h) in [(1000., 660.), (1200., 1050.), (390., 600.)] {
                gui.set_size(egui::vec2(w, h));
                gui.run_steps(5);
                let first = gui.get_by_label(&key).raw_bounds().unwrap();
                assert!(
                    first.x0 >= 0.
                        && first.x1 <= f64::from(w)
                        && first.x1 - first.x0 > f64::from(w) - 100.
                );
                assert!(
                    gui.output()
                        .shapes
                        .iter()
                        .any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()=="✓"))
                );
                gui.get_by_label(&key).focus();
                gui.run_steps(5);
                gui.press_key(egui::Key::End);
                gui.run_steps(15);
                let row = gui.get_by_label(&last);
                assert!(row.is_focused());
                let rect = row.raw_bounds().unwrap();
                assert!(
                    rect.y0 > 0. && rect.y1 <= f64::from(h),
                    "{n} @ {w}: {rect:?}"
                );
                gui.press_key(egui::Key::Home);
                gui.run_steps(15);
                assert!(gui.get_by_label(&key).is_focused());
                assert_eq!(
                    gui.state().inspection.as_ref().unwrap().results.as_ref(),
                    Some(&before)
                );
            }
        }
    }
}
