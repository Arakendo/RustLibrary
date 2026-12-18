# rustlibrary-ui-ratatui

Experimental adapter for [rustlibrary-ui](../rustlibrary-ui/README.md).

Use Ratatui 0.29 and Crossterm 0.28.1. Keep one adapter per session to
retain focus and scroll state. The host owns raw mode, cleanup and input.

```rust
use rustlibrary_ui::model::{View, Intent};
use rustlibrary_ui_ratatui::TerminalAdapter;
use crossterm::event::KeyEvent;

fn draw(adapter: &mut TerminalAdapter, frame: &mut ratatui::Frame, view: &View) {
    adapter.render(frame, view);
}

fn input(adapter: &mut TerminalAdapter, key: KeyEvent, view: &View) -> Option<Intent> {
    adapter.key(key, view)
}
```

Redraw after each key, including focus and scroll changes that return no
intent. Use `render_themed` for a validated theme. Copy requests go to the
consumer. This adapter never writes the system clipboard.
