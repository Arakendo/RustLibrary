use crossterm::{
    event::{self, Event},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use rustlibrary_corpus_ui::{application::Application, terminal::TerminalAdapter, worker::Worker};
use std::{
    io::{self, IsTerminal},
    time::Duration,
};

struct Restore;
impl Drop for Restore {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
    }
}
fn main() -> io::Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other(
            "Interactive terminal required; use ui-automation for redirected input/output.",
        ));
    }
    let options = rustlibrary_corpus_ui::theme::host_args(std::env::args().skip(1))
        .map_err(io::Error::other)?;
    let mut theme = rustlibrary_corpus_ui::theme::ThemeSession::new(options.theme_path);
    let mut project = Application::interactive(options.extended, options.specimen, options.fixture);
    project.set_locale(options.locale);
    let mut catalogs = rustlibrary_corpus_ui::localization::CatalogFiles {
        directory: options.catalog_dir,
        format: options.catalog_format,
        ..Default::default()
    };
    if let Some(candidate) = catalogs.reload() {
        project.install_catalog(candidate);
    }
    let mut adapter = TerminalAdapter::default();
    enable_raw_mode()?;
    let _restore = Restore;
    execute!(io::stdout(), EnterAlternateScreen)?;
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::CrosstermBackend::new(io::stdout()))?;
    let mut worker = Worker::default();
    loop {
        terminal.draw(|frame| {
            adapter.render_themed(frame, &project.view(), &theme.active);
            let diagnostics = [
                theme
                    .diagnostic
                    .as_ref()
                    .map(|e| format!("Theme: {e} (F5/F6)")),
                catalogs
                    .diagnostic
                    .as_ref()
                    .map(|e| format!("Catalog: {e} (F8/F9)")),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("; ");
            if !diagnostics.is_empty() {
                let area = frame.area();
                frame.render_widget(
                    ratatui::widgets::Paragraph::new(diagnostics).style(
                        ratatui::style::Style::default()
                            .fg(ratatui::style::Color::White)
                            .bg(ratatui::style::Color::Black),
                    ),
                    ratatui::layout::Rect::new(
                        area.x,
                        area.bottom().saturating_sub(1),
                        area.width,
                        1,
                    ),
                );
            }
        })?;
        if event::poll(Duration::from_millis(30))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != crossterm::event::KeyEventKind::Release
                    && key.modifiers.is_empty()
                    && key.code == crossterm::event::KeyCode::F(5)
                {
                    theme.reload();
                } else if key.kind != crossterm::event::KeyEventKind::Release
                    && key.modifiers.is_empty()
                    && key.code == crossterm::event::KeyCode::F(6)
                {
                    theme.reset();
                } else if key.kind != crossterm::event::KeyEventKind::Release
                    && key.modifiers.is_empty()
                    && key.code == crossterm::event::KeyCode::F(7)
                {
                    project.set_locale(project.locale().next());
                } else if key.kind != crossterm::event::KeyEventKind::Release
                    && key.modifiers.is_empty()
                    && key.code == crossterm::event::KeyCode::F(8)
                {
                    if let Some(candidate) = catalogs.reload() {
                        project.install_catalog(candidate);
                    }
                } else if key.kind != crossterm::event::KeyEventKind::Release
                    && key.modifiers.is_empty()
                    && key.code == crossterm::event::KeyCode::F(9)
                {
                    project.install_catalog(Default::default());
                    catalogs.diagnostic = None;
                } else if let Some(intent) = adapter.key(key, &project.view()) {
                    project.intent(intent);
                }
            }
        }
        project.pump(&mut worker);
        if project.should_close() {
            break;
        }
    }
    Ok(())
}
