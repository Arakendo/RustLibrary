# Maintainer triage of RL-KASEKI-002

Reviewed 2026-12-17 against RustLibrary 6387bc1. The
[request](RL-KASEKI-002-responsive-results-and-focus.md) covers the experimental
UI crates. This response separates the terminal defect from the layout work.

## Priority 1 · Hidden terminal targets

Confirmed. The renderer returned after drawing results while traversal still
included properties and actions. The c key could also emit a property copy
request for the table itself. The [terminal adapter](../../../crates/rustlibrary-ui-ratatui/src/lib.rs)
now excludes both hidden groups and checks Enter and c against the last
painted target. A selected row must match both the request and key. A
resize-only screen blocks activation. Unrelated desktop layout is unchanged.

Use [table detail](../../../crates/rustlibrary-ui-ratatui/README.md#inspection-composition)
for a selected record. Use a separate route without results for independent
properties or actions. The consumer owns permissions, query and effects.

### Regression evidence

[Results tests](../../../corpus/campaigns/unified-application-interface/tests/results.rs)
use both generated definitions with the same adapter and no host changes.
Run from the repository root with Rust 1.85.

```powershell
cargo test --locked -p rustlibrary-corpus-ui --features terminal --test results visible_focus
```

| Probe | Expected observation |
| --- | --- |
| Fresh 80×24, 2 and 12 rows, key00 selected | Tab reaches the table, Tab returns to primary. Enter there resumes the table. No hidden inspect or publish intent. |
| BackTab twice, Up, Down, c and Enter | Focus cycles between primary and table. Copy emits nothing. Enter activates key00 with the current request. |
| Resize to 12×5, then 80×24 without results | No activation on the resize prompt. Tab exposes Detail with SENTINEL or the separate Publish action. Enter emits Inspect or Activate respectively. |
| Replace the displayed value or action label, then restore results at 32×10 | No activation of the replacement before redraw. Table focus resumes without hidden copy. |
| Change request serial, then selected key | Enter is ignored until each new target is drawn. At 32×10 the selected key11 scrolls into view and opens by key. |

These are TestBackend observations. No live Kaseki changes or release decisions.

## Results implementation and evidence

The [row migration](../../../crates/rustlibrary-ui/README.md#results-row-migration-for-rl-kaseki-002)
requires `disabled: None` on existing row literals. Supply a reason to
disable selection and activation. Core command checks, the Open button,
pointer handling and terminal navigation use this availability. Consumers
still check permissions. Both generated browsers use the same generic
adapters and unchanged hosts.

| Check | Observed behavior |
| --- | --- |
| Pointer, 1000×660, 60 Hz, repeated passes | In Catalog and Archive, two clicks near the right edge of the same enabled row delivered one Select and one Activate. Duplicate labels on different keys, reordered rows and changed serials produced selection only. Disabled rows produced no row intent and Open stayed disabled. |
| Native Windows, Ocean, 640×480 | Clicking Block 1 on T-002 selected the second row. Double-clicking Transaction 1 opened T-001. Double-clicking PNG on the second Tile 1 opened A-002. Check marks and full-width highlights were visible. Intent counts come from the harness. |
| egui, 1000×660, 1200×1050 and 390×600 | Both definitions used 2, 12 and 100 rows, long keys, wrapping and unknown totals. End and Home reached the last and first row. Selection stayed on the original key. Resizing with A2 pending emitted no intents. Stale A1 error and success were rejected. |
| Ratatui, 80×24, 32×10 and 140×30 | The same page sizes included a disabled first key and a long final key with wide text. Enter on disabled emitted nothing. End selected the last key. The star, suffix and full-row reverse video survived resizing. Enter emitted the complete key and request. |

The existing fixed-page interface suffices for these tests. Desktop wraps and
scrolls within the page. Terminal keeps the selection visible and abbreviates
long cells. These are bounded page tests, not row virtualization benchmarks.
No new capacity signal or automatic fetch was added. Run the checks with
`cargo test --locked -p rustlibrary-corpus-ui --all-features --test results`.

## Record detail and navigation

Both corpus consumers opt into the [shared detail model](../../../crates/rustlibrary-ui/README.md#optional-record-detail).
Existing table literals need `detail: None` and exhaustive action matches
need Back and Follow. Back preserves the query, order, page and current key.
Following a relationship changes that key. Back then returns to the list at
the destination. Relationships are limited to enabled records on this page.
Cross-page lookup, history and authorization remain consumer responsibilities.

The [detail tests](../../../corpus/campaigns/unified-application-interface/tests/detail.rs)
exercise both the inspector and archive.

| Check | Observed result |
| --- | --- |
| Filtered, descending second page | Back restored the list snapshot. Stale requests, unknown or disabled targets and disappearing records could not reopen stale detail. |
| Plain automation | Scoped status messages retained revisions. Paired values preserved empty, unavailable and omitted states. The consumer supplied the assessment for equal titles with different keys. |
| Ratatui, 80×24 to 32×10 | The dedicated detail view stacked comparison values at narrow width. A reordered link could not activate a different key. Back restored row navigation. |
| egui, 1260×900 to 390×600 | Adjacent panes became a dedicated detail view. Back restored row focus. |
| Native Windows archive, Ocean, 640×480 | Double-click opened A-002. Back stayed visible while paging down. Following A-001 opened the other Tile 1. Escape restored focus on A-001. |

The native check prompted a final label change to show keys alongside the
comparison roles. Automated tests cover the updated fixture. Production
Kaseki integration remains untested.

```powershell
cargo test -p rustlibrary-corpus-ui --all-features --test detail --test results --test transfer
```
