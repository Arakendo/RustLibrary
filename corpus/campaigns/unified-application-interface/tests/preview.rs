use rustlibrary_corpus_ui::{
    inspector::Inspector,
    model::{Intent, IntentBatch},
};
fn fixture() -> Inspector {
    let mut a = Inspector::default();
    a.execute("route", "actions").unwrap();
    a
}
fn decision(a: &mut Inspector) -> Intent {
    a.execute("preview", "publication").unwrap();
    Intent::Decide(a.page().preview.unwrap().key, true)
}
#[test]
fn stale_parent_restored_premise_and_retries_preserve_history() {
    let mut a = fixture();
    let first = decision(&mut a);
    a.command(first.clone()).unwrap();
    assert!(a.command(first).is_err());
    let prior = a.history().to_vec();
    let wrong_parent = decision(&mut a);
    a.source_changed("4", true).unwrap();
    assert!(a.page().preview.is_none());
    assert!(a.command(wrong_parent).is_err());
    let stale = decision(&mut a);
    a.source_changed("4", false).unwrap();
    assert!(a.execute("preview", "publication").is_err());
    a.source_changed("4", true).unwrap();
    assert!(a.page().preview.is_none());
    assert!(a.command(stale.clone()).is_err());
    assert_eq!(a.history(), prior);
    let valid = decision(&mut a);
    assert!(a.command(stale).is_err());
    assert!(a.command(Intent::Confirm(true)).is_err());
    assert!(a.execute("route", "details").is_err());
    let mut batch = IntentBatch::default();
    batch.begin(1);
    batch.push(valid.clone());
    assert!(batch.begin(1).is_empty());
    batch.push(valid.clone());
    let intents = batch.begin(2);
    assert_eq!(intents.len(), 1);
    for i in intents {
        a.command(i).unwrap();
    }
    assert!(a.command(valid).is_err());
    assert_eq!(&a.history()[..1], prior.as_slice());
    assert_eq!(a.history().len(), 2);
}
#[test]
fn automation_requires_the_current_preview_id() {
    for (verb, id, ok) in [
        ("cancel", "1", true),
        ("accept", "1", true),
        ("accept", "2", false),
    ] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_ui-automation"))
            .args([
                "--inspector",
                "route",
                "actions",
                "preview",
                "publication",
                verb,
                id,
            ])
            .output()
            .unwrap();
        assert_eq!(output.status.success(), ok);
        if !ok {
            assert!(output.stdout.is_empty());
        } else {
            assert!(
                String::from_utf8(output.stdout)
                    .unwrap()
                    .contains(if verb == "accept" {
                        "1 total"
                    } else {
                        "cancelled"
                    })
            );
        }
    }
}
#[cfg(feature = "terminal")]
#[test]
fn terminal_scroll_cancel_restore_and_accept() {
    use crossterm::event::{KeyCode::*, KeyEvent, KeyModifiers};
    use rustlibrary_corpus_ui::terminal::TerminalAdapter;
    let mut a = fixture();
    let mut adapter = TerminalAdapter::default();
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(36, 10)).unwrap();
    let mut decisions = 0;
    for k in [BackTab, Enter, Enter, PageDown, Esc, Enter, End, Enter] {
        if let Some(i) = adapter.key(KeyEvent::new(k, KeyModifiers::NONE), &a.view()) {
            if matches!(i, Intent::Decide(..)) {
                decisions += 1;
            }
            a.intent(i);
        }
        term.draw(|f| adapter.render(f, &a.view())).unwrap();
        let screen: String = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        if k == BackTab || k == Esc {
            assert!(
                screen
                    .chars()
                    .skip(36 * 6)
                    .collect::<String>()
                    .starts_with("> [Preview publication]"),
                "{screen}"
            );
        }
        if k == Esc {
            assert_eq!(adapter.focused(), Some("preview"));
            assert!(a.history().is_empty());
        }
        if k == End {
            assert!(screen.contains("Enter: Publish mock"));
            assert!(screen.contains("session."));
        }
    }
    assert_eq!(decisions, 2);
    assert_eq!(a.history().len(), 1);
    assert_eq!(adapter.focused(), Some("preview"));
}
#[cfg(feature = "desktop-tests")]
#[test]
fn desktop_repeated_passes_cancel_invalidate_and_publish_once() {
    use eframe::egui;
    use egui_kittest::{Harness, kittest::Queryable};
    use rustlibrary_corpus_ui::desktop;
    let mut gui = Harness::builder()
        .with_size(egui::vec2(640., 480.))
        .build_state(
            |ctx, state: &mut (Inspector, IntentBatch, usize)| {
                for i in state.1.begin(desktop::frame_id(ctx)) {
                    if matches!(i, Intent::Decide(..)) {
                        state.2 += 1;
                    }
                    state.0.intent(i)
                }
                for i in desktop::render(ctx, &state.0.view()) {
                    state.1.push(i);
                }
                if ctx.output(|o| o.num_completed_passes) == 0 {
                    ctx.request_discard("preview second pass");
                }
                ctx.request_repaint();
            },
            (fixture(), IntentBatch::default(), 0),
        );
    gui.run_steps(4);
    for height in [480., 800., 480.] {
        gui.set_size(egui::vec2(640., height));
        gui.run_steps(4);
        let button = gui
            .get_by_label("Preview publication")
            .raw_bounds()
            .unwrap();
        assert!(
            (button.y1 - f64::from(height) + 20.).abs() < 2.,
            "{button:?}"
        );
    }
    for attempt in 0..3 {
        if attempt != 2 {
            gui.get_by_label("Preview publication").click();
        }
        gui.run_steps(5);
        gui.get_by_label("Review publication");
        gui.press_key(egui::Key::PageDown);
        gui.run_steps(5);
        match attempt {
            0 => gui.press_key(egui::Key::Escape),
            1 => {
                gui.state_mut().0.source_changed("1", false).unwrap();
                gui.state_mut().0.source_changed("1", true).unwrap();
                gui.run_steps(4);
                gui.press_key(egui::Key::Enter);
            }
            _ => {
                gui.press_key(egui::Key::Tab);
                gui.run_steps(3);
                gui.press_key(egui::Key::Enter);
            }
        }
        gui.run_steps(5);
        if attempt < 2 {
            assert!(gui.state().0.history().is_empty());
        }
        if attempt == 1 {
            // Restored focus means Enter starts a fresh review, never accepts the old one.
            assert_eq!(gui.state().2, 1);
            assert_eq!(gui.state().0.page().preview.unwrap().key.serial, 3);
        }
    }
    assert_eq!(gui.state().0.history().len(), 1);
    assert_eq!(gui.state().2, 2);
}

#[cfg(feature = "desktop-tests")]
#[test]
fn actions_arrows_cross_scrollable_body() {
    use eframe::egui::{self, Key::*};
    use egui_kittest::{Harness, kittest::Queryable};
    use rustlibrary_corpus_ui::{desktop, theme::Theme};
    let (theme, _) = Theme::parse(include_str!("../themes/ocean.toml")).unwrap();
    let mut app = fixture();
    app.intent(Intent::Navigate("actions"));
    let mut gui = Harness::builder()
        .with_size(egui::vec2(640., 540.))
        .build(move |ctx| {
            desktop::render_themed(ctx, &app.view(), &theme);
            ctx.request_repaint();
        });
    for (w, h) in [(640., 540.), (756., 760.), (640., 480.), (640., 360.)] {
        gui.set_size(egui::vec2(w, h));
        gui.run_steps(8);
        gui.get_by_label("Preview publication").focus();
        gui.run_steps(3);
        assert!(gui.get_by_label("Preview publication").is_focused());
        // At 360 points high the property actions start below the viewport.
        // Reverse Tab should reveal them before horizontal navigation.
        let mut steps = vec![];
        if h == 360. {
            gui.press_key_modifiers(egui::Modifiers::SHIFT, Tab);
            gui.run_steps(20);
            assert!(gui.get_by_label("Copy").is_focused());
            steps.push((ArrowLeft, "Inspect exact"));
        } else {
            steps.push((ArrowUp, "Inspect exact"));
        }
        steps.push((ArrowRight, "Copy"));
        if h == 540. {
            // At the right edge the scrollbar must not take focus.
            steps.push((ArrowRight, "Copy"));
        }
        steps.extend([
            (ArrowLeft, "Inspect exact"),
            (ArrowDown, "Preview publication"),
        ]);
        for (key, label) in steps {
            gui.press_key(key);
            gui.run_steps(20);
            assert!(
                gui.get_by_label(label).is_focused(),
                "{w}x{h} {key:?} expected {label}"
            );
            let bounds = gui.get_by_label(label).raw_bounds().unwrap();
            let center = egui::pos2(
                (bounds.x0 + bounds.x1) as f32 / 2.,
                (bounds.y0 + bounds.y1) as f32 / 2.,
            );
            assert!(
                gui.output().shapes.iter().any(|shape| {
                    matches!(&shape.shape, egui::Shape::Rect(rect)
                    if rect.rect.contains(center) && shape.clip_rect.contains(center)
                    && rect.stroke.width > 0.
                    && rect.stroke.color == egui::Color32::from_rgb(0x88,0xdc,0xff))
                }),
                "missing Ocean focus outline on {label}"
            );
        }
    }
}

#[cfg(feature = "desktop-tests")]
#[test]
fn actions_arrows_and_page_keys_review_without_accepting() {
    use eframe::egui::{self, Key::*};
    use egui_kittest::{Harness, kittest::Queryable};
    use rustlibrary_corpus_ui::desktop;
    let mut app = fixture();
    app.execute("preview", "publication").unwrap();
    let mut gui = Harness::builder()
        .with_size(egui::vec2(390., 360.))
        .build(move |ctx| {
            assert!(desktop::render(ctx, &app.view()).is_empty());
            ctx.request_repaint();
        });
    gui.run_steps(6);
    assert!(gui.get_by_label("Cancel").is_focused());
    assert!(gui.get_by_label("Publish mock").is_disabled());
    for key in [PageDown, ArrowDown, End, Tab, Home, PageDown, PageUp, End] {
        gui.press_key(key);
        gui.run_steps(24);
        let publish = gui.get_by_label("Publish mock");
        match key {
            End => assert!(!publish.is_disabled()),
            Tab => assert!(publish.is_focused()),
            Home | PageUp => {
                assert!(publish.is_disabled());
                assert!(gui.get_by_label("Cancel").is_focused());
            }
            _ => {}
        }
    }
}
