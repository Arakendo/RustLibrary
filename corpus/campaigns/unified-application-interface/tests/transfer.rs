//! The scenario varies only fixture data and input sequences. No renderer hooks.
use std::process::Command;
struct Case {
    flag: &'static str,
    exact: &'static str,
    denied: &'static str,
    value: String,
    route: &'static str,
    key: &'static str,
    detail: &'static str,
    action_route: &'static str,
    alias: &'static str,
    effect: &'static str,
}
fn cases() -> [Case; 2] {
    [
        Case {
            flag: "--inspector",
            exact: "digest",
            denied: "reference",
            value: format!("{}1", "a".repeat(63)),
            route: "overview",
            key: "T-002",
            detail: "T-002 / Transaction 2 / Block 1",
            action_route: "actions",
            alias: "publication",
            effect: "Mock publication recorded · 1 total",
        },
        Case {
            flag: "--assets",
            exact: "signature",
            denied: "owner",
            value: format!("A-001-original-{}", "b".repeat(40)),
            route: "library",
            key: "A-002",
            detail: "A-002 / Tile 1 / PNG",
            action_route: "shelf",
            alias: "pin",
            effect: "Pinned A-002 · 1 total",
        },
    ]
}
#[test]
fn same_automation_binary_swaps_consumers() {
    for c in cases() {
        let run = |args: &[&str]| {
            let result = Command::new(env!("CARGO_BIN_EXE_ui-automation"))
                .arg(c.flag)
                .args(args)
                .output()
                .unwrap();
            if result.status.success() {
                Ok(String::from_utf8(result.stdout).unwrap().trim().to_owned())
            } else {
                assert!(result.stdout.is_empty());
                Err(String::from_utf8(result.stderr).unwrap().trim().to_owned())
            }
        };
        assert_eq!(run(&["inspect", c.exact]).unwrap(), c.value);
        assert_eq!(run(&["copy", c.denied]).unwrap_err(), "Copy disabled");
        assert_eq!(
            run(&["inspect", c.denied]).unwrap_err(),
            "Exact value unavailable"
        );
        let mut args = vec!["route", c.route, "row", c.key, "open", c.key];
        assert_eq!(run(&args).unwrap(), c.detail);
        args.extend(["route", c.action_route, "preview", c.alias, "accept", "1"]);
        assert_eq!(run(&args).unwrap(), c.effect);
        args.extend(["accept", "1"]);
        assert_eq!(run(&args).unwrap_err(), "Expired preview");
    }
}
#[cfg(all(feature = "desktop-tests", feature = "terminal"))]
#[test]
fn same_renderers_swap_consumers() {
    use crossterm::event::{KeyCode::*, KeyEvent, KeyModifiers};
    use eframe::egui;
    use egui_kittest::{Harness, kittest::Queryable};
    use rustlibrary_corpus_ui::{
        application::Application,
        browser::Fixture,
        desktop,
        model::{Intent, IntentBatch},
        terminal::TerminalAdapter,
    };
    for c in cases() {
        let fixture = Fixture::flag(c.flag).unwrap();
        let build = || Application::interactive(false, false, Some(fixture));
        let mut tui = build();
        let mut adapter = TerminalAdapter::default();
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        let mut decisions = 0;
        let mut drive = |app: &mut Application, keys: &[crossterm::event::KeyCode]| {
            for &k in keys {
                if let Some(i) = adapter.key(KeyEvent::new(k, KeyModifiers::NONE), &app.view()) {
                    if matches!(i, Intent::Decide(_, true)) {
                        decisions += 1;
                    }
                    app.intent(i);
                }
                term.draw(|f| adapter.render(f, &app.view())).unwrap();
            }
            term.backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>()
        };
        let mut gui = Harness::builder()
            .with_size(egui::vec2(1020., 900.))
            .build_state(
                |ctx, s: &mut (Application, IntentBatch, usize)| {
                    for i in s.1.begin(desktop::frame_id(ctx)) {
                        if matches!(i, Intent::Decide(_, true)) {
                            s.2 += 1;
                        }
                        s.0.intent(i);
                    }
                    for i in desktop::render(ctx, &s.0.view()) {
                        s.1.push(i);
                    }
                    ctx.request_repaint();
                },
                (build(), IntentBatch::default(), 0),
            );
        gui.run_steps(4);
        let page = tui.view().inspection.unwrap();
        let route = |key: &str| {
            page.primary
                .options
                .iter()
                .position(|o| o.key == key)
                .unwrap()
        };
        let index = route(c.route);
        let action = route(c.action_route);
        let field = page
            .properties
            .iter()
            .position(|p| p.id == c.exact)
            .unwrap();
        let mut keys = vec![Down; page.local.len() + field + 1];
        keys.push(Enter);
        assert!(drive(&mut tui, &keys).contains(&c.value));
        gui.get_by_label("Inspect exact").click();
        gui.run_steps(4);
        assert_eq!(gui.state().0.view().message, c.value);
        assert_eq!(tui.view().message, c.value);
        assert!(drive(&mut tui, &[Down, Char('c')]).contains("Copy disabled"));
        assert_eq!(tui.view().message, "Copy disabled");
        // Disabled properties have no desktop button. Exercise the host refusal directly.
        assert!(gui.state_mut().0.copy_value(c.denied).is_none());
        assert_eq!(gui.state().0.view().message, "Copy disabled");
        let mut keys = vec![Up; page.local.len() + field + 2];
        keys.extend(vec![Right; index]);
        keys.extend([Down, Down, Down, Enter]);
        assert!(drive(&mut tui, &keys).contains(c.detail));
        for label in [
            &page.primary.options[index].label,
            c.key,
            &format!("Open {}", c.key),
        ] {
            gui.get_by_label(label).click();
            gui.run_steps(4);
        }
        for app in [&tui, &gui.state().0] {
            assert_eq!(app.view().message, c.detail);
            assert_eq!(
                app.view()
                    .inspection
                    .unwrap()
                    .results
                    .unwrap()
                    .selected
                    .as_deref(),
                Some(c.key)
            );
        }
        let mut keys = vec![Esc, Tab];
        keys.extend(vec![Right; action - index]);
        keys.extend([BackTab, Enter]);
        drive(&mut tui, &keys);
        gui.get_by_label(&page.primary.options[action].label)
            .click();
        gui.run_steps(4);
        let button = gui.state().0.view().inspection.unwrap().action.unwrap().1;
        gui.get_by_label(&button).click();
        gui.run_steps(4);
        let preview = tui.view().inspection.unwrap().preview.unwrap();
        assert_eq!(
            preview.key,
            gui.state()
                .0
                .view()
                .inspection
                .unwrap()
                .preview
                .unwrap()
                .key
        );
        gui.get_by_label(&preview.accept).click();
        gui.run_steps(4);
        drive(&mut tui, &[End, Enter]);
        assert_eq!(gui.state().0.view().message, c.effect);
        assert_eq!(tui.view().message, c.effect);
        assert_eq!((gui.state().2, decisions), (1, 1));
    }
}
