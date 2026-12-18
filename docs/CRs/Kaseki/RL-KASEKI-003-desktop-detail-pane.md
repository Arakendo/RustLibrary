# RL-KASEKI-003 · Readable desktop detail pane with a fixed footer

| Field | Value |
| --- | --- |
| Status | Proposed for maintainer triage, 2026-12-17 |
| Requester | Kaseki engineering |
| Supplier | RustLibrary experimental egui renderer, `df5ad8dcd66b80e6eefa940b432ebd276dc0b93c` |
| Consumer | Kaseki `73c8ba75458e92b45828cf596670f3ff8e8dfb53`, `corpus/campaigns/rustlibrary-inspector` |
| Related | [RL-KASEKI-002](RL-KASEKI-002-responsive-results-and-focus.md) |

## Operator request

Give the record detail a clear boundary, a consistent left edge and a
predictable way back to results. Long unbroken values currently make short
labels hard to read. The full-width Back button above the record is the most
prominent item in the pane.

## Reproduce with the synthetic workbench

From the Kaseki root run the following with the development cache available.

~~~powershell
cargo run --frozen --manifest-path corpus/campaigns/rustlibrary-inspector/Cargo.toml --features desktop -- workbench desktop
~~~

Use the default 1180 by 760 window and 12 rows per page. The two operator
screenshots show these cases.

1. Open Purchase history, revision r1. The short record has ample spare
   space. The Event SHA-256 label spreads individual letters across the
   pane above the digest. Back sits above the heading.
2. Open Track archive, member 0. Scroll down to Related. Occurrence and
   the stored, expanded and disc SHA-256 labels exhibit the same spacing.
   Some digests wrap with only one or two characters on the last line.

The [egui renderer](../../../crates/rustlibrary-ui-egui/src/lib.rs) uses
columns in `results_table` and renders each status as one label in
`detail_pane`. Check inherited justification when the next word cannot fit.
This is a suspected cause. The observations come from screenshots.

## Requested behavior

- Enclose the heading, summary, fields, comparisons, related links and
  footer in one padded frame. Align it with the neighboring results region.
  Let the record heading lead the eye.
- Left-align wrapped text with natural character and word spacing. Keep
  scope and revision attached to each value. A long identifier can start
  on its own line and wrap in a monospaced face. Preserve every character,
  in order, without introducing spaces into the value or enabling copying.
- Place a compact Back button at the lower left inside the frame, separated
  from the body by a divider. Reserve footer space. Scroll the body alone
  so Back stays reachable even on a long record.

## Acceptance checks

| Case | Expected result |
| --- | --- |
| Short revision | Normal label spacing, consistent inset and footer at the bottom even with spare height. |
| Long archive member | All 64 characters of each digest remain readable. First and last lines and Related are reachable without overlap, lateral overflow or footer movement. |
| Purchase comparison | Baseline and proposed values retain their labels and changed or unchanged assessments. Long values wrap within their own column. |
| Resize across the 960-point available-width breakpoint | Split and dedicated layouts keep the selected identity, readable text and a reachable footer. Repeat at the consumer minimum of 520 by 420. |
| Keyboard and pointer | Visible focus on opening, Page Up/Down scroll the detail, Tab reaches enabled links, and following a link shows the correct record. Back and Escape each return once to the selected row with filter, order and page intact. |

Please exercise a generic short record and a long unbroken value in the
renderer regression suite. Check actual glyph spacing and footer geometry
before and after scrolling. String equality alone misses the spacing defect.
Kaseki can replay the two operator cases after supplier qualification.

Keep this a generic desktop presentation change. No consumer-specific
field names, record semantics, new disclosure permissions, terminal changes
or headless output changes are requested.
