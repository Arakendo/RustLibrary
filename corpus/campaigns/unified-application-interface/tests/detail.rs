use rustlibrary_corpus_ui::{
    browser::{Browser, Fixture},
    results::{Action, Table},
};

fn cases() -> [(Fixture, &'static str, &'static str, &'static str); 2] {
    [
        (Fixture::Records, "overview", "C-002", "C-001"),
        (Fixture::Assets, "library", "A-002", "A-001"),
    ]
}
fn list(f: Fixture, route: &str) -> Box<dyn Browser> {
    let mut app = f.build();
    app.execute("route", route).unwrap();
    if f == Fixture::Records {
        app.execute("source", "Catalog").unwrap();
    }
    app
}
fn table(app: &dyn Browser) -> Table {
    app.view().inspection.unwrap().results.unwrap()
}

#[test]
fn back_preserves_query_order_page_and_selection() {
    for (f, route, _, _) in cases() {
        let mut app = list(f, route);
        app.execute("filter", if f == Fixture::Records { "Odd" } else { "PNG" })
            .unwrap();
        app.execute("sort", "reverse").unwrap();
        app.execute("page", "next").unwrap();
        let key = table(&*app).page.rows[1].key.clone();
        app.execute("row", &key).unwrap();
        let before = table(&*app);
        app.execute("open", &key).unwrap();
        app.execute("back", &key).unwrap();
        assert_eq!(table(&*app), before);
    }
}

#[test]
fn comparisons_and_links_are_keyed_and_bound_to_the_request() {
    for (f, route, key, other) in cases() {
        let mut app = list(f, route);
        app.execute("row", key).unwrap();
        app.execute("open", key).unwrap();
        let mut t = table(&*app);
        let pair = &t.current_detail().unwrap().comparisons[0];
        assert_eq!(pair.left.1, pair.right.1);
        assert!(pair.left.0.contains(key) && pair.right.0.contains(other));
        assert_eq!(pair.assessment, "Changed");
        let follow = Action::Follow {
            from: key.into(),
            to: other.into(),
        };
        let stale = t.intent(follow.clone());
        let mut request = t.request.clone();
        t.page.rows[0].disabled = Some("Offline".into());
        assert_eq!(
            t.apply(&mut request, follow.clone()).unwrap_err(),
            "Offline"
        );
        t.page.rows.remove(0);
        assert!(t.apply(&mut request, follow).is_err());
        t.page.rows.remove(0);
        assert!(t.current_detail().is_none());
        assert!(t.detail_lines().is_empty());
        assert!(app.execute("follow", "unknown").is_err());
        app.execute("follow", other).unwrap();
        assert_eq!(table(&*app).selected.as_deref(), Some(other));
        assert!(app.command(stale.clone()).is_err());
        app.execute("page", "next").unwrap();
        let before = table(&*app);
        assert!(before.detail.is_none());
        assert!(app.command(stale).is_err());
        assert_eq!(table(&*app), before);
    }
}

#[test]
fn automation_reports_each_status_and_value_state() {
    for (f, route, key, other) in cases() {
        let mut args = vec![
            if f == Fixture::Records {
                "--inspector"
            } else {
                "--assets"
            },
            "route",
            route,
        ];
        if f == Fixture::Records {
            args.extend(["source", "Catalog"]);
        }
        args.extend(["row", key, "open", key, "show", "detail"]);
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_ui-automation"))
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).unwrap();
        for needle in [
            "Generated data",
            "Session only",
            "Identity · Changed",
            "Value · Unchanged",
            "Note · Unknown",
            "[empty]",
            "[unavailable]",
            "[omitted]",
            other,
        ] {
            assert!(text.contains(needle), "{text}");
        }
        assert_eq!(text.matches("Revision ").count(), 2);
    }
}

#[cfg(feature = "terminal")]
#[test]
fn terminal_detail_link_resize_and_return() {
    use crossterm::event::{KeyCode::*, KeyEvent, KeyModifiers};
    use rustlibrary_corpus_ui::terminal::TerminalAdapter;
    for (f, route, key, other) in cases() {
        let mut app = list(f, route);
        app.execute("row", key).unwrap();
        app.execute("open", key).unwrap();
        let mut a = TerminalAdapter::default();
        let draw = |a: &mut TerminalAdapter, app: &dyn Browser, w, h| {
            let mut term =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
            term.draw(|f| a.render(f, &app.view())).unwrap();
            term.backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>()
        };
        let wide = draw(&mut a, &*app, 80, 24);
        assert!(wide.contains("Identity · Changed") && wide.contains("Session only"));
        let press = |a: &mut TerminalAdapter, app: &mut dyn Browser, k| {
            if let Some(intent) = a.key(KeyEvent::new(k, KeyModifiers::NONE), &app.view()) {
                app.intent(intent);
            }
        };
        draw(&mut a, &*app, 32, 10);
        press(&mut a, &mut *app, End);
        assert!(draw(&mut a, &*app, 32, 10).contains("[omitted]"));
        press(&mut a, &mut *app, Right);
        assert!(draw(&mut a, &*app, 32, 10).contains(other));
        let mut replaced = app.view();
        replaced
            .inspection
            .as_mut()
            .unwrap()
            .results
            .as_mut()
            .unwrap()
            .detail
            .as_mut()
            .unwrap()
            .related
            .swap(0, 1);
        assert!(
            a.key(KeyEvent::new(Enter, KeyModifiers::NONE), &replaced)
                .is_none()
        );
        press(&mut a, &mut *app, Enter);
        assert_eq!(table(&*app).selected.as_deref(), Some(other));
        draw(&mut a, &*app, 80, 24);
        press(&mut a, &mut *app, Esc);
        assert!(draw(&mut a, &*app, 80, 24).contains(&format!("* {other}")));
        assert_eq!(a.focused(), Some(table(&*app).id));
    }
}

#[cfg(feature = "desktop-tests")]
#[test]
fn desktop_detail_collapses_and_restores_focus() {
    use eframe::egui;
    use egui_kittest::{Harness, kittest::Queryable};
    use rustlibrary_corpus_ui::{desktop, model::IntentBatch};
    for (f, route, key, other) in cases() {
        let mut app = list(f, route);
        app.execute("row", key).unwrap();
        let before = table(&*app);
        let mut gui = Harness::builder()
            .with_size(egui::vec2(1260., 900.))
            .build_state(
                |ctx, s: &mut (Box<dyn Browser>, IntentBatch)| {
                    for i in s.1.begin(desktop::frame_id(ctx)) {
                        s.0.intent(i);
                    }
                    for i in desktop::render(ctx, &s.0.view()) {
                        s.1.push(i);
                    }
                    ctx.request_repaint();
                },
                (app, IntentBatch::default()),
            );
        gui.run_steps(4);
        gui.get_by_label(&format!("Open {key}")).click();
        gui.run_steps(5);
        let bounds = gui.get_by_label(other).raw_bounds().unwrap();
        assert!(bounds.x1 < gui.get_by_label("Back").raw_bounds().unwrap().x0);
        gui.get_by_label("Identity · Changed");
        let pair = &table(&*gui.state().0).detail.unwrap().comparisons[0];
        for (w, h) in [(1260., 900.), (390., 600.)] {
            gui.set_size(egui::vec2(w, h));
            gui.run_steps(4);
            let left = gui
                .get_all_by_label(&pair.left.0)
                .next()
                .unwrap()
                .raw_bounds()
                .unwrap();
            let right = gui
                .get_all_by_label(&pair.right.0)
                .next()
                .unwrap()
                .raw_bounds()
                .unwrap();
            if w < 500. {
                assert!(left.y1 < right.y0);
                assert!(gui.query_by_label(other).is_none());
            } else {
                assert!(left.x1 < right.x0);
            }
        }
        gui.press_key(egui::Key::Escape);
        gui.run_steps(5);
        assert_eq!(table(&*gui.state().0), before);
        assert!(gui.get_by_label(key).is_focused());
    }
}

#[cfg(feature = "desktop-tests")]
#[test]
fn rapid_section_click_then_row_double_click_opens_only_on_second_row_click() {
    use eframe::egui;
    use egui_kittest::{Harness, kittest::Queryable};
    use rustlibrary_corpus_ui::{desktop, model::IntentBatch};
    for (fixture, section, key) in [
        (Fixture::Records, "Overview", "T-002"),
        (Fixture::Assets, "Library", "A-002"),
    ] {
        let mut gui = Harness::builder()
            .with_step_dt(1. / 60.)
            .with_size(egui::vec2(1000., 660.))
            .build_state(
                |ctx, s: &mut (Box<dyn Browser>, IntentBatch)| {
                    for i in s.1.begin(desktop::frame_id(ctx)) {
                        s.0.intent(i);
                    }
                    for i in desktop::render(ctx, &s.0.view()) {
                        s.1.push(i);
                    }
                    ctx.request_repaint();
                },
                (fixture.build(), IntentBatch::default()),
            );
        gui.run_steps(4);
        for (index, label) in [section, key, key].into_iter().enumerate() {
            let rect = gui.get_by_label(label).raw_bounds().unwrap();
            let pos = egui::pos2(
                (rect.x0 + rect.x1) as f32 * 0.5,
                (rect.y0 + rect.y1) as f32 * 0.5,
            );
            for pressed in [true, false] {
                gui.input_mut().events.extend([
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ]);
                gui.step();
            }
            gui.run_steps(2);
            if index == 0 {
                continue;
            }
            let opened = index == 2;
            let t = table(&*gui.state().0);
            assert_eq!(t.selected.as_deref(), Some(key));
            assert_eq!(t.current_detail().is_some(), opened, "{fixture:?}");
        }
    }
}

#[cfg(feature = "desktop-tests")]
#[test]
fn desktop_pane_keeps_glyphs_and_footer_in_bounds() {
    use eframe::egui::{self, Key, Shape};
    use egui_kittest::{Harness, kittest::Queryable};
    use rustlibrary_corpus_ui::{
        desktop,
        model::{DisplayValue, IntentBatch},
        results::Status,
    };

    let digest = "0123456789abcdef".repeat(4);
    let left = "ab".repeat(32);
    let right = "cd".repeat(32);
    for (fixture, route, key, other) in cases() {
        let mut app = list(fixture, route);
        app.execute("row", key).unwrap();
        let before = table(&*app);
        let mut gui = Harness::builder()
            .with_size(egui::vec2(1180., 760.))
            .build_state(
                |ctx, s: &mut (Box<dyn Browser>, IntentBatch, bool, Vec<Action>)| {
                    for intent in s.1.begin(desktop::frame_id(ctx)) {
                        if let rustlibrary_corpus_ui::model::Intent::Results(_, action) = &intent {
                            s.3.push(action.clone());
                        }
                        s.0.intent(intent);
                    }
                    let mut view = s.0.view();
                    if let Some(d) = view
                        .inspection
                        .as_mut()
                        .unwrap()
                        .results
                        .as_mut()
                        .unwrap()
                        .detail
                        .as_mut()
                    {
                        d.statuses = vec![Status {
                            scope: "Record identifier".into(),
                            revision: "r7".into(),
                            text: digest.clone(),
                            emphasis: false,
                        }];
                        d.comparisons.truncate(1);
                        d.comparisons[0].left.1 = DisplayValue::Text(left.clone());
                        d.comparisons[0].right.1 = DisplayValue::Text(right.clone());
                        if s.2 {
                            d.statuses.resize(12, d.statuses[0].clone());
                        }
                    }
                    for i in desktop::render(ctx, &view) {
                        s.1.push(i);
                    }
                    ctx.request_repaint();
                },
                (app, IntentBatch::default(), false, vec![]),
            );
        gui.run_steps(4);
        gui.get_by_label(&format!("Open {key}")).click();
        gui.run_steps(6);
        for (w, h) in [(1180., 760.), (520., 420.), (1180., 760.)] {
            gui.set_size(egui::vec2(w, h));
            gui.run_steps(8);
            let button = gui.get_by_label("Back");
            assert!(button.is_focused());
            let footer = button.raw_bounds().unwrap();
            assert!(footer.x1 - footer.x0 < 120.);
            assert!(
                (h as f64 - footer.y1).abs() < 55. && footer.y1 < h as f64,
                "{footer:?}"
            );
            let paint = |text: &str| {
                gui.output()
                    .shapes
                    .iter()
                    .find_map(|shape| match &shape.shape {
                        Shape::Text(t) if t.galley.text() == text => Some((t, shape.clip_rect)),
                        _ => None,
                    })
                    .unwrap_or_else(|| panic!("missing {text} at {w}"))
            };
            let (label, clip) = paint("Record identifier · r7");
            assert!((label.pos.x - footer.x0 as f32).abs() < 2.);
            assert!(clip.bottom() < footer.y0 as f32);
            let glyphs = &label.galley.rows[0].glyphs;
            assert!(glyphs.windows(2).all(|g| g[1].pos.x - g[0].pos.x < 16.));
            let (value, _) = paint(&digest);
            assert!((value.pos.x - label.pos.x).abs() < 1.);
            assert!(value.pos.y > label.pos.y);
            assert!(
                clip.contains_rect(value.visual_bounding_rect()),
                "{clip:?} {:?}",
                value.visual_bounding_rect()
            );
            let rows = &value.galley.rows;
            assert_eq!(
                rows.iter()
                    .flat_map(|r| r.glyphs.iter().map(|g| g.chr))
                    .collect::<String>(),
                digest
            );
            assert!(rows.last().unwrap().glyphs.len() > 2);
            if w > 1000. {
                let a = paint(&left).0.visual_bounding_rect();
                let b = paint(&right).0.visual_bounding_rect();
                assert!(a.right() < b.left() && b.right() <= clip.right());
                assert!(
                    gui.get_by_label("Identity · Changed")
                        .raw_bounds()
                        .unwrap()
                        .y0
                        < footer.y0
                );
            }
            gui.state_mut().2 = true;
            gui.run_steps(6);
            for _ in 0..10 {
                gui.press_key(Key::PageDown);
                gui.run_steps(18);
                assert_eq!(gui.get_by_label("Back").raw_bounds().unwrap(), footer);
            }
            let related = gui.get_by_label("Related").raw_bounds().unwrap();
            assert!(
                related.y0 > clip.top() as f64 && related.y1 < footer.y0,
                "{related:?} {footer:?}"
            );
            for _ in 0..10 {
                gui.press_key(Key::PageUp);
                gui.run_steps(18);
            }
            let first = gui
                .get_all_by_label(&digest)
                .next()
                .unwrap()
                .raw_bounds()
                .unwrap();
            assert!(first.y0 >= clip.top() as f64 && first.y1 <= clip.bottom() as f64);
            assert_eq!(gui.get_by_label("Back").raw_bounds().unwrap(), footer);
            gui.state_mut().2 = false;
            gui.run_steps(12);
        }
        gui.get_by_label("Back").click();
        gui.run_steps(6);
        assert_eq!(table(&*gui.state().0), before);
        assert!(gui.get_by_label(key).is_focused());
        gui.get_by_label(&format!("Open {key}")).click();
        gui.run_steps(6);
        gui.state_mut().2 = true;
        gui.run_steps(6);
        gui.press_key(Key::Tab);
        gui.run_steps(24);
        let link = format!("{} · {}", other, before.page.rows[0].cells[1]);
        let target = gui.get_by_label(&link);
        assert!(target.is_focused());
        assert!(
            target.raw_bounds().unwrap().y1 < gui.get_by_label("Back").raw_bounds().unwrap().y0
        );
        gui.press_key(Key::Enter);
        gui.run_steps(6);
        assert_eq!(table(&*gui.state().0).current_detail().unwrap().key, other);
        gui.press_key(Key::Escape);
        gui.run_steps(6);
        assert!(gui.get_by_label(other).is_focused());
        assert_eq!(
            gui.state()
                .3
                .iter()
                .filter(|a| matches!(a, Action::Back(_)))
                .count(),
            2
        );
    }
}
