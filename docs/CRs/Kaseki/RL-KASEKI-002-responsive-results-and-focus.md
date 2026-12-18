# RL-KASEKI-002 · Responsive results and visible keyboard focus

| Field | Value |
| --- | --- |
| Status | Proposed for maintainer triage, 2026-12-17 |
| Requester | Kaseki engineering |
| Supplier | RustLibrary experimental UI, `6387bc1b4a9b79e9856f27895fa7095d20699961` |
| Consumer | Kaseki `6ccfd53878d7b6a3e3bc2e2becc6b2a1aa88a85b`, `corpus/campaigns/rustlibrary-inspector` |
| Related | [RL-KASEKI-001](RL-KASEKI-001-shared-inspection-controls.md), especially W03–W06 |

## First priority — prevent focus on hidden controls

A synthetic combined [Inspection](../../../crates/rustlibrary-ui/src/model.rs)
exposes a keyboard action for a property absent from the terminal buffer.
Kaseki currently switches between list and detail and avoids this combination.
Please define the supported composition and ensure focus follows visibility
before consumers start presenting both together.

Reproduce with the generic [terminal adapter](../../../crates/rustlibrary-ui-ratatui/src/lib.rs)
and a Ratatui TestBackend at 80 by 24. Use a fresh adapter per case.

1. Use a fill-width view with one enabled primary choice, no local choices,
   action or preview. Add a results table with two columns, keys key00 and
   key01, a second cell containing data, key00 selected, one All filter,
   no sources, no next page and a known total of two.
2. Also supply one property with ID detail, label Detail, text SENTINEL,
   inspection enabled and copying disabled. Render, press Tab, render,
   press Tab, render. Inspect the buffer, focused ID and Enter intent.
3. Repeat with twelve rows and a limit of twelve. Then remove the table
   and render the same property as a positive control.

Both sizes produced focus on detail and `Inspect("detail")` while SENTINEL
was absent. Removing results made SENTINEL visible. In the pinned adapter
`page_focus` includes properties and the action while `draw_page` returns
after drawing results. Check actions separately, especially consequential
ones. The probe exercised only a read-only property.

Pass if the user can see the focused target before interaction or the
hidden target is excluded from focus and activation. A documented mutually
exclusive layout is acceptable. Cover Tab, reverse traversal, arrows,
Enter, copy, resizing and switching away and back. Preserve an accessible
route to details. Never direct a key to a hidden or replaced target.

## Results improvements

Kaseki deliberately requests two rows to exercise paging. It can request
larger fixed pages already. In an isolated Windows probe, all twelve short
rows appeared in the terminal buffer. On the third idle frame, the
[egui adapter](../../../crates/rustlibrary-ui-egui/src/lib.rs) emitted seven
key labels at 1000 by 660 points and twelve at 1200 by 1050. The property
text was absent from those initial frames. This measures emitted text shapes
only. Desktop scrolling, accessibility and native windows were untested.

| Priority | Requested behavior | Qualification |
| --- | --- | --- |
| High | Make selection clear across the row. Distribute spare width among columns. | Try duplicate labels, long identifiers, narrow and wide windows. Keep key and non-color selection cue visible. Avoid activating the wrong row after sort or resize. |
| High | Offer pointer double-click alongside existing Open and Enter. | A single click selects. A double-click on one stable row emits exactly one activation. Test repeated render passes, changed requests, disabled rows and clicks spanning two keys. Preserve keyboard parity. |
| Medium | Expose usable viewport capacity or demonstrate bounded scrolling without a new API. | Test 2, 12 and 100 rows, wrapped cells, unknown totals and resize while awaiting a reply. Keep selection by key, avoid fetch loops and reject late responses after A → B → A. The consumer owns fetch bounds and request identity. Headless callers specify deterministic limits. |
| Optional | Offer adjacent results and detail on wide screens. | Collapse to an explicit detail route on narrow displays. Back restores query, page, key and focus. Clear stale detail if the selected record disappears. |

## Follow-on controls for separate estimation

- **Comparison.** Demonstrate two labeled values per field with consumer-supplied
  changed, unchanged or unknown text. Align columns when wide and stack pairs
  when narrow. Show differences without relying on color. Distinguish empty,
  unavailable and omitted values. Test equal display text with different
  identities. The consumer computes differences.
- **Status.** Accept descriptive text, scope and revision with optional
  emphasis. Keep multiple qualifications readable without color and in
  automation. Applications define the vocabulary and meaning.
- **Relationships.** First demonstrate existing keyed activation and Back.
  If insufficient, support an opaque target on a property with an unavailable
  reason. Test duplicate labels and a stale target. The consumer resolves
  identity, authorization and revision. Never execute arbitrary commands or URLs.

Please triage the focus issue independently of layout enhancements. Reuse
existing primitives where they pass. Qualify with two generated definitions,
unchanged generic hosts and renderers, recording dimensions, input events,
focus, visible values and emitted intents. Keep storage, application rules,
evidence judgments and permissions outside RustLibrary. This request grants
no integration, release or trusted dependency approval.
