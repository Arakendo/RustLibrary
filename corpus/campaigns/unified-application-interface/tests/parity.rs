//! One scenario drives both input adapters. Domain inspection checks effects;
//! input actions are never replaced with direct runtime intent calls.
#![cfg(all(feature = "terminal", feature = "desktop-tests"))]
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use eframe::egui;
use egui_kittest::{Harness, kittest::Queryable};
use rustlibrary_corpus_ui::{
    desktop,
    model::{Control, Density, FormWidth, Id, IntentBatch, LayoutHints},
    project::{BuildProfile, Command, Project, Settings},
    terminal::TerminalAdapter,
};

#[derive(Debug, PartialEq)]
struct Observation {
    draft: Settings,
    saved: Option<Settings>,
    executions: u32,
    closing: bool,
}
fn observe(p: &Project) -> Observation {
    Observation {
        draft: p.draft.clone(),
        saved: p.saved.clone(),
        executions: p.executions,
        closing: p.should_close(),
    }
}
trait Driver {
    fn append(&mut self, id: Id, text: &str);
    fn activate(&mut self, id: Id);
    fn select(&mut self, id: Id, item: Id);
    fn confirm(&mut self, yes: bool);
    fn tick(&mut self);
    fn fail(&mut self);
    fn message_visible(&mut self, text: &str);
    fn observation(&self) -> Observation;
}
struct Terminal {
    project: Project,
    adapter: TerminalAdapter,
}
impl Terminal {
    fn key(&mut self, code: KeyCode) {
        if let Some(intent) = self.adapter.key(
            KeyEvent::new(code, KeyModifiers::NONE),
            &self.project.view(),
        ) {
            self.project.intent(intent);
        }
    }
    fn focus(&mut self, id: Id) {
        self.key(KeyCode::Null);
        for _ in 0..self.project.view().controls.len() {
            if self.adapter.focused() == Some(id) {
                return;
            }
            self.key(KeyCode::Tab);
        }
        panic!("control {id} unavailable");
    }
}
impl Driver for Terminal {
    fn select(&mut self, id: Id, item: Id) {
        self.focus(id);
        self.key(KeyCode::Home);
        let count = self
            .project
            .view()
            .controls
            .iter()
            .find_map(|c| match c {
                Control::List {
                    id: list_id, items, ..
                } if *list_id == id => Some(items.len()),
                _ => None,
            })
            .unwrap();
        for _ in 0..count {
            let selected = self.project.view().controls.iter().find_map(|c| match c {
                Control::List {
                    id: list_id,
                    selected,
                    ..
                } if *list_id == id => *selected,
                _ => None,
            });
            if selected == Some(item) {
                return;
            }
            self.key(KeyCode::Right);
        }
        panic!("unknown list item");
    }

    fn append(&mut self, id: Id, text: &str) {
        self.focus(id);
        self.key(KeyCode::End);
        for c in text.chars() {
            self.key(KeyCode::Char(c));
        }
    }
    fn activate(&mut self, id: Id) {
        self.focus(id);
        self.key(KeyCode::Enter);
    }
    fn confirm(&mut self, yes: bool) {
        self.key(if yes { KeyCode::Enter } else { KeyCode::Esc });
    }
    fn tick(&mut self) {
        self.project.tick();
    }
    fn fail(&mut self) {
        let id = self.project.operation_id().unwrap();
        self.project
            .operation_event(id, rustlibrary_corpus_ui::project::OperationEvent::Failed);
    }
    fn observation(&self) -> Observation {
        observe(&self.project)
    }
    fn message_visible(&mut self, text: &str) {
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 20)).unwrap();
        terminal
            .draw(|f| self.adapter.render(f, &self.project.view()))
            .unwrap();
        let rendered = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(rendered.contains(text), "{rendered}");
    }
}
struct Desktop {
    harness: Harness<'static, (Project, IntentBatch)>,
}
impl Desktop {
    fn new() -> Self {
        Self::with_layout(LayoutHints::default(), 640.0)
    }
    fn with_layout(layout: LayoutHints, width: f32) -> Self {
        let mut project = Project::new(true);
        project.layout = layout;
        Self {
            harness: Harness::builder()
                .with_size(egui::vec2(width, 480.0))
                .build_state(
                    |ctx, state: &mut (Project, IntentBatch)| {
                        for intent in state.1.begin(desktop::frame_id(ctx)) {
                            state.0.intent(intent);
                        }
                        for intent in desktop::render(ctx, &state.0.view()) {
                            state.1.push(intent);
                        }
                        if ctx.output(|o| o.num_completed_passes) == 0 {
                            ctx.request_discard("parity multi-pass");
                        }
                        ctx.request_repaint();
                    },
                    (project, IntentBatch::default()),
                ),
        }
    }
    fn label(&self, id: Id) -> String {
        self.harness
            .state()
            .0
            .view()
            .controls
            .iter()
            .find_map(|c| {
                if c.id() != id {
                    return None;
                }
                Some(match c {
                    Control::Text { label, .. }
                    | Control::Toggle { label, .. }
                    | Control::List { label, .. }
                    | Control::Action { label, .. } => label.clone(),
                })
            })
            .expect("known control")
    }
}
impl Driver for Desktop {
    fn select(&mut self, id: Id, item: Id) {
        let label = self
            .harness
            .state()
            .0
            .view()
            .controls
            .iter()
            .find_map(|c| match c {
                Control::List {
                    id: list_id, items, ..
                } if *list_id == id => items.iter().find(|i| i.id == item).map(|i| i.label.clone()),
                _ => None,
            })
            .unwrap();
        self.harness.get_by_label(&label).click();
        self.harness.run_steps(3);
    }

    fn append(&mut self, id: Id, text: &str) {
        self.harness.get_by_label(&self.label(id)).focus();
        self.harness.run_steps(3);
        self.harness.press_key(egui::Key::End);
        self.harness.run_steps(3);
        self.harness
            .input_mut()
            .events
            .push(egui::Event::Text(text.into()));
        self.harness.run_steps(3);
    }
    fn activate(&mut self, id: Id) {
        self.harness.get_by_label(&self.label(id)).click();
        self.harness.run_steps(3);
    }
    fn confirm(&mut self, yes: bool) {
        let view = self.harness.state().0.view();
        let c = view.confirmation.unwrap();
        self.harness
            .get_by_label(if yes { &c.accept } else { &c.dismiss })
            .click();
        self.harness.run_steps(3);
    }
    fn tick(&mut self) {
        self.harness.state_mut().0.tick();
        self.harness.run_steps(3);
    }
    fn fail(&mut self) {
        let p = &mut self.harness.state_mut().0;
        let id = p.operation_id().unwrap();
        p.operation_event(id, rustlibrary_corpus_ui::project::OperationEvent::Failed);
        self.harness.run_steps(3);
    }
    fn observation(&self) -> Observation {
        observe(&self.harness.state().0)
    }
    fn message_visible(&mut self, text: &str) {
        let _ = self.harness.get_by_label(text);
    }
}
fn scenario(driver: &mut dyn Driver) -> Observation {
    scenario_locale(driver, rustlibrary_corpus_ui::localization::Locale::English)
}
fn scenario_locale(
    driver: &mut dyn Driver,
    locale: rustlibrary_corpus_ui::localization::Locale,
) -> Observation {
    let mut catalog = rustlibrary_corpus_ui::localization::Catalog::default();
    catalog.set_locale(locale);
    driver.activate("save");
    driver.message_visible(&catalog.text("name-required"));
    driver.append("name", "Corpus");
    driver.activate("backups");
    driver.append("description", "Extra field");
    driver.select("profile", "release");
    driver.activate("save");
    driver.confirm(false);
    assert_eq!(driver.observation().executions, 0);
    driver.activate("save");
    driver.confirm(true);
    driver.tick();
    driver.append("name", "!");
    for _ in 0..10 {
        driver.tick();
    }
    driver.message_visible(
        &catalog
            .resolve(&rustlibrary_corpus_ui::localization::Message::count(
                "saved", 1,
            ))
            .text,
    );
    driver.observation()
}
#[test]
fn input_driven_terminal_desktop_and_automation_agree() {
    let mut terminal = Terminal {
        project: Project::new(true),
        adapter: TerminalAdapter::default(),
    };
    let mut desktop = Desktop::new();
    let tui = scenario(&mut terminal);
    let gui = scenario(&mut desktop);
    assert_eq!(tui, gui);
    assert_eq!(gui.draft.name, "Corpus!");
    assert_eq!(gui.saved.as_ref().unwrap().name, "Corpus");
    let mut automation = Project::default();
    automation
        .command(Command::Save(Settings {
            profile: BuildProfile::Release,
            name: "Corpus".into(),
            backups: true,
            description: "Extra field".into(),
        }))
        .unwrap();
    for _ in 0..10 {
        automation.tick();
    }
    assert_eq!(automation.saved, gui.saved);
    assert_eq!(automation.executions, gui.executions);
}

fn lifecycle_scenario(driver: &mut dyn Driver) -> Observation {
    driver.append("name", "Preserved");
    driver.activate("save");
    driver.confirm(true);
    driver.tick();
    driver.activate("cancel");
    driver.message_visible("Operation cancelled; draft preserved.");
    for _ in 0..10 {
        driver.tick();
    }
    assert!(driver.observation().saved.is_none());
    driver.activate("save");
    driver.confirm(true);
    driver.fail();
    driver.message_visible("Save failed; draft preserved. Save again to retry.");
    assert_eq!(driver.observation().draft.name, "Preserved");
    driver.activate("save");
    driver.confirm(true);
    for _ in 0..10 {
        driver.tick();
    }
    driver.message_visible("Saved. Executions: 3");
    driver.observation()
}
#[test]
fn input_driven_cancellation_failure_and_retry_agree() {
    let mut terminal = Terminal {
        project: Project::new(true),
        adapter: TerminalAdapter::default(),
    };
    let mut desktop = Desktop::new();
    let tui = lifecycle_scenario(&mut terminal);
    let gui = lifecycle_scenario(&mut desktop);
    assert_eq!(tui, gui);
    assert_eq!(gui.saved.as_ref().unwrap().name, "Preserved");
    assert_eq!(gui.executions, 3);
}

#[test]
fn presentation_hints_do_not_change_workflow_outcomes() {
    let mut baseline = None;
    for layout in [
        LayoutHints::default(),
        LayoutHints {
            density: Density::Compact,
            width: FormWidth::Compact,
            inline_actions: false,
            dock_actions: false,
        },
        LayoutHints {
            density: Density::Comfortable,
            width: FormWidth::Fill,
            inline_actions: true,
            dock_actions: true,
        },
    ] {
        let mut project = Project::new(true);
        project.layout = layout;
        let mut terminal = Terminal {
            project,
            adapter: TerminalAdapter::default(),
        };
        let tui = scenario(&mut terminal);
        for width in [240.0, 640.0] {
            let mut desktop = Desktop::with_layout(layout, width);
            let gui = scenario(&mut desktop);
            assert_eq!(tui, gui);
            if let Some(expected) = &baseline {
                assert_eq!(expected, &gui);
            } else {
                baseline = Some(gui);
            }
        }
    }
}

fn close_scenario(driver: &mut dyn Driver) -> Observation {
    driver.append("name", "Keep me");
    driver.activate("close");
    driver.confirm(false);
    assert!(!driver.observation().closing);
    assert_eq!(driver.observation().draft.name, "Keep me");
    driver.activate("save");
    driver.confirm(true);
    driver.activate("close");
    driver.confirm(false);
    for _ in 0..10 {
        driver.tick();
    }
    assert_eq!(driver.observation().saved.as_ref().unwrap().name, "Keep me");
    driver.append("name", "!");
    driver.activate("close");
    driver.confirm(true);
    assert!(driver.observation().closing);
    driver.observation()
}
#[test]
fn close_confirmation_preserves_or_discards_consistently() {
    let mut terminal = Terminal {
        project: Project::new(true),
        adapter: TerminalAdapter::default(),
    };
    let mut desktop = Desktop::new();
    assert_eq!(close_scenario(&mut terminal), close_scenario(&mut desktop));
}

#[test]
fn french_and_expanded_scenarios_preserve_cross_adapter_outcomes() {
    use rustlibrary_corpus_ui::localization::Locale;
    for locale in [Locale::French, Locale::Expanded] {
        let mut terminal = Terminal {
            project: Project::new(true),
            adapter: TerminalAdapter::default(),
        };
        terminal.project.set_locale(locale);
        let mut desktop = Desktop::new();
        desktop.harness.state_mut().0.set_locale(locale);
        desktop.harness.run_steps(3);
        let tui = scenario_locale(&mut terminal, locale);
        let gui = scenario_locale(&mut desktop, locale);
        assert_eq!(tui, gui);
        assert_eq!(gui.saved.as_ref().unwrap().name, "Corpus");
        assert_eq!(gui.draft.name, "Corpus!");
        assert_eq!(gui.executions, 1);
    }
}
