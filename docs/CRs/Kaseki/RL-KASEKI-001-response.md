# Maintainer review of RL-KASEKI-001

Reviewed 2026-12-17 against RustLibrary `c4b6faf22913b7691f15b11dcbdcc30b0d7a4e6d`.
All five controls are available through [experimental path crates](../../../crates/rustlibrary-ui/README.md).
The generated fixtures passed the corpus transfer gate on Windows.
The [consumer request](RL-KASEKI-001-shared-inspection-controls.md) defines the
acceptance runs. Kaseki retains its existing viewers and owns integration decisions.

The [inspector notes](../../notes/kaseki-inspector.md) report 15 matching JSON
selections at Kaseki `1987e67a`. The request names a later baseline, `dc6f1d3d`.
Keep those revisions distinct. The earlier experiment demonstrates reuse of
input controls. Its two evidence layouts and ID-specific workaround fail the
transfer gate. The hidden process observation still needs an isolated reproduction.

## Qualification status as of 2026-12-17

The [campaign evidence](../../../corpus/campaigns/unified-application-interface/evidence-2026-12-17.md)
records generated inputs, backend observations and limitations. A corpus pass
applies to the synthetic scenario only. Product integration remains separate.

Both generated consumers passed [manual inspection](../../../corpus/campaigns/unified-application-interface/evidence-2026-12-17.md#manual-inspection).
The [paired run](../../../corpus/campaigns/unified-application-interface/evidence-2026-12-17.md#extracted-crates-and-paired-windows-run) records executable hashes and backend observations.

| Run | Status | Evidence or remaining work |
| --- | --- | --- |
| 1 · W03/W04 navigation | Corpus pass | Sample 6 and revision 1 survive return, keyboard and pointer input, and desktop and terminal resizing. |
| 2 · W05 properties | Corpus pass | Both digest suffixes, Unicode, value states, exact retrieval and refusal are covered. See run 7 for disclosure. |
| 3 · W06 results | Corpus pass | 454 keys over 57 pages, duplicate catalog entries, filtering, sorting and off-page selection. Late delivery is injected in run 6. |
| 4 · W13 confirmation | Corpus pass | Repeated passes, keyboard review, changed parent, cancellation and one valid mock effect. |
| 5 · Transfer | Corpus pass | Same binaries for both definitions in Windows desktop, PTY and automation. Both input harnesses agree. |
| 6 · W06 late responses | Corpus pass | Stale success and error preserve table and focus in both renderers while A2 is pending and after selection. |
| 7 · W05 disclosure | Corpus pass | Windows accessibility tree, clipboard round trip, context menu and shortcut checks supplement injected tests. Screen-reader speech remains untested. |
| 8 · W13 restored premise | Corpus pass | UI invalidation and direct replay checks preserve mock history. A fresh decision adds one effect and retry adds none. |

## Original proposal — navigation and inspection

Start in the [UI campaign](../../../corpus/campaigns/unified-application-interface/).
Use the same generated record browser to exercise W03–W05 together. Its success
criterion is that both hosts can lose their bespoke evidence drawing code.

### W03 — Regions

The [view model](../../../crates/rustlibrary-ui/src/model.rs)
offers a flat form. The desktop test `docked_actions_stay_visible_and_resize_preserves_editing`
covers footer docking. The terminal preserves surviving control IDs on reorder.
Neither proves route restoration. The terminal currently allocates three footer
rows and displays idle progress even when the model supplies none.

Propose a page with heading, primary navigation, local controls, content and
optional status. Keep existing forms usable. Pin heading and navigation, let
content scroll, and allocate progress space only when present. Stack regions
on short terminals. A typed navigation intent changes the route independently
of local choice. Restore focus by route and control key, falling back to the
first enabled control on that route if the target disappeared. Never change
the selected record as a side effect of focus recovery.

### W04 — Choice

The desktop test `list_clicks_keep_identity_across_item_reordering` covers
static item identity. The [desktop adapter](../../../crates/rustlibrary-ui-egui/src/lib.rs)
creates a nested scroll area above five entries. Raising the threshold would
leave the same problem at a different size.

Propose a keyed choice with a navigation or local role and an optional
disabled reason per item. Measure available space for an inline group.
When it cannot fit, show a compact current choice and bounded picker.
Use the same keyed selection rules for pointer, arrows and direct commands.
Show why disabled options are unavailable and reject their activation.

Run request 1 with five routes, samples 0–6 and revisions 1–5. Select sample 6,
visit revision 1 and return. Assert both independent selections, restored focus
and visible heading/navigation at 740×500, 1020×620 and 1260×620. Repeat at
80×24, shrink and restore. Check actual bounds and scrolling as well as intents.

### W05 — Properties

Editable text and the status string lack a read-only field contract. Propose
ordered fields with a key, label, display state, unit, qualification, truncation
indicator and independent permissions for exact inspection and copying.
Distinguish empty, unavailable and omitted. Wrap long identifiers with a
keyboard-accessible detail view. Render control characters as visible data.

The consumer must withhold secrets before view construction. Resolve authorized
exact values on demand by key against current context. Use the same policy for
direct commands and UI actions. A denied request returns a reason without the
value. Copy-disabled visible text stays readable. Disable implicit copy paths
where the toolkit controls them and record external terminal selection separately.
Terminal and automation must work without clipboard access.

For runs 2 and 7 compare the final characters of both 64-character digests,
Unicode and all absence states. Check shortcuts, selection, menus, accessibility,
clipboard, diagnostics and direct responses for prohibited disclosure. Mark
unsupported routes explicitly. A visible value cannot be kept secret by disabling copy.

## Follow-up contracts

### W06 — Paged results

Static list IDs and the project's operation counter offer partial precedents.
Neither represents a result page. Keep static control IDs and use owned runtime
row keys. Supply ordered columns and only the requested page, with optional
total, continuation and explicit selection. Fall back to record details when
columns cannot fit. Select, activate, sort and page intents carry their source
context. Resolve by key and report missing selection without choosing a neighbor.

For runs 3 and 6 issue a fresh request identity for every fetch across visits.
Match identity, context, revision, query, sort and cursor before applying either
success or error. Reject stale responses before changing any state, including
busy, focus and pagination. Use 454 transactions and a second catalog with
duplicate labels and payloads. Record page fetches. Exercise sort, filter,
A1 → B → A2, late success and error both during and after A2, and a current
request ID carrying an obsolete revision. Compare complete before/after state.

### W13 — Bound confirmation

The existing `Confirm(bool)` and frame batching cover simple dialogs and
repeated passes. They cannot identify the premise being accepted. Propose a
single-use preview identity bound to subject, parent and material revisions,
effect summary and inspectable fields. Allow keyboard inspection of every
field, Escape dismissal and focus restoration. Invalidate on premise change.
The application rechecks authorization and revisions and consumes the decision
once before publishing. Identical restored content requires a fresh preview.

For runs 4 and 8 count intents separately from mock commits. Repeat rendering,
cancel, change parent, withdraw and restore the premise, then inject an old
acceptance directly. Prior publication and history must survive unchanged.
Reverify and explicitly accept once. A retry must add no effect.

## Transfer and evidence

For run 5 use two generated definitions, a transaction browser and a catalog
browser. Both must exercise the same inspection path. Give each one definition
and a typed command handler. Freeze the renderers, hosts and automation bridge
at one revision before swapping definitions. Inspect dispatch and diffs for
consumer, record-type and control-ID branches. Hosts must delegate layout and
workflow. Keep headless commands free of renderer dependencies.

Record build and fixture identities, inputs, delivered responses, selected keys,
focus, exact-value results, refusals, actions and effect counts. Compare harness,
PTY, native window and automation separately. Record unsupported checks and
keep mock evidence separate from product validation.

The initial Rust 1.85 all-feature corpus baseline passed 59 tests before
the eight qualification scenarios were added. See the status table above.

## Implementation update

Use [rustlibrary-ui](../../../crates/rustlibrary-ui/README.md) for W03–W05,
W06 and W13. Add [egui](../../../crates/rustlibrary-ui-egui/README.md) or
[Ratatui](../../../crates/rustlibrary-ui-ratatui/README.md) for interactive
input. The [decision record](../../adr/ADR-0003-experimental-ui-crates.md)
describes the boundaries. Stable API support, production validation and
replacement of Kaseki viewers remain separate decisions.
