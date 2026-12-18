# RL-KASEKI-001 · Shared inspection controls

| Field | Value |
| --- | --- |
| Status | Consumer review only (2026-12-17). Qualification criteria accepted. No integration authorized. |
| Authority | Consumer scope only. API design, implementation qualification, support and dependency admission remain open. |
| Requester | Kaseki engineering |
| Requested owner | RustLibrary unified application interface maintainers |
| Opened / last reviewed | 2026-12-17 |
| Evaluated revision | `c4b6faf22913b7691f15b11dcbdcc30b0d7a4e6d` |
| Consumer baseline | Kaseki `dc6f1d3df892458cded100499cb05ca688779152`, `corpus/campaigns/rustlibrary-inspector` |
| Consumer plan | Kaseki `docs/plans/investigation-workbench.md` · W03–W06 and W13 |

## Request

Let an external application describe a navigable record browser once.
Demonstrate the following contracts in the [existing campaign](../../../corpus/campaigns/unified-application-interface/).
Reuse existing facilities wherever they pass the controls. The names
below express roles, leaving concrete Rust API design to maintainers.

The [third consumer](../../notes/kaseki-inspector.md) used the generic
renderers successfully. The [current vocabulary](../../../corpus/campaigns/unified-application-interface/src/model.rs)
provides static IDs, editable text, toggles, lists, actions, a message,
progress and confirmation. Kaseki still drew evidence twice. A list of
seven samples produced nested scrolling. Five revisions pushed the
navigation heading offscreen. The desktop workaround recognizes the
consumer's sample and event IDs. Neither renderer should need those IDs.

## Requested contracts

| Ref | Input from consumer | Observable interaction and constraints |
| --- | --- | --- |
| W03 · Regions | Stable route, primary navigation, local controls, result/detail content, optional status | Route changes return typed intents. Keep primary navigation and local selection independent. Restore focus on return. Allow stacked terminal layouts. Hide unused progress. |
| W04 · Choice | Stable key, short label, selected key, enabled reason, local or navigation role | Select by key with pointer or keyboard. Fit small sets inline where practical. Provide a bounded fallback. No scroll region nested solely because a sixth item appeared. |
| W05 · Properties | Ordered named fields with display value, optional authorized exact value, unit, qualification and per-field copy permission | Wrap, inspect and select long values. Expose exact text through an explicit permitted action. A shortened display must disclose truncation. No clipboard dependency for terminal or automation. |
| W06 · Results | Ordered columns, owned runtime row keys, bounded page, request identity, context revision, query identity, sort, optional total, continuation and selection | Return select, activate, sort and page intents with context. Keep duplicate labels distinct. Support visible-column or record-detail fallback. Reordered or missing rows must never retarget selection. |
| W13 · Confirmation | Identified preview, subject, parent and material dependency revisions, effect summary, fields, confirm and cancel actions | Inspect all material fields before committing. Cancel on Escape. Return the bound decision once despite repeated render passes. Close stale previews when context changes. Restore focus. |

Static control IDs can coexist with dynamic record keys. Avoid requiring
consumers to leak allocated strings into static storage or supply every
record up front. Present values as data, including control characters.
Keep raw paths, file access, authorization, stale-parent checks and
actual effects with the calling application. A UI confirmation is an
intent. The application still decides whether it can commit.

## Required qualification runs

Use generated fixtures with no product dependency, original media or
database. Check backend actions as well as rendered output. Preserve a
direct typed command path for automation without desktop dependencies.

1. **Navigation.** Five sections, seven local samples numbered 0–6 and
   five revisions numbered 1–5. Choose sample 6, revision 1 and return.
   Sample 6 stays selected. Heading and primary navigation remain visible
   at 740×500, 1020×620 and 1260×620 desktop sizes. Check equivalent
   keyboard selection at 80×24, resize and return from a smaller terminal.
2. **Properties.** Show two 64-character identifiers differing only at
   the last character, a Unicode label, an empty value, an unavailable
   value and an omitted value. Verify exact retrieval of the permitted
   digest and refusal of a prohibited copy. No silent clipping.
3. **Results.** Page through 454 transactions and a separate synthetic
   catalog with duplicate names and duplicate payloads. Use runtime keys.
   Fetch only requested pages. Select a duplicate, sort, filter it out,
   then deliver an old page after switching contexts. Observe an explicit
   missing selection or retained valid identity. Never activate a neighbor.
4. **Confirmation.** Render the same long preview twice, change its
   parent before accepting and exercise cancellation. Count intents
   and mock effects separately. Expect no stale or cancelled effect,
   and one effect for one valid decision. Check full keyboard access.
5. **Transfer.** Swap the two consumer definitions without renderer edits.
   Compare selected keys, exact values, refusal reasons and intended
   actions across terminal, desktop and automation. Record harness,
   actual terminal and native-window results separately.

6. **W06 return to the same investigation.** Request A1, visit B,
   return to A and issue A2 with the same revision, query and cursor.
   Use distinct request identities across visits. Apply A2, then deliver
   A1 last with distinguishable rows. Repeat with a late error and with
   A2 still pending. A1 must never change rows, total, selection, focus,
   pagination, busy state or error. Separately inject the current request
   ID with an obsolete revision and require the same refusal.
7. **W05 disclosure.** Exercise shortcuts, text selection, context menus,
   accessibility, automation and direct commands wherever supported.
   Verify a permitted exact digest. For visible copy-disabled text refuse
   toolkit copy and prohibited exact-value actions on every route.
   Visible text remains readable. Copy restrictions offer no secrecy.
   Have the consumer withhold a synthetic secret before constructing the
   view. Check its absence from the model, rendered and accessible text,
   clipboard, diagnostics and automation responses, including direct
   retrieval by key. Record unsupported routes separately.
8. **W13 restored premise.** Open a preview, withdraw its premise and
   restore identical content under a new revision. Invalidate the preview.
   Attempt acceptance through the UI and submit the stale decision directly
   to the consumer. Require zero additional committed effects after restore,
   intact history and unchanged prior publication. Reverify, preview again
   and explicitly accept once. Expect one effect and no duplicate on retry.

## Mandatory transfer gate

Require zero consumer-specific renderer changes. After shared changes,
freeze the generic desktop and terminal renderers, hosts and automation
bridge. Run both generated consumers against that same build. Use one
shared presentation definition per consumer across modes. Inspect diffs
and dispatch paths for special cases keyed by consumer, record type or
control ID. Duplicating evidence layout or workflow in host wrappers fails
even when renderer diffs are empty. The earlier inspector demonstrated
integration but fails this gate.

Record revisions, fixture identities, delivered responses, view state,
intent and effect counts and limitations by backend. Report mock results
separately from Kaseki runtime validation. Consumer code owns disclosure,
revision checks, authorization and publication.

## Maintainer response

For each item return existing API plus test evidence, a bounded change
proposal, or a documented limitation. Start with W03–W05, follow with
W06 and W13. A paged table with explicit links can test hierarchy and
comparisons first. Domain-specific trees, graphs, binary viewers and
storage integration are outside this request. The consumer retains its
current terminal and synthetic viewer until the replacements qualify.
