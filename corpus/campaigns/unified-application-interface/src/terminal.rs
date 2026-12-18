pub use rustlibrary_ui_ratatui::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Control, Intent};
    use crate::project::Project;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    fn send(a: &mut TerminalAdapter, p: &mut Project, code: KeyCode) {
        if let Some(i) = a.key(KeyEvent::new(code, KeyModifiers::NONE), &p.view()) {
            p.intent(i);
        }
    }
    #[test]
    fn locale_switch_keeps_terminal_cursor() {
        let mut project = crate::project::Project::default();
        let mut adapter = TerminalAdapter::default();
        for code in [KeyCode::Char('A'), KeyCode::Char('B'), KeyCode::Left] {
            if let Some(intent) =
                adapter.key(KeyEvent::new(code, KeyModifiers::NONE), &project.view())
            {
                project.intent(intent);
            }
        }
        project.set_locale(crate::localization::Locale::French);
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|frame| adapter.render(frame, &project.view()))
            .unwrap();
        assert_eq!(adapter.focused(), Some("name"));
        if let Some(intent) = adapter.key(
            KeyEvent::new(KeyCode::Char('X'), KeyModifiers::NONE),
            &project.view(),
        ) {
            project.intent(intent);
        }
        assert_eq!(project.draft.name, "AXB");
        assert_eq!(project.executions, 0);
    }

    #[test]
    fn theme_reload_preserves_terminal_cursor_and_renders_tokens() {
        let mut project = crate::project::Project::default();
        let mut adapter = TerminalAdapter::default();
        let mut session = crate::theme::ThemeSession::default();
        for code in [KeyCode::Char('A'), KeyCode::Char('B'), KeyCode::Left] {
            if let Some(intent) =
                adapter.key(KeyEvent::new(code, KeyModifiers::NONE), &project.view())
            {
                project.intent(intent);
            }
        }
        assert!(session.replace(include_str!("../themes/ocean.toml")));
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|frame| adapter.render_themed(frame, &project.view(), &session.active))
            .unwrap();
        assert_eq!(
            terminal.backend().buffer()[(0, 0)].bg,
            ratatui::style::Color::Rgb(16, 32, 43)
        );
        assert_eq!(adapter.focused(), Some("name"));
        if let Some(intent) = adapter.key(
            KeyEvent::new(KeyCode::Char('X'), KeyModifiers::NONE),
            &project.view(),
        ) {
            project.intent(intent);
        }
        assert_eq!(project.draft.name, "AXB");
        assert_eq!(project.executions, 0);
    }

    #[test]
    fn grapheme_editing_and_focus_survive_reorder_and_removal() {
        let mut p = Project::new(true);
        p.draft.name = "A\u{1f469}\u{200d}\u{1f4bb}e\u{301}\u{754c}".into();
        let mut a = TerminalAdapter::default();
        send(&mut a, &mut p, KeyCode::Left);
        send(&mut a, &mut p, KeyCode::Backspace);
        assert_eq!(p.draft.name, "A\u{1f469}\u{200d}\u{1f4bb}\u{754c}");
        send(&mut a, &mut p, KeyCode::Left);
        send(&mut a, &mut p, KeyCode::Delete);
        assert_eq!(p.draft.name, "A\u{754c}");
        send(&mut a, &mut p, KeyCode::Char('B'));
        assert_eq!(p.draft.name, "AB\u{754c}");
        let mut view = p.view();
        view.controls.reverse();
        assert_eq!(
            a.key(KeyEvent::new(KeyCode::Char('C'), KeyModifiers::NONE), &view),
            Some(Intent::Edit("name", "ABC\u{754c}".into()))
        );
        view.controls.retain(|c| c.id() != "name");
        a.key(KeyEvent::new(KeyCode::Home, KeyModifiers::NONE), &view);
        assert_ne!(a.focused(), Some("name"));
        assert_ne!(a.focused(), Some("cancel"));
    }
    #[test]
    fn arrows_move_between_rows_without_editing_and_skip_disabled_actions() {
        let mut p = Project::new(false);
        let mut a = TerminalAdapter::default();
        for code in [
            KeyCode::Char('a'),
            KeyCode::Char('b'),
            KeyCode::Left,
            KeyCode::Down,
            KeyCode::Down,
        ] {
            send(&mut a, &mut p, code);
        }
        assert_eq!(a.focused(), Some("profile"));
        for code in [KeyCode::Right, KeyCode::Down, KeyCode::Down, KeyCode::Down] {
            send(&mut a, &mut p, code);
        }
        assert_eq!(a.focused(), Some("close"));
        assert_eq!(p.draft.profile.id(), "release");
        send(&mut a, &mut p, KeyCode::Up);
        assert_eq!(a.focused(), Some("save"));
        for _ in 0..4 {
            send(&mut a, &mut p, KeyCode::Up);
        }
        send(&mut a, &mut p, KeyCode::Char('X'));
        assert_eq!(p.draft.name, "aXb");
        assert_eq!(p.draft.profile.id(), "release");
        send(&mut a, &mut p, KeyCode::BackTab);
        assert_eq!(a.focused(), Some("close"));
    }

    #[test]
    fn list_navigation_uses_stable_ids_and_handles_missing_selection() {
        let p = Project::new(true);
        let mut view = p.view();
        let mut a = TerminalAdapter::default();
        for _ in 0..view.controls.len() {
            if a.focused() == Some("profile") {
                break;
            }
            a.key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE), &view);
        }
        assert_eq!(a.focused(), Some("profile"));
        let index = view
            .controls
            .iter()
            .position(|c| c.id() == "profile")
            .unwrap();
        if let Control::List { items, .. } = &mut view.controls[index] {
            items.reverse();
        }
        let left = KeyEvent::new(KeyCode::Left, KeyModifiers::NONE);
        assert_eq!(
            a.key(left, &view),
            Some(Intent::Select("profile", "release"))
        );
        if let Control::List { items, .. } = &mut view.controls[index] {
            items.retain(|i| i.id != "development");
        }
        assert_eq!(
            a.key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE), &view),
            Some(Intent::Select("profile", "test"))
        );
        if let Control::List { items, .. } = &mut view.controls[index] {
            items.clear();
        }
        assert_eq!(a.key(left, &view), None);
    }

    #[test]
    fn escape_requests_close_then_dismisses_or_accepts_the_decision() {
        let mut p = Project::new(true);
        let mut a = TerminalAdapter::default();
        send(&mut a, &mut p, KeyCode::Char('A'));
        send(&mut a, &mut p, KeyCode::Esc);
        assert!(p.view().confirmation.is_some());
        assert!(!p.should_close());
        send(&mut a, &mut p, KeyCode::Esc);
        assert!(p.view().confirmation.is_none());
        assert_eq!(p.draft.name, "A");
        send(&mut a, &mut p, KeyCode::Esc);
        send(&mut a, &mut p, KeyCode::Enter);
        assert!(p.should_close());
    }

    #[test]
    fn narrow_view_keeps_selected_control_and_unicode_cursor_visible() {
        let mut p = Project::new(true);
        let mut a = TerminalAdapter::default();
        p.draft.name = "\u{754c}".repeat(60);
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(24, 8)).unwrap();
        terminal.draw(|f| a.render(f, &p.view())).unwrap();
        let text = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(text.contains('|'));
        for _ in 0..4 {
            send(&mut a, &mut p, KeyCode::Tab);
        }
        terminal.draw(|f| a.render(f, &p.view())).unwrap();
        let text = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(text.contains("> [Save]"));
    }
    #[test]
    fn key_workflow_preserves_newer_draft_and_extension() {
        let mut p = Project::new(true);
        let mut a = TerminalAdapter::default();
        for c in "Corpus".chars() {
            send(&mut a, &mut p, KeyCode::Char(c));
        }
        send(&mut a, &mut p, KeyCode::Tab);
        send(&mut a, &mut p, KeyCode::Char(' '));
        send(&mut a, &mut p, KeyCode::Tab);
        for c in "Extra field".chars() {
            send(&mut a, &mut p, KeyCode::Char(c));
        }
        send(&mut a, &mut p, KeyCode::Tab);
        send(&mut a, &mut p, KeyCode::Tab);
        send(&mut a, &mut p, KeyCode::Enter);
        send(&mut a, &mut p, KeyCode::Enter);
        send(&mut a, &mut p, KeyCode::Char('!'));
        for _ in 0..10 {
            p.tick();
        }
        assert_eq!(p.saved.as_ref().unwrap().name, "Corpus");
        assert_eq!(p.saved.as_ref().unwrap().description, "Extra field");
        assert!(p.saved.as_ref().unwrap().backups);
        assert_eq!(p.draft.name, "Corpus!");
        assert_eq!(p.executions, 1);
    }
}
