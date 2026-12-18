#![doc = include_str!("../README.md")]
//! Generic terminal mapping with stable focus and grapheme-aware cursors.
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph, Wrap},
};
use rustlibrary_ui::model::{Control, Density, FormWidth, Id, Intent, View};
use std::collections::HashMap;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Default)]
pub struct TerminalAdapter {
    focus: Option<Id>,
    route: Option<Id>,
    review_serial: Option<u64>,
    review_offset: usize,
    review_max: usize,
    review_height: usize,
    remembered: HashMap<Id, Id>,
    detail_offset: usize,
    cursors: HashMap<Id, usize>,
}
fn available(c: &Control) -> bool {
    !matches!(c, Control::Action { enabled: false, .. })
}
// Arrow navigation stops at the edges. Tab traversal cycles.
fn focus_target(ids: &[Id], current: Id, key: KeyEvent) -> Option<Id> {
    let i = ids.iter().position(|id| *id == current)?;
    let next = match key.code {
        KeyCode::Up => i.saturating_sub(1),
        KeyCode::Down => (i + 1).min(ids.len() - 1),
        KeyCode::BackTab => (i + ids.len() - 1) % ids.len(),
        KeyCode::Tab if key.modifiers.contains(KeyModifiers::SHIFT) => {
            (i + ids.len() - 1) % ids.len()
        }
        KeyCode::Tab => (i + 1) % ids.len(),
        _ => return None,
    };
    Some(ids[next])
}
fn cycle(options: &[String], current: &str, forward: bool) -> Option<String> {
    let i = options.iter().position(|k| k == current)?;
    let step = if forward { 1 } else { options.len() - 1 };
    Some(options[(i + step) % options.len()].clone())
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
        self.render_themed(frame, view, &rustlibrary_ui::theme::Theme::default());
    }
    pub fn render_themed(
        &mut self,
        frame: &mut Frame<'_>,
        view: &View,
        theme: &rustlibrary_ui::theme::Theme,
    ) {
        use ratatui::style::{Color, Style};
        let color = |value: &str| {
            let [r, g, b] = rustlibrary_ui::theme::rgb(value).expect("validated theme color");
            Color::Rgb(r, g, b)
        };
        let base = Style::default()
            .fg(color(&theme.colors.text))
            .bg(color(&theme.colors.background));
        frame.render_widget(Block::default().style(base), frame.area());
        let border = match theme.terminal.border {
            rustlibrary_ui::theme::Border::Plain => ratatui::widgets::BorderType::Plain,
            rustlibrary_ui::theme::Border::Rounded => ratatui::widgets::BorderType::Rounded,
            rustlibrary_ui::theme::Border::Double => ratatui::widgets::BorderType::Double,
        };
        if let Some(page) = &view.inspection {
            self.draw_page(frame, view, page, base);
            return;
        }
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
                Constraint::Length(if view.progress.is_some() || view.confirmation.is_some() {
                    3
                } else {
                    2
                }),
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
                        format!("{label}: < {selected_label} > (Left/Right)")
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
                "{}{}\nUp/Down or Tab: focus  Left/Right: edit or choose  Esc: exit",
                view.message,
                view.progress
                    .map_or_else(String::new, |p| format!("\nProgress: {p}%"))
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
        if let Some(page) = &view.inspection {
            return self.page_key(key, page);
        }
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
        if let Some(next) = focus_target(&selectable, focus, key) {
            self.focus = Some(next);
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
                    KeyCode::Left => current.map_or(items.len() - 1, |i| i.saturating_sub(1)),
                    KeyCode::Right => current.map_or(0, |i| (i + 1).min(items.len() - 1)),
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
use rustlibrary_ui::model::{Inspection, visible};
impl TerminalAdapter {
    fn page_focus(&mut self, page: &Inspection) -> Vec<Id> {
        let ids: Vec<_> = std::iter::once(page.primary.id)
            .chain(page.local.iter().map(|c| c.id))
            .chain(page.results.iter().map(|t| t.id))
            .chain(page.properties.iter().map(|p| p.id))
            .chain(page.action.iter().map(|(id, _)| *id))
            .collect();
        let route = page.primary.selected;
        if self.route != Some(route) || !self.focus.is_some_and(|id| ids.contains(&id)) {
            self.route = Some(route);
            // A route change must not redirect the next horizontal key into a local choice.
            self.focus = Some(page.primary.id);
            self.detail_offset = 0;
        }
        if let Some(id) = self.focus.filter(|id| *id != page.primary.id) {
            self.remembered.insert(route, id);
        }
        ids
    }
    fn page_key(&mut self, key: KeyEvent, page: &Inspection) -> Option<Intent> {
        if key.kind == KeyEventKind::Release
            || key
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            return None;
        }
        if let Some(preview) = &page.preview {
            match key.code {
                KeyCode::Esc => return Some(Intent::Decide(preview.key.clone(), false)),
                KeyCode::Enter
                    if key.kind == KeyEventKind::Press
                        && self.review_serial == Some(preview.key.serial)
                        && self.review_offset == self.review_max =>
                {
                    return Some(Intent::Decide(preview.key.clone(), true));
                }
                KeyCode::Down => self.review_offset = (self.review_offset + 1).min(self.review_max),
                KeyCode::Up => self.review_offset = self.review_offset.saturating_sub(1),
                KeyCode::PageDown => {
                    self.review_offset =
                        (self.review_offset + self.review_height).min(self.review_max)
                }
                KeyCode::PageUp => {
                    self.review_offset = self.review_offset.saturating_sub(self.review_height)
                }
                KeyCode::End => self.review_offset = self.review_max,
                KeyCode::Home => self.review_offset = 0,
                _ => {}
            }
            return None;
        }
        let ids = self.page_focus(page);
        let id = self.focus?;
        if key.code == KeyCode::Esc {
            return Some(Intent::RequestClose);
        }
        if page.action.as_ref().is_some_and(|a| a.0 == id)
            && key.code == KeyCode::Enter
            && key.kind == KeyEventKind::Press
        {
            return Some(Intent::Activate(id));
        }
        if id == page.primary.id && key.code == KeyCode::Enter {
            self.focus = self
                .remembered
                .get(page.primary.selected)
                .copied()
                .filter(|target| ids.contains(target))
                .or_else(|| ids.get(1).copied())
                .or(Some(id));
            self.detail_offset = 0;
            self.page_focus(page);
            return None;
        }
        if let Some(t) = page.results.as_ref().filter(|t| t.id == id) {
            use rustlibrary_ui::results::Action;
            let i = t.selected_index();
            let action = match key.code {
                KeyCode::Down if i.is_none_or(|i| i + 1 < t.page.rows.len()) => Some(
                    Action::Select(t.page.rows.get(i.map_or(0, |i| i + 1))?.key.clone()),
                ),
                KeyCode::Up if i.is_some_and(|i| i > 0) => {
                    Some(Action::Select(t.page.rows[i? - 1].key.clone()))
                }
                KeyCode::Enter => Some(Action::Activate(t.page.rows[i?].key.clone())),
                KeyCode::PageDown if t.page.next.is_some() => Some(Action::Next),
                KeyCode::PageUp if t.request.cursor > 0 => Some(Action::Previous),
                KeyCode::Char('s') => Some(Action::Reverse),
                KeyCode::Char('f') => {
                    Some(Action::Filter(cycle(&t.filters, &t.request.query, true)?))
                }
                KeyCode::Left | KeyCode::Right => Some(Action::Source(cycle(
                    &t.sources,
                    &t.request.context,
                    key.code == KeyCode::Right,
                )?)),
                _ => None,
            };
            if let Some(action) = action {
                return Some(t.intent(action));
            }
        }
        if let Some(next) = focus_target(&ids, id, key) {
            if next != id {
                self.focus = Some(next);
                self.detail_offset = 0;
                self.page_focus(page);
            }
            return None;
        }
        if let Some(c) = std::iter::once(&page.primary)
            .chain(&page.local)
            .find(|c| c.id == id)
        {
            let enabled: Vec<_> = c.options.iter().filter(|o| o.disabled.is_none()).collect();
            let i = enabled
                .iter()
                .position(|o| o.key == c.selected)
                .unwrap_or(0);
            let next = match key.code {
                KeyCode::Left => i.checked_sub(1)?,
                KeyCode::Right => i + 1,
                KeyCode::Home => 0,
                KeyCode::End => enabled.len().checked_sub(1)?,
                _ => return None,
            };
            return c.choose(enabled.get(next)?.key, id == page.primary.id).ok();
        }
        match key.code {
            KeyCode::Enter => return Some(Intent::Inspect(id)),
            KeyCode::Char('c') => return Some(Intent::CopyValue(id)),
            KeyCode::PageDown => self.detail_offset = self.detail_offset.saturating_add(1),
            KeyCode::PageUp => self.detail_offset = self.detail_offset.saturating_sub(1),
            _ => {}
        }
        None
    }
    fn draw_page(
        &mut self,
        frame: &mut Frame<'_>,
        view: &View,
        page: &Inspection,
        base: ratatui::style::Style,
    ) {
        self.page_focus(page);
        let area = frame.area();
        if area.width < 16 || area.height < 8 {
            self.review_serial = None;
            frame.render_widget(Paragraph::new("Resize: at least 16 x 8"), area);
            return;
        }
        let width = usize::from(area.width);
        if let Some(preview) = &page.preview {
            if self.review_serial != Some(preview.key.serial) {
                self.review_offset = 0;
                self.review_serial = Some(preview.key.serial);
            }
            let mut body = vec![];
            for line in preview.lines() {
                let mut part = String::new();
                for g in line.graphemes(true) {
                    if part.width() + g.width() > width {
                        body.push(part);
                        part = String::new();
                    }
                    part.push_str(g);
                }
                body.push(part);
            }
            self.review_height = usize::from(area.height) - 3;
            self.review_max = body.len().saturating_sub(self.review_height);
            self.review_offset = self.review_offset.min(self.review_max);
            let mut lines = vec![visible(&preview.title)];
            lines.extend(
                body.into_iter()
                    .skip(self.review_offset)
                    .take(self.review_height),
            );
            lines.resize(self.review_height + 1, String::new());
            lines.push(if self.review_offset == self.review_max {
                format!("Enter: {}", preview.accept)
            } else {
                "PgDn: more".into()
            });
            lines.push(format!("Esc: {}  Up/Down: scroll", preview.cancel));
            frame.render_widget(Paragraph::new(lines.join("\n")).style(base), area);
            return;
        }
        let mut lines = vec![view.title.clone()];
        for c in std::iter::once(&page.primary).chain(&page.local) {
            let mark = if self.focus == Some(c.id) { ">" } else { " " };
            let mut line = format!("{mark} {}:", c.label);
            for o in &c.options {
                let label = visible(&o.label);
                line.push_str(&if o.key == c.selected {
                    format!(" [{label}]")
                } else if o.disabled.is_some() {
                    format!(" ({label})")
                } else {
                    format!(" {label}")
                });
            }
            if line.width() > width {
                let current = c
                    .options
                    .iter()
                    .find(|o| o.key == c.selected)
                    .map(|o| visible(&o.label))
                    .unwrap_or_default();
                line = format!("{mark} < {current} >");
            }
            lines.push(line);
        }
        if let Some(t) = &page.results {
            let active = self.focus == Some(t.id);
            lines.push(format!(
                "{} {} / {} / Key {}",
                if active { ">" } else { " " },
                visible(&t.request.context),
                visible(&t.request.query),
                if t.request.descending { "desc" } else { "asc" }
            ));
            lines.push(t.summary());
            let compact = width < 50 || area.height < 10;
            let format_row = |cells: &[String]| {
                let mut line = String::new();
                for cell in cells {
                    let text = visible(cell);
                    line.push_str(&text);
                    line.push_str(&" ".repeat(16usize.saturating_sub(text.width())));
                }
                line
            };
            if !compact {
                lines.push(format!("  {}", format_row(&t.columns)));
            }
            let detail = if compact {
                t.selected_index()
                    .map(|i| visible(&t.page.rows[i].cells.join(" / ")))
            } else {
                None
            };
            let footer = if detail.is_some() && area.height >= 10 {
                4
            } else {
                3
            };
            let count = usize::from(area.height)
                .saturating_sub(lines.len() + footer)
                .max(1);
            let skip = (t.selected_index().unwrap_or(0) + 1).saturating_sub(count);
            for row in t.page.rows.iter().skip(skip).take(count) {
                let selected = t.selected.as_ref() == Some(&row.key);
                let cell = if compact {
                    visible(&row.key)
                } else {
                    format_row(&row.cells)
                };
                lines.push(format!("{} {cell}", if selected { "*" } else { " " }));
            }
            lines.resize(usize::from(area.height) - footer, String::new());
            if let Some(detail) = detail {
                let mut chars = detail.chars();
                for _ in 0..footer - 2 {
                    lines.push(chars.by_ref().take(width).collect());
                }
            } else {
                lines.push(visible(&view.message));
            }
            lines.push(if active {
                "Up/Down: row  Left/Right: source  PgUp/PgDn: page".into()
            } else {
                "Left/Right: section  Down: results".into()
            });
            lines.push("s: sort  f: filter  Enter: open  Tab: focus  Esc: close".into());
            frame.render_widget(Paragraph::new(lines.join("\n")).style(base), area);
            return;
        }
        let mut rows = Vec::new();
        let mut start = 0;
        let mut end: usize = 0;
        let label_width = page
            .properties
            .iter()
            .map(|p| visible(&p.label).width())
            .max()
            .unwrap_or(0)
            .min(width / 3);
        for p in &page.properties {
            let focused = self.focus == Some(p.id);
            if focused {
                start = rows.len();
            }
            let label = visible(&p.label);
            let line = format!(
                "{} {}: {}{}",
                if focused { ">" } else { " " },
                label,
                " ".repeat(label_width.saturating_sub(label.width())),
                p.display()
            );
            let mut row = String::new();
            for g in line.graphemes(true) {
                if row.width() + g.width() > width {
                    rows.push(row);
                    row = String::new();
                }
                row.push_str(g);
            }
            rows.push(row);
            if focused {
                end = rows.len();
            }
        }
        let footer = 3 + usize::from(page.action.is_some());
        let h = usize::from(area.height)
            .saturating_sub(lines.len() + footer)
            .max(1);
        self.detail_offset = self.detail_offset.min(end.saturating_sub(start + h));
        let offset = end.min(start + h).saturating_sub(h) + self.detail_offset;
        lines.extend(rows.into_iter().skip(offset).take(h));
        lines.resize(usize::from(area.height) - footer, String::new());
        if let Some((id, label)) = &page.action {
            lines.push(format!(
                "{} [{}]",
                if self.focus == Some(*id) { ">" } else { " " },
                visible(label)
            ));
        }
        let mut message = visible(&view.message);
        if message.width() > width {
            message = message.graphemes(true).take(width - 1).collect::<String>() + "…";
        }
        lines.push(message);
        lines.push(if self.focus == Some(page.primary.id) {
            "Left/Right: section  Down: first row  Enter: resume  Tab: focus  Esc: close".into()
        } else {
            "Up/Down or Tab: focus  Left/Right: choose  Enter: inspect  c: copy  Esc: close".into()
        });
        if end.saturating_sub(start) > h {
            lines.push(format!(
                "PgUp/PgDn: scroll ({}/{})",
                self.detail_offset + 1,
                end - start - h + 1
            ));
        } else if let Some(field) = page.properties.iter().find(|p| Some(p.id) == self.focus) {
            lines.push(if field.copy {
                "Copy available".into()
            } else {
                "Copy disabled".into()
            });
        } else {
            lines.push(
                std::iter::once(&page.primary)
                    .chain(&page.local)
                    .flat_map(|group| &group.options)
                    .filter_map(|o| {
                        o.disabled
                            .as_ref()
                            .map(|reason| format!("{}: {}", o.label, reason))
                    })
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
        frame.render_widget(Paragraph::new(lines.join("\n")).style(base), area);
    }
}

#[test]
fn cursor_window_respects_cell_limit() {
    assert!(
        UnicodeWidthStr::width(cursor_window("\u{754c}\u{754c}\u{754c}", "abc", 5).as_str()) <= 5
    );
}
