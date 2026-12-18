#![cfg(all(feature = "terminal", feature = "desktop-tests"))]
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use eframe::egui;
use egui_kittest::{Harness, kittest::Queryable};
use rustlibrary_corpus_ui::{
    desktop, model::IntentBatch, specimen::Specimen, terminal::TerminalAdapter,
};
fn key(specimen: &mut Specimen, adapter: &mut TerminalAdapter, code: KeyCode) {
    if let Some(intent) = adapter.key(KeyEvent::new(code, KeyModifiers::NONE), &specimen.view()) {
        specimen.intent(intent);
    }
}
fn focus(specimen: &mut Specimen, adapter: &mut TerminalAdapter, id: &str) {
    key(specimen, adapter, KeyCode::Null);
    for _ in 0..specimen.view().controls.len() {
        if adapter.focused() == Some(id) {
            return;
        }
        key(specimen, adapter, KeyCode::Tab);
    }
    panic!("missing focus {id}");
}
#[test]
fn shared_specimen_widget_and_terminal_inputs_agree() {
    let mut gui = Harness::builder()
        .with_size(egui::vec2(900.0, 950.0))
        .build_state(
            |ctx, state: &mut (Specimen, IntentBatch)| {
                for intent in state.1.begin(desktop::frame_id(ctx)) {
                    state.0.intent(intent);
                }
                for intent in desktop::render(ctx, &state.0.view()) {
                    state.1.push(intent);
                }
                ctx.request_repaint();
            },
            (Specimen::default(), IntentBatch::default()),
        );
    let mut tui = Specimen::default();
    let mut adapter = TerminalAdapter::default();
    gui.get_by_label("Project name").focus();
    gui.run_steps(3);
    gui.input_mut()
        .events
        .push(egui::Event::Text("Sample".into()));
    gui.run_steps(3);
    focus(&mut tui, &mut adapter, "sample-text");
    for ch in "Sample".chars() {
        key(&mut tui, &mut adapter, KeyCode::Char(ch));
    }
    gui.get_by_label("Specimen: compact density").click();
    gui.run_steps(3);
    focus(&mut tui, &mut adapter, "compact");
    key(&mut tui, &mut adapter, KeyCode::Char(' '));
    gui.get_by_label("Progress at 45%").click();
    gui.run_steps(3);
    focus(&mut tui, &mut adapter, "scenario");
    key(&mut tui, &mut adapter, KeyCode::Home);
    key(&mut tui, &mut adapter, KeyCode::Right);
    key(&mut tui, &mut adapter, KeyCode::Right);
    assert_eq!(tui.view().progress, Some(45));
    assert_eq!(gui.state().0.view().progress, Some(45));
    assert_eq!(tui.text, "Sample");
    assert_eq!(gui.state().0.text, "Sample");
    gui.get_by_label("Cancel operation").click();
    gui.run_steps(3);
    focus(&mut tui, &mut adapter, "sample-cancel");
    key(&mut tui, &mut adapter, KeyCode::Enter);
    gui.get_by_label("Confirm save").click();
    gui.run_steps(3);
    focus(&mut tui, &mut adapter, "sample-confirm");
    key(&mut tui, &mut adapter, KeyCode::Enter);
    assert!(tui.view().confirmation.is_some());
    assert!(gui.state().0.view().confirmation.is_some());
    gui.get_by_label("Confirm").click();
    gui.run_steps(3);
    key(&mut tui, &mut adapter, KeyCode::Enter);
    assert_eq!(tui.accepted, 1);
    assert_eq!(gui.state().0.accepted, 1);
    assert_eq!(tui.view().message, gui.state().0.view().message);
    assert_eq!(tui.compact, gui.state().0.compact);
    assert!(tui.compact);
    // A narrow terminal still scrolls the focused sample into view.
    focus(&mut tui, &mut adapter, "sample-text");
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(45, 12)).unwrap();
    terminal
        .draw(|frame| adapter.render(frame, &tui.view()))
        .unwrap();
    let visible: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(visible.contains("Sample"));
}
