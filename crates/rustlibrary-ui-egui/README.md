# rustlibrary-ui-egui

Experimental adapter for [rustlibrary-ui](../rustlibrary-ui/README.md).

Use egui 0.31.1. The host owns the window, clipboard and event loop.
Keep an IntentBatch across frames. Dispatch the previous frame once before
rendering. Request another frame when input produces intents.

```rust
use rustlibrary_ui::model::{IntentBatch, View, Intent};
use rustlibrary_ui_egui::{frame_id, render};

fn update(ctx: &egui::Context, batch: &mut IntentBatch,
          mut handle: impl FnMut(Intent), view: impl Fn() -> View) {
    for intent in batch.begin(frame_id(ctx)) {
        handle(intent);
    }
    for intent in render(ctx, &view()) {
        batch.push(intent);
        ctx.request_repaint();
    }
}
```

Use `render_themed` to supply a validated theme. Call `window_close` to
intercept close requests if the application needs to confirm them.

## Result rows

Click anywhere on a row to select it. Double-click the same enabled row to
open it, or press Enter on the selected row. Keep using `IntentBatch` so
repeated layout passes deliver one action. Keys and requests must stay stable
across both clicks. Narrow panes stack the labeled cells. Long text wraps.
A check mark identifies the selected row independently of its background.

### Record detail

At 960 available points or more the list and detail share the width equally.
Narrower windows show detail alone. Comparison values stack when the detail
content has less than 400 points. The framed pane keeps a compact Back button
at the lower left. Only the body scrolls. Back receives focus on opening.
Use Page Up and Page Down to read the record, then Tab to reach related
links. Back or Escape returns focus to the current row, including a row
reached through a related key.

Text is left aligned and non-selectable. A status value with at least 32
characters and no whitespace appears on its own line under its scope and
revision. Such values use a monospaced face in both statuses and comparisons.
Wrapping leaves the underlying text intact.
