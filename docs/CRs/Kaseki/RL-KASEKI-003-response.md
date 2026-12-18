# RL-KASEKI-003 · Desktop detail pane

Accepted for the [egui adapter](../../../crates/rustlibrary-ui-egui/README.md#record-detail).
The shared model, terminal presentation and automation output are unchanged.

egui columns justify their children. Wrapped labels inherited that setting
and could stretch a short line before an unbroken value. The record and
each comparison column now use a left-aligned layout without justification.
The framed pane reserves space for Back before measuring the scrolling body.
Back is registered first so Tab can move directly into related links.

## Supplier checks

The [desktop pane regression](../../../corpus/campaigns/unified-application-interface/tests/detail.rs)
uses both synthetic consumers and real egui layout and input events.

| Case | Result |
| --- | --- |
| Short record, 1180×760 | Heading and fields precede a compact bottom-left Back button. Label glyph advances remain under 16 points for the test label. Scope, revision and value share an inset. |
| Long record, 12 statuses | All 64 painted identifier characters match in order. Page Down reaches Related. Page Up returns to the first identifier. Footer bounds remain fixed. |
| Comparison | Two long values stay in separate columns with the assessment visible. Existing tests also cover stacked values at 390×600. |
| 1180×760 to 520×420 and back | The same selected record survives the split and dedicated layouts. Back stays focused and inside the window. |
| Navigation | Clicking Back restores the original list state. Tab reveals the first enabled link, Enter follows it and Escape restores focus to that destination. Each return emits one Back action. |

```powershell
cargo test --locked -p rustlibrary-corpus-ui --all-features --test detail
```

The checks use egui paint output and accessibility bounds. Kaseki's native
Purchase history and Track archive operator cases still need consumer replay.
