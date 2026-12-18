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

## Inspection composition

With results visible, the terminal shows primary and local choices and the
table. Properties and footer actions stay out of traversal and dispatch.
For independent actions, provide a separate route with `results: None`.

A current `Table::detail` takes over the results view. Back starts focused.
Scroll with Up/Down, Page Up/Down or Home/End. Move between Back and related
keys with Left/Right or Tab and press Enter to activate. Escape, Backspace
or b returns to the selected row. Comparisons stack below 64 cells.

Draw before activation and after every input or source update. Enter and c
require a matching painted target. A resize prompt suppresses background
activation. Use unique stable control IDs and fresh request identities.
Revalidate intents in the consumer even if the displayed text is unchanged.

Within results, Up and Down skip unavailable rows. Home and End select the
first and last enabled keys on the current page. Enter opens the selected
key. The star and reverse video mark selection. Long cells show an ellipsis
between their prefix and suffix. Use detail for the full value.
