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
