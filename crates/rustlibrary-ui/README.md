# rustlibrary-ui

Experimental shared view and intent types for Rust 1.85 and later. The default
build has no dependencies. Enable `theme` for validated TOML and theme reload.
Use a local path to this checkout. The packages are unpublished.

For an application next to RustLibrary, include the core and the adapters
you use. Remove the corresponding toolkit dependency when omitting an adapter.

```toml
[dependencies]
rustlibrary-ui = { path = "../RustLibrary/crates/rustlibrary-ui" }
rustlibrary-ui-egui = { path = "../RustLibrary/crates/rustlibrary-ui-egui" }
egui = "=0.31.1"
rustlibrary-ui-ratatui = { path = "../RustLibrary/crates/rustlibrary-ui-ratatui" }
ratatui = "=0.29.0"
crossterm = "=0.28.1"
```

## Define a view once

```rust
use rustlibrary_ui::model::{Choice, Inspection, Intent, OptionItem, View};

let sections = Choice {
    id: "tabs",
    label: "Section".into(),
    selected: "summary",
    options: ["summary", "details"].map(|key| OptionItem {
        key, label: key.into(), disabled: None,
    }).to_vec(),
};
assert_eq!(sections.choose("details", true), Ok(Intent::Navigate("details")));
let view = View {
    title: "Inventory".into(),
    layout: Default::default(),
    inspection: Some(Inspection {
        primary: sections,
        local: vec![],
        properties: vec![],
        results: None,
        action: None,
        preview: None,
    }),
    controls: vec![],
    message: String::new(),
    progress: None,
    confirmation: None,
};
```

Keep the state in your application. Pass the same view to either
[egui](../rustlibrary-ui-egui/README.md) or
[Ratatui](../rustlibrary-ui-ratatui/README.md). Handle each intent in the
application, then rebuild the view. Automation can submit intents directly.
Use `controls` for a form or `inspection` for a browser. Inspection takes
precedence. Use stable static IDs for controls and owned keys for result rows.

## Consumer responsibilities

- Build properties from the authorized projection. Omit private data before
  constructing the view. Visible text remains readable. Check permission
  again on every inspect and copy request.
- Keep one `results::Table` alive across source changes. Pass the request
  from the intent to `apply`. A successful `None` means fetch the updated
  request. Call `begin` before fetching and `deliver` with the returned
  identity for success or error. Ignore rejected deliveries. Provide a
  nonzero page limit and unique row keys. Previous uses fixed page offsets.
- Bind a preview to a fresh serial and all material revisions. Invalidate
  stale previews, check the current key and authorization, and consume the
  decision once before applying an effect. Batch coalescing alone cannot
  enforce that rule.

The [corpus](../../corpus/campaigns/unified-application-interface/README.md)
provides two working consumers, native hosts, direct commands and tests.
The reusable controls still contain English interaction hints. No production
Kaseki integration or stable API is claimed.
