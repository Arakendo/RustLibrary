//! Generic terminal mapping with stable focus and grapheme-aware cursors.
use crate::model::{Control, Density, FormWidth, Id, Intent, View};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph, Wrap},
};
use std::collections::HashMap;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Default)]
pub struct TerminalAdapter {
    focus: Option<Id>,
    cursors: HashMap<Id, usize>,
}
fn available(c: &Control) -> bool {
    !matches!(c, Control::Action { enabled: false, .. })
}
fn boundaries(s: &str) -> Vec<usize> {
    s.grapheme_indices(true)
        .map(|(i, _)| i)
        .chain(std::iter::once(s.len()))
        .collect()
}
impl TerminalAdapter {
    pub fn focused(&self) -> Option<Id> {
        self.focus
    }
    fn reconcile(&mut self, view: &View) {
        if !view
            .controls
            .iter()
            .any(|c| Some(c.id()) == self.focus && available(c))
        {
            self.focus = view.controls.iter().find(|c| available(c)).map(Control::id);
        }
        self.cursors
            .retain(|id, _| view.controls.iter().any(|c| c.id() == *id));
        for c in &view.controls {
            if let Control::Text { id, value, .. } = c {
                let cursor = self.cursors.entry(id).or_insert(value.len());
                *cursor = boundaries(value)
                    .into_iter()
                    .rfind(|i| i <= cursor)
                    .unwrap_or(0);
            }
        }
    }
    pub fn render(&mut self, frame: &mut Frame<'_>, view: &View) {
        self.render_themed(frame, view, &crate::theme::Theme::default());
    }
    pub fn render_themed(
        &mut self,
        frame: &mut Frame<'_>,
        view: &View,
        theme: &crate::theme::Theme,
    ) {
        use ratatui::style::{Color, Style};
        let color = |value: &str| {
            let [r, g, b] = crate::theme::rgb(value).expect("validated theme color");
            Color::Rgb(r, g, b)
        };
        let base = Style::default()
            .fg(color(&theme.colors.text))
            .bg(color(&theme.colors.background));
        frame.render_widget(Block::default().style(base), frame.area());
        let border = match theme.terminal.border {
            crate::theme::Border::Plain => ratatui::widgets::BorderType::Plain,
            crate::theme::Border::Rounded => ratatui::widgets::BorderType::Rounded,
            crate::theme::Border::Double => ratatui::widgets::BorderType::Double,
        };
        self.reconcile(view);
        if frame.area().width < 16 || frame.area().height < 8 {
            frame.render_widget(
                Paragraph::new("Resize: at least 16 x 8").wrap(Wrap { trim: false }),
                frame.area(),
            );
            return;
        }
        let areas = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(2),
                Constraint::Min(3),
                Constraint::Length(3),
            ])
            .split(frame.area());
        frame.render_widget(
            Paragraph::new(view.title.as_str()).style(base.fg(color(&theme.colors.accent))),
            areas[0],
        );
        let preferred = match view.layout.width {
            FormWidth::Compact => 44,
            FormWidth::Reading => 76,
            FormWidth::Fill => areas[1].width,
        };
        let mut form_area = areas[1];
        form_area.width = form_area.width.min(preferred);
        let row_gap = usize::from(
            view.layout.density == Density::Comfortable
                && usize::from(form_area.height.saturating_sub(2))
                    >= view.controls.len().saturating_mul(2),
        );
        let rows: Vec<String> = view
            .controls
            .iter()
            .map(|c| {
                let focused = Some(c.id()) == self.focus;
                let prefix = if focused { "> " } else { "  " };
                let text = match c {
                    Control::Text { id, label, value } => {
                        let cursor = self.cursors.get(id).copied().unwrap_or(value.len());
                        if focused {
                            return format!(
                                "{prefix}{}",
                                cursor_window(
                                    &format!("{label}: {}", &value[..cursor]),
                                    &value[cursor..],
                                    usize::from(form_area.width.saturating_sub(4))
                                )
                            );
                        }
                        format!("{label}: {value}")
                    }
                    Control::Toggle { label, value, .. } => {
                        format!("[{}] {label}", if *value { "x" } else { " " })
                    }
                    Control::List {
                        label,
                        items,
                        selected,
                        ..
                    } => {
                        let selected_label = items
                            .iter()
                            .find(|item| Some(item.id) == *selected)
                            .map(|item| item.label.as_str())
                            .unwrap_or("No selection");
                        format!("{label}: < {selected_label} > (Up/Down)")
                    }
                    Control::Action { label, enabled, .. } => {
                        format!("[{label}]{}", if *enabled { "" } else { " (unavailable)" })
                    }
                };
                format!("{prefix}{text}")
            })
            .collect();
        let mut spaced = Vec::new();
        for row in rows {
            spaced.push(row);
            if row_gap > 0 {
                spaced.push(String::new());
            }
        }
        let selected = view
            .controls
            .iter()
            .position(|c| Some(c.id()) == self.focus)
            .unwrap_or(0);
        let visible = usize::from(areas[1].height.saturating_sub(2)).max(1);
        let offset = (selected * (row_gap + 1)).saturating_sub(visible - 1);
        frame.render_widget(
            Paragraph::new(
                spaced
                    .into_iter()
                    .skip(offset)
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
            .style(base)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(border)
                    .border_style(Style::default().fg(color(&theme.colors.focus))),
            ),
            form_area,
        );
        let message = if let Some(c) = &view.confirmation {
            format!("{}\nEnter: {}; Esc: {}", c.message, c.accept, c.dismiss)
        } else {
            format!(
                "{}\nProgress: {}\nTab: focus; arrows/Home/End: edit; Esc: exit",
                view.message,
                view.progress.map_or("-".into(), |p| format!("{p}%"))
            )
        };
        frame.render_widget(
            Paragraph::new(message)
                .style(base)
                .wrap(Wrap { trim: false }),
            areas[2],
        );
    }
    pub fn key(&mut self, key: KeyEvent, view: &View) -> Option<Intent> {
        self.reconcile(view);
        if key.kind == KeyEventKind::Release
            || key
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            return None;
        }
        if view.confirmation.is_some() {
            return match key.code {
                KeyCode::Enter => Some(Intent::Confirm(true)),
                KeyCode::Esc => Some(Intent::Confirm(false)),
                _ => None,
            };
        }
        if key.code == KeyCode::Esc {
            return Some(Intent::RequestClose);
        }
        let focus = self.focus?;
        let selectable: Vec<_> = view
            .controls
            .iter()
            .filter(|c| available(c))
            .map(Control::id)
            .collect();
        if matches!(key.code, KeyCode::Tab | KeyCode::BackTab) {
            let current = selectable.iter().position(|id| *id == focus).unwrap_or(0);
            let step = if key.code == KeyCode::Tab {
                1
            } else {
                selectable.len() - 1
            };
            self.focus = Some(selectable[(current + step) % selectable.len()]);
            return None;
        }
        match view.controls.iter().find(|c| c.id() == focus)? {
            Control::Text { id, value, .. } => {
                let cursor = self.cursors.get_mut(id).expect("reconciled");
                let edges = boundaries(value);
                let previous = edges.iter().copied().rfind(|i| i < cursor).unwrap_or(0);
                let next = edges
                    .iter()
                    .copied()
                    .find(|i| i > cursor)
                    .unwrap_or(value.len());
                let mut draft = value.clone();
                match key.code {
                    KeyCode::Left => {
                        *cursor = previous;
                        return None;
                    }
                    KeyCode::Right => {
                        *cursor = next;
                        return None;
                    }
                    KeyCode::Home => {
                        *cursor = 0;
                        return None;
                    }
                    KeyCode::End => {
                        *cursor = value.len();
                        return None;
                    }
                    KeyCode::Char(c) => {
                        draft.insert(*cursor, c);
                        *cursor += c.len_utf8();
                    }
                    KeyCode::Backspace => {
                        draft.replace_range(previous..*cursor, "");
                        *cursor = previous;
                    }
                    KeyCode::Delete => {
                        draft.replace_range(*cursor..next, "");
                    }
                    _ => return None,
                }
                Some(Intent::Edit(id, draft))
            }
            Control::List {
                id,
                items,
                selected,
                ..
            } => {
                if items.is_empty() {
                    return None;
                }
                let current = items.iter().position(|item| Some(item.id) == *selected);
                let index = match key.code {
                    KeyCode::Up => current.map_or(items.len() - 1, |i| i.saturating_sub(1)),
                    KeyCode::Down => current.map_or(0, |i| (i + 1).min(items.len() - 1)),
                    KeyCode::Home => 0,
                    KeyCode::End => items.len() - 1,
                    KeyCode::Enter => current.unwrap_or(0),
                    _ => return None,
                };
                Some(Intent::Select(id, items[index].id))
            }
            Control::Toggle { id, value, .. }
                if matches!(key.code, KeyCode::Enter | KeyCode::Char(' ')) =>
            {
                Some(Intent::Toggle(id, !value))
            }
            Control::Action {
                id, enabled: true, ..
            } if matches!(key.code, KeyCode::Enter | KeyCode::Char(' ')) => {
                Some(Intent::Activate(id))
            }
            _ => None,
        }
    }
}
fn cursor_window(before: &str, after: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    let mut used = 1;
    let mut left = Vec::new();
    for g in before.graphemes(true).rev() {
        let w = UnicodeWidthStr::width(g);
        if used + w > width {
            break;
        }
        used += w;
        left.push(g);
    }
    left.reverse();
    let mut result = left.concat();
    result.push('|');
    for g in after.graphemes(true) {
        let w = UnicodeWidthStr::width(g);
        if used + w > width {
            break;
        }
        used += w;
        result.push_str(g);
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Project;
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
    fn list_navigation_uses_stable_ids_and_handles_missing_selection() {
        let p = Project::new(true);
        let mut view = p.view();
        let mut a = TerminalAdapter {
            focus: Some("profile"),
            ..Default::default()
        };
        let index = view
            .controls
            .iter()
            .position(|c| c.id() == "profile")
            .unwrap();
        if let Control::List { items, .. } = &mut view.controls[index] {
            items.reverse();
        }
        let up = KeyEvent::new(KeyCode::Up, KeyModifiers::NONE);
        assert_eq!(a.key(up, &view), Some(Intent::Select("profile", "release")));
        if let Control::List { items, .. } = &mut view.controls[index] {
            items.retain(|i| i.id != "development");
        }
        assert_eq!(
            a.key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE), &view),
            Some(Intent::Select("profile", "test"))
        );
        if let Control::List { items, .. } = &mut view.controls[index] {
            items.clear();
        }
        assert_eq!(a.key(up, &view), None);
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
        assert!(
            UnicodeWidthStr::width(cursor_window("\u{754c}\u{754c}\u{754c}", "abc", 5).as_str())
                <= 5
        );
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
