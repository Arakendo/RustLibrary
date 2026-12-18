# Unified Rust Application Interface: Desktop, Interactive Terminal, And Automation

| Field | Value |
| --- | --- |
| Status | Draft proposal; Slice 0 corpus prototype active, backend acceptance pending |
| Authority | Actionable intent, not an accepted architecture |
| Owner | RustLibrary maintainers |
| Created | 2026-12-08 |
| Last updated | 2026-12-17 |
| Target milestone | One corpus application, one interface definition, terminal and desktop execution |

## Problem And Evidence

The [Kaseki inspector notes](../notes/kaseki-inspector.md) show where a third
consumer duplicated evidence layout. The [maintainer review](../CRs/Kaseki/RL-KASEKI-001-response.md)
proposes shared regions, choices and properties first, followed by paged results
and bound confirmations. The eight generated corpus runs passed. Product integration remains open.

Build a reusable Rust application-interface library/service where developers define
an interface once and run it either in a terminal or in desktop GUI windows.
Both presentations should feel like the same application: the same screens,
fields, labels, actions, navigation, validation, progress, and results.

The user should not need to learn two unrelated workflows, and developers should
not maintain separate terminal and desktop application implementations.

A third, noninteractive command-line entry point can execute the same application
commands for scripting. It shares behavior and validation, although a batch command
does not render a screen. Distinguish this from the interactive terminal UI.

"More or less identical" means semantic and workflow parity with a recognizable
shared structure. Character-cell terminals and graphical windows cannot promise
pixel-identical geometry, typography, images, mouse behavior, or platform dialogs.
Those differences belong in renderer adapters with explicit fallbacks.

The installer and licensing tools are potential future consumers. Initial work
must use a corpus-owned demonstration application, with no production RustEditor
integration or changes to its current UI system.

## Goals

- Define application commands, state, screens, bindings, labels, validation, and
  navigation once.
- Render that definition into both an interactive TUI and an actual desktop GUI
  window without moving domain logic into either renderer.
- Preserve action availability, validation, confirmation, cancellation, and results
  across both interactive presentations.
- Offer explicit interactive-terminal, desktop, and automation execution modes; provide a
  documented auto-selection policy only after explicit modes work.
- Support keyboard-first operation, predictable focus, accessibility semantics,
  localization, resizing, and responsive layout.
- Represent long-running work, progress, errors, and cancellation in shared state.
- Expose independently useful crates with optional backend dependencies.
- Make parity executable through a shared scenario runner and renderer-specific
  input/output evidence, not an unsupported visual resemblance claim.

## Non-Goals

- Pixel-for-pixel duplication between text and graphical displays.
- A browser renderer, remote rendering protocol, or distributed UI daemon in the MVP.
- A complete replacement for every terminal/desktop widget framework.
- Translating arbitrary existing native widgets into terminal widgets automatically.
- Video, canvas drawing, rich document editing, drag-and-drop-only workflows, or
  high-fidelity charts in the first common widget set.
- A separate desktop screen definition that only happens to use the same backend.
- Production RustEditor migration or real installer/license-server administration.
- Treating disabled/hidden controls as authentication or authorization.

## Product Shape And Execution Modes

The initial "service" should be an application-owned in-process runtime with a
library API. It manages interface state, dispatch, effects, and renderer sessions.
A host executable selects the presentation.

The first desktop candidate is egui hosted by eframe. Both interactive adapters
consume ordinary typed Rust views and return semantic intents in-process.
This replaces the earlier Tauri + TypeScript first-prototype direction, reducing
the number of integration boundaries needed to prove the shared interface.
Tauri remains a possible later adapter, not an implementation prerequisite.

A remote GUI service remains deferred. It would introduce transport, identity,
authorization, session ownership, versioning, and recovery requirements beyond
this application-owned runtime.

| Mode | Presentation | Shared behavior |
| --- | --- | --- |
| Interactive terminal | Ratatui character-cell TUI in local consoles or SSH, with keyboard navigation and optional mouse | Same screen tree, fields, commands, errors, and workflows |
| Desktop | Proposed egui interface hosted in an eframe desktop window; custom-drawn controls rather than native platform widgets | Same interface definition with graphical widgets and platform integration |
| Automation CLI | Explicit subcommands/options and structured results; no UI event loop | Same typed commands, validation, authorization boundary, and operation outcomes |

Proposed launch examples, not existing commands:

    demo --ui terminal
    demo --ui desktop
    demo --ui auto
    demo validate --project example --output json

Expose CLI names/argument metadata alongside application commands where useful,
but do not generate shell flags by scraping visible labels or simulating button
clicks. Localization must not change script-facing command identifiers.

Auto mode must document terminal/display detection and ambiguity. If the requested
backend cannot start, report that outcome; do not silently switch execution mode
or perform actions in a different context. Piped/automation execution must not
unexpectedly enter raw-terminal mode or open a desktop window.

### Proposed Backend Setup

- **Interactive terminal:** Ratatui is the first candidate. The adapter owns input
  decoding, focus, editing, event-loop integration, and terminal restoration.
- **Desktop:** prototype egui + eframe through a reusable Rust adapter. Prove forms,
  layout, text editing, keyboard navigation, accessibility, and graphics deployment.
- **Automation:** invoke the shared validated commands directly and return stable
  results, exit codes, and structured output. No terminal renderer, WebView, or
  simulated button presses are required.
- **Shared Rust core:** owns the interface definition, authoritative state,
  validation, navigation, command availability, and domain effects.

Use Desktop, Interactive Terminal, and Automation as the product mode names.
"Headless" is ambiguous: SSH has no desktop but can provide an interactive terminal;
unattended automation needs neither desktop nor terminal interaction.
Renderer-free runtime tests and Ratatui test-backend rendering are testing techniques,
not extra user execution modes.

```mermaid
flowchart TD
    Definition["Shared Rust interface definition"] --> Runtime["Rust application runtime"]
    Runtime <--> Terminal["Ratatui adapter"]
    Runtime <--> Desktop["egui adapter in eframe window"]
    Runtime <--> Automation["Automation CLI adapter"]
```

These are initial spike candidates, not accepted backend/platform commitments.
Applications define screens once through the shared model, not through consumer-owned
egui or Ratatui calls. Similar state-driven rendering styles make the pairing worth
testing; they do not prove equivalent input, accessibility, or lifecycle behavior.
Do not expand the initial experiment into several complete desktop adapters.

### Packaging And Deployment

One application definition does not require one universal executable. Evaluate
a desktop-enabled build, a lightweight terminal/automation build, or separate
mode-specific binaries sharing the same application crate. A combined executable
is optional where its dependency footprint and deployment environment permit it.

Verify that terminal/automation builds compile without desktop graphics dependencies
and run without a desktop session. The initial desktop build requires no JavaScript
toolchain or WebView, but still has windowing, graphics, font, and platform dependencies.
Test offline startup and unavailable graphics/display conditions on clean targets.
If desktop startup fails, report the failure and any separately available explicit
terminal/automation invocation; do not silently switch modes, replay commands, or
assume another binary is installed. Record which artifacts support which modes.

## Define Once: Shared Application Contract

Prefer a typed Rust builder/model as the initial authoring source, with ordinary
typed view nodes and semantic events shared by both Rust adapters. Keep egui and
Ratatui types out of this public contract. Serialization, generated TypeScript
types, and transport protocols are deferred until an actual adapter requires them.
Do not constrain the initial model to JSON or introduce a layout language merely
to preserve the possibility of a future WebView renderer.

The shared definition should own:

- Stable screen, element, field, command, route, and message identifiers.
- A view tree built from application state, with explicit data bindings.
- Command argument types and common validation rules.
- Labels, help text, accessibility names, tooltips/help alternatives, and locale keys.
- Visibility and enabled predicates, plus explanations for unavailable actions.
- Navigation transitions, modal state, selected items, and unsaved-change policy.
- Layout intent, grouping, ordering, minimum requirements, and responsive fallbacks.
- Shared semantic events such as Activate, EditValue, Select, Submit, Cancel,
  Navigate, and Confirm.
- Long-running operation state, progress, retry availability, and final outcomes.

Renderers translate platform input into semantic events and translate the shared
view into presentation. They must not independently decide business rules, compute
entitlements, perform file writes, or bypass shared command validation.

Stable identities must survive view recomputation, list sorting, and dynamic
insertion. Focus and editing state must not jump to a different record because
an item moved in an array.

## Ownership And Boundaries

Names are speculative and describe responsibilities, not a commitment to create
every crate immediately.

| Candidate crate/component | Owns | Must not own |
| --- | --- | --- |
| rustlibrary-ui-model | Semantic view nodes, stable IDs, fields, commands, layout intent, capability requirements | Terminal APIs, window handles, domain services |
| rustlibrary-ui-runtime | State transitions, command dispatch, validation timing, navigation, effect scheduling | A second copy of application business logic |
| rustlibrary-ui-tui | Ratatui rendering, key decoding, text-cell layout, focus presentation, terminal cleanup | Feature policy or independent screens |
| rustlibrary-ui-desktop | egui component mapping, eframe host integration, stable widget identity, window lifecycle, accessibility mapping | Domain validation or direct privileged mutations |
| rustlibrary-ui-cli | Explicit command-line mapping, structured output, automation invocation | Simulated UI interactions or alternate command semantics |
| rustlibrary-ui-test-support | Semantic action driver, normalized view snapshots, renderer probes, deterministic effect harness | Production automation access enabled by default |
| Application host | Chooses renderer, supplies domain services, owns startup/shutdown and policy | Duplicated TUI/GUI workflows |
| Platform services | Clipboard, file selection, opening URLs, credential prompts through scoped requests | Arbitrary OS access granted to view descriptions |

Allowed direction: host -> shared runtime/model -> domain command/effect interfaces;
renderers depend on the model/runtime boundary, not on each other. Keep desktop
frameworks and terminal backends out of the domain and automation dependency closure.

The domain command handler remains the authoritative behavior boundary. CLI and
UI adapters invoke it through the same validated path. Sensitive actions still
require domain-level authorization even if the corresponding button is disabled.

### Candidate Shared Prerequisites

- Existing text-codec and text-position utilities where a renderer genuinely
  needs them; do not assume the resource store is an application state framework.
- Injectable clocks/executors for asynchronous UI tests.
- Redacted structured errors and operation IDs for user-safe diagnostics.
- A localization/message-resolution boundary.
- A theme/token model for semantic colors, emphasis, spacing, and density.
- Domain-specific services supplied by consumers, such as configuration or resource
  operations, without making the UI library depend on licensing or installation.
- Selected mature TUI and desktop rendering backends rather than rewriting native
  event loops, font shaping, or terminal escape handling.

Backend selection should evaluate current maintenance, license, accessibility,
platform support, MSRV, event-loop compatibility, deployment footprint, and test
automation. Ratatui and egui + eframe are the first spike candidates; final backend
acceptance requires evidence and an ADR. Keep desktop/graphics dependencies out of
terminal and automation builds. Check compatible egui, eframe, and egui_kittest
versions against workspace MSRV and CI before selecting dependencies; do not silently
raise the toolkit's compiler floor.

### Desktop Adapter And Event Boundary

- Walk the shared typed view and collect semantic intents. Rendering must never
  directly execute domain effects or mutate authoritative domain state.
- Derive stable egui widget IDs from semantic identity and scope, not list position,
  labels, or frame order. Preserve editing/focus when records reorder or views rebuild.
- Keep cursor, selection, scrolling, and egui presentation memory adapter-local.
  Reconcile temporary editing buffers with shared drafts without rebuilding them
  from stale domain values on every frame.
- Define an explicit event-consumption boundary across egui passes and frames.
  Repeated layout/render passes must not dispatch duplicate commands or effects.
  Preserve distinct genuine activations; do not deduplicate solely by command ID.
- Drain intents through runtime validation and authorization; drawing a disabled
  button is not an authorization check. Apply asynchronous results through the
  runtime and request repaint without blocking the UI thread.
- Verify focus, keyboard navigation, IME, Unicode/font coverage, scaling, and
  accessibility on actual target platforms. AccessKit-based evidence is useful
  but not a blanket screen-reader compatibility guarantee.
- Keep diagnostic inspection/automation interfaces test-only or disabled by default.

### Deferred WebView Adapter

Tauri + TypeScript remains a possible later renderer if concrete consumers need
HTML/CSS layout or other web presentation capabilities. It would require a bounded
serialized view/event contract, generated TypeScript types, validated scoped IPC,
edit acknowledgment ordering, reload/resync without effect replay, and explicit
WebView deployment requirements. None is an MVP completion criterion. A future
browser/Wasm target also requires its own platform-service and deployment evidence;
egui web support alone does not make a system utility browser-compatible.

## Common Widgets And Layout Semantics

Start with a deliberately small shared vocabulary:

| Shared element | Terminal representation | Desktop representation | Parity requirement |
| --- | --- | --- | --- |
| Text/help/status | Styled or plain text | Label/help/status widget | Same information; no color-only meaning |
| Action | Focusable action/button or menu item | Button/menu item | Same command, availability, and confirmation |
| Text/password field | Line editor with explicit concealment policy | Text/password input | Same value and validation; no secrets in traces |
| Checkbox/choice | Toggle/radio-like selection | Checkbox/radio/dropdown | Same choices and selected value |
| List/table | Scrollable rows, keyboard selection | List/table widget | Same data, stable row identity, sort/filter semantics |
| Form/group | Ordered labeled fields and sections | Form/group containers | Same required fields, errors, and submit behavior |
| Tabs/navigation | Tabs, menu, or screen selector | Tabs/navigation pane | Same routes and reachable workflows |
| Modal/confirmation | Overlay or dedicated modal screen | Dialog | Same decision, cancellation, and focus return |
| Progress/log | Progress text/bar and scrollback region | Progress indicator/log panel | Same operation state and bounded log content |

### Container Anchors And Docking Experiment

Investigate parent-relative start/end/center/stretch alignment and min/preferred/max
sizes, inspired by WinForms anchors. Prefer a small header/body/footer vocabulary
over arbitrary absolute coordinates or overlapping edge anchors. First candidate:
docked heading, fill/scroll body, and docked actions/status with wrapping. Preserve
semantic ordering, stable IDs, and keyboard traversal. Terminal may stack regions
and use cell constraints; very short views need an explicit reachable fallback.

Validate resize, localization expansion, focus scrolling, footer wrapping, and modal
bounds before extracting this as a shared contract. Scrollbars reserve their own
gutter inside the preferred viewport width. The desktop now uses solid scrollbars and an initial dock_actions preference:
heading and trailing actions/status remain fixed when enough body space is available;
otherwise the whole page scrolls. General per-widget anchor flags remain deferred.
See the [style guide](../ui-style-guide.md#anchoring-and-docking-initial-experiment).

### Direction-Aware Anchors (Planned; Not Implemented)

Add a proposed boolean mirror_in_rtl for physical horizontal anchors, defaulting
to false. Existing physical positioning must remain unchanged unless explicitly
opted into mirroring. Prefer logical Start/End anchors for direction-aware forms.
The names below describe intended semantics, not a finalized public Rust API.

| Anchor | Resolved LTR placement | Resolved RTL placement |
| --- | --- | --- |
| Logical Start | Left | Right |
| Logical End | Right | Left |
| Physical Left, mirror_in_rtl = false | Left | Left |
| Physical Right, mirror_in_rtl = false | Right | Right |
| Physical Left, mirror_in_rtl = true | Left | Right |
| Physical Right, mirror_in_rtl = true | Right | Left |
| Top, Bottom, Center | Unchanged | Unchanged |
| Stretch between both horizontal edges | Both edges | Both edges |

Direction resolves per container: Inherit, LTR, or RTL. Inherit uses the parent's
resolved direction; the application root uses an explicit override or its locale's
layout direction, falling back to LTR when unavailable. Do not infer direction from
the current field value. A child container can override its parent's direction.

Resolve logical Start/End exactly once. The physical-anchor mirroring flag does not
apply to logical anchors, preventing a second flip. Mirroring swaps the physical
left/right anchor bindings and their associated offsets/margins without changing
vertical placement. Both-edge stretching retains its mode, but swaps asymmetric
left/right offsets when opted in. Unrelated container padding is not implicitly
mirrored; resolve its own logical/physical edge policy separately. Decide how to
reject conflicting logical and physical bindings before finalizing the API.

Keep anchor resolution in the shared layout semantics and map the resulting edges
to desktop points or terminal cells. Layout direction changes must preserve control
IDs, drafts, selections, focused control identity, operation ownership, and commands.
Mirroring placement does not itself reverse control order or keyboard traversal.

This is placement only. Bidi text, script shaping, text alignment, icon mirroring,
scrollbar-side policy, and navigation/traversal need separate decisions and evidence.
Do not automatically mirror logos, media controls, or directional symbols through
this anchor flag. RTL anchor support alone is not Arabic/Hebrew language acceptance.

#### Deferred Implementation And Test Work

- [ ] Define logical versus physical anchor types and mirror_in_rtl = false defaults;
  verify omitted configuration preserves existing layout behavior.
- [ ] Implement inherited/container direction resolution and nested LTR/RTL overrides.
- [ ] Verify every matrix row in both directions, including logical anchors with the
  flag set (no double mirroring), asymmetric margins, centered elements, and stretch.
- [ ] Specify diagnostics for conflicting logical/physical bindings and invalid offsets.
- [ ] Add a shared-definition specimen with paired LTR/RTL panels and mixed-direction
  descendants; compare normalized placement in desktop and terminal adapters.
- [ ] Switch direction at runtime while typing, selecting, confirming, and running
  mock work; preserve focus identity, cursor/draft, operation IDs, and final effects.
- [ ] Exercise resize, narrow/short fallback, action wrapping, docked regions,
  long translations, and scroll-to-focused-control with mirroring enabled/disabled.
- [ ] Record real-window/PTY observations separately from geometry/unit tests; keep
  text shaping, bidi, screen-reader, icon, and traversal acceptance explicitly separate.

### Semantic Requirements Versus Presentation Hints

Represent mandatory behavior separately from negotiable rendering preferences.

| Semantic requirement | Presentation hint |
| --- | --- |
| A field is required and validated | Prefer a wider input |
| An action is unavailable, with an explanation | Use subdued styling |
| An action is destructive | Use warning emphasis |
| A confirmation decision is mandatory | Prefer a modal dialog |
| Fields form a related group | Prefer horizontal arrangement |
| Operation status must be communicated | Prefer a progress bar |

Adapters may adapt or ignore hints to fit their capabilities and available space,
but must preserve requirements, information, and reachable actions. Destructive
classification and confirmation policy are separate explicit semantics: warning
color alone does not establish either. Rust enforces required confirmation before
dispatching an effect regardless of which presentation collected the decision.
A dedicated terminal confirmation screen and a desktop dialog may fulfill the
same requirement.

Begin with simple grouping and sizing hints. Defer a general constraint layout
engine until concrete consumers demonstrate that these primitives are insufficient.
Corpus checks must vary hints and viewport size while keeping behavior unchanged.

Define layout intent in shared terms: horizontal/vertical groups, grid-like forms,
preferred/minimum extents, growth, scrolling, and responsive breakpoints.
Do not store GUI pixel coordinates as the application's only layout model.

Specify how narrow terminals and small windows collapse groups, how labels wrap,
and how large tables scroll. Test Unicode display width, combining sequences,
wide characters, emoji, and varying terminal capabilities. Display-cell width,
Unicode scalar offsets, UTF-8 bytes, and UTF-16 positions are different concepts.

Platform dialogs must have semantic fallbacks: a GUI file picker and TUI path
entry/browser both fulfill a SelectPath request. Errors and selected values
return through the same result contract. Clipboard and mouse conveniences must
not be the only way to complete a required task.

A future desktop-only rich widget must declare a capability requirement and a
useful terminal fallback, or explicitly exclude that screen from parity. Silently
omitting a required control is not acceptable.

## State, Commands, And Effects

Distinguish domain state (documents/configuration), workflow state (route and pending
confirmation), interaction state (draft fields, dirty flags, validation), and
presentation state (cursor, hover, scroll, window geometry). Shared state owns
behavior; adapters own platform presentation details and transient composition
with explicit commit boundaries.

Use one explicit application state and a reproducible transition boundary:
semantic event -> validated command/transition -> new state plus requested effects.
This is a proposed model, not a decision to require a particular architecture
framework or programming pattern.

Keep short-lived input composition and renderer handles local where appropriate,
while committing field values, selection, validation outcomes, and navigation to
shared state at defined points. Specify validation timing so one renderer does not
submit an invalid value the other refuses.

Effects represent domain operations, not arbitrary callbacks hidden inside
widgets. Record operation IDs, pending/running/completed/failed/cancelled states,
progress, and whether cancellation is still meaningful. The runtime must handle:

- Duplicate activation or submit while work is already pending.
- Late results after navigation, cancellation, or a newer request.
- Progress arriving out of order.
- Operation failure without discarding the user's current inputs.
- Shutdown with unsaved data or active operations.
- Cancellation that cannot undo already committed external changes.

Never block the UI thread/event loop on long-running domain work. Bound queued
events and logs; coalesce redraw/progress events where safe without dropping
meaningful state transitions. Event-loop/thread integration must be proven with
the selected backends, not assumed portable.

### Draft Synchronization And Concurrent Updates

A global snapshot revision orders views; it is not a blanket precondition for
every edit or command. Unrelated progress must not erase input or invalidate a
submission solely because the displayed revision is older.

Prove a minimal in-process policy during the spike before freezing the event contract:

- Track stable field identity and processing order for pending edits. Preserve
  pending input and active IME composition when views are recomputed. A result for
  an earlier edit must not overwrite later typing; no network acknowledgment
  protocol is required for the in-process MVP.
- Keep accepted drafts and validation in shared interaction state. Renderer-local
  pending input is an event/composition buffer, not a separate business model.
  The same semantic policy applies to terminal and desktop adapters.
- Associate edits with a relevant field or record version (or equivalent edit-session
  precondition). Distinguish unrelated view updates from changes to the data being
  edited. The exact mechanism remains a spike decision, not a general merge engine.
- For a genuine same-field conflict, preserve the user's draft, surface the current
  authoritative value, and require an explicit resolution before committing.
  Do not silently choose last-writer-wins or automatically retry a domain effect.
- Order Submit after the edits it consumes, or attach an explicit draft/precondition
  to the command. Rust validates the intended current input and current permissions;
  it must not submit an older processed value while newer input is pending.
- Reject intents whose target/session is no longer valid, and explain conflicts or
  changed availability without losing recoverable input. An unrelated revision
  change alone is not sufficient rejection.
- Rebuilding a view is not a session restart. Preserve shared drafts and stable
  adapter identity during recomputation. Crash/restart persistence is deferred;
  pending edits are not promised to survive process termination.

Use deterministic scheduling to reproduce revision 10 displayed -> local typing ->
unrelated progress view 11 containing the old value -> pending edit processing.
The draft, caret/composition where supported, and submitted value must remain correct.
Also test rapid consecutive edits, delayed edit processing, same-field conflicts,
submit-before-edit-processing, and navigation that removes the edited field.

## Navigation, Windows, And Sessions

The first proof uses one application session and one presentation at a time.
Within that session, define a shared navigation stack or route model and explicit
modal ownership. Back, cancel, close, and escape need documented semantics.

For future multi-window desktop operation, represent logical workspaces/panels
independently of physical windows. A terminal may expose those same panels as tabs
or switchable views. Closing a physical window must not accidentally delete the
shared document or bypass an unsaved-changes decision.

Simultaneous terminal and desktop clients sharing one live session are later work.
They require conflict/version rules, command ordering, focus ownership per view,
and an explicit definition of who can close or mutate the session. A later remote
service adds authentication and transport trust; neither is covered by a single-host
MVP.

Persisting a workflow and resuming it in a different presentation is also deferred,
even though it differs from simultaneous clients. It requires explicit session
schema migration, secret exclusion, domain revalidation, operation recovery, and
crash/restart semantics. In-session view recomputation does not promise
cross-process or cross-presentation recovery.

## Accessibility, Input, And User Experience

- Define a complete keyboard path through each required workflow, with stable tab
  order, focus restoration, visible focus, and documented shortcuts.
- Expose labels, roles, values, errors, and relationships to the desktop backend's
  accessibility facilities; a shared semantic tree is necessary but not proof of
  screen-reader compatibility.
- Validate terminal usability separately, including plain/no-color output and
  the interaction between full-screen rendering and assistive technology.
- Support desktop input-method composition and text selection without prematurely
  committing partial edits to domain operations.
- Use semantic theme tokens with text alternatives for status. Respect reduced
  motion and avoid introducing animation as a workflow requirement.
- Keep secret fields out of logs, snapshots, reports, copied diagnostics, and
  automation output by default.
- Localize user-facing messages separately from stable command/field identifiers.
- Preserve terminal state on normal exit, cancellation, and recoverable failure.
  Define behavior after crashes and ensure diagnostic output does not corrupt the
  interactive screen. Machine-readable CLI output goes to stdout; diagnostics
  belong on stderr.

## Editable Themes And Localization

**2026-12-09 planning update:** bring theme configuration and localization into the
corpus now, before the control vocabulary grows. An initial TOML theme loader now overlays selected desktop metrics and shared
colors, with explicit F5 reload/F6 reset through both interactive hosts. Separate
application/user theme layers remain unimplemented. A first bundled Fluent adapter
now resolves English/French application messages and an expanded pseudo-locale, with
F7 switching that preserves drafts and operation identity. External UTF-8 Fluent pair loading and F8/F9 reload/reset now validate candidates
before replacement, with fallback/error diagnostics. This is a bounded corpus subset
with synchronous reads, not general Fluent support or a filesystem transaction.
String-only XML/.resx adapters now have format-specific corpus fixtures and atomic reload tests; culture-family discovery and the general argument schema remain pending. This section
records intended contracts, not a supported file format or accepted architecture.
See the [UI style guide](../ui-style-guide.md) for presentation conventions.

### Theme Files

Propose a versioned, typed theme model with a TOML file frontend. Users can edit
colors, typography, spacing, density, and renderer-specific presentation values.
Use semantic color roles (background, surface, text, muted, accent, error, focus)
and explicit desktop/terminal namespaces. Desktop dimensions use logical points;
terminal dimensions use cells. Terminal color capability mapping must be explicit.

Precedence is built-in defaults, application theme, then user overrides. Define
merge behavior per property; diagnose unknown keys, unsupported schema versions,
invalid colors, and invalid/non-finite dimensions. Theme reload is atomic: validate
a candidate before applying it, retain the last valid theme after a failed reload,
and report the source/property error without interrupting the current workflow.
Initial-load failure falls back to built-in defaults with a visible diagnostic.

Separate diagnostic classes: schema/syntax errors, invalid ranges, and usability
warnings. Reject non-finite dimensions, zero/negative text sizes, and values outside
documented per-property bounds. Valid color syntax alone does not establish readable
contrast. Report questionable contrast and overly dense choices as usability warnings;
warn without silently rewriting user choices. Keep diagnostics readable through a
built-in fallback surface and provide reset-to-defaults. Determine measured thresholds
and any mandatory accessibility constraints explicitly before claiming conformance.
Expose a curated token vocabulary, not every backend styling property.

CSS remains a possible later frontend to this same model. Neither full CSS nor a
selector/cascade engine is promised. A CSS subset would need explicit supported
selectors, state rules, inheritance, units, and unsupported-property diagnostics.
TOML is the first proposed format because it can express tokens without introducing
browser layout semantics. Do not serialize backend Style objects as our public
schema; adapters translate our tokens into their own styling APIs.

Themes cannot change command identity, availability, validation, mandatory
confirmation, semantic ordering, or domain effects. Unavailable renderer properties
must have documented fallback/diagnostic behavior. Theme and locale reload must
preserve drafts, focus identity, selections, and active operation ownership.

### Localization Contract And Resource Formats

Represent user-facing messages as stable message IDs plus typed arguments. Keep
message identity separate from control/command IDs and from rendered text. Resolve
messages through one shared catalog service before renderer presentation; catalog
adapters retain the formatting semantics of their format. Renderers should not
contain a second application-specific translation table.

| Resource format | Planned scope |
| --- | --- |
| Fluent .ftl | Evaluate as the rich-message adapter for named arguments, plurals, and language-specific variants |
| .resx | String resources, resource keys, translator comments, and culture-suffixed filenames such as Strings.fr-CA.resx |
| XML | A documented, versioned RustLibrary schema with locale, message IDs, arguments, and translator comments; arbitrary XML dialects are not implied |

All three are planned supported sources, not automatic lossless converters between
formats. Initial .resx support excludes serialized objects, binary resources, and
external file references; report unsupported entries explicitly and never instantiate
.NET types. XML parsing must disable DTD/external-entity resolution and apply input
size/depth limits. Resource files are data, not executable behavior.

Declare the formatting dialect for each resource adapter. For .resx, specify and
test a bounded composite-format subset, including positional placeholders such as
{0}, escaped braces, and mapping to declared message arguments. Unsupported alignment
or format specifiers must produce diagnostics rather than silently wrong output.
Define XML placeholder syntax with its schema. Fluent named arguments and variants
must remain intact. Do not flatten rich plural messages into plain strings or assume
that similarly named entries in different formats have identical formatting rules.

Validate required arguments, types, duplicates, syntax, and conflicting definitions.
Initially choose one authoritative format per catalog namespace; reject collisions
rather than letting file enumeration order choose a winner. Formatting failures
need message ID, locale, and source diagnostics plus a safe fallback.

Locale selection: explicit host/user choice, then supported system locale, then
application default. Document a deterministic fallback chain (for example fr-CA,
fr, then the default locale), resolve fallback per message, and report missing keys.
If even the default is missing, use a visible diagnostic marker rather than blank
text. Retain IDs/arguments in runtime state so switching locale can re-resolve an
existing status or confirmation without replaying a command. Dates, numbers, and
plural categories require locale-aware formatting; user-entered text is not translated.

Cover labels, list item labels, help/accessibility text, validation, confirmations,
progress/status messages, and human-readable CLI diagnostics. JSON keys, stable error
codes, command arguments, and serialized domain values remain locale-independent.
Localizable diagnostics carry a stable code and structured arguments. Automation
continues to exclude renderer dependencies even if it includes localization support.

Fonts, glyph coverage, shaping, bidirectional text, RTL layout, IME composition,
grapheme editing, and terminal cell width are separate renderer capabilities. A
translation file does not establish support for a writing system. Never concatenate
translated sentence fragments or derive widget identity from translated labels.

### Staged Corpus Increments And Acceptance

**First theme/catalog proof:** introduce typed theme tokens and message references
inside the corpus, preserving current behavior with defaults and an English catalog.
Implement one editable TOML theme, one rich catalog adapter (Fluent first, conditional
on dependency/MSRV evaluation), a second real locale, and pseudolocalization. A
compatibility failure must trigger an explicit dependency decision, not an unplanned
workspace MSRV increase. Exercise both actual renderers before broadening adapters.

The first gate covers malformed files, duplicate IDs, argument mismatch, missing
messages, deterministic fallback, plural variants, and failed reload retaining
last-good state. Switch theme/locale while editing and during mock work: preserve
stable identities, drafts, selection, focus identity, and operation ownership. Compare
semantic observations rather than translated strings. Use long labels, expanded/
accented pseudolocalization, and narrow/short viewports; record RTL/CJK/font/input gaps.

**Compatibility adapter increment:** initial string-only .resx and versioned XML adapters now exist in the corpus (experimental, not a published crate contract).
They use explicit format selection, fixed English/French filenames, and bounded UTF-8 parsing.
See the [corpus format contract](../../corpus/campaigns/unified-application-interface/README.md#string-resource-format-contract). Each needs format-specific syntax, placeholder, unsupported-entry, fallback,
and reload fixtures plus equivalent simple-message scenarios across formats. Retain
rich formatting inside its adapter: unify message lookup, not all internal message
representations. This staging changes order, not the requested format scope.

**Permanent visual specimen:** an initial `--specimen` corpus consumer now exists, authored entirely
through the shared View/Control/Intent definition, rendered by the same generic Ratatui and
egui adapters. It becomes a living style guide and regression consumer, not separate
backend showcase code. Keep project configuration as a workflow consumer alongside it.
The specimen covers every supported control, densities, disabled/validation states,
selection, keyboard focus, confirmations, progress, semantic theme roles, long
translations, and resizing. New vocabulary requires a specimen case. Use deterministic
mock states and effects; visual scenarios must not require real destructive actions.

Make specimen scenarios reproducible by recording locale, theme, density, dimensions,
backend version, and expected semantic outcomes. Screenshots supplement real input
checks and semantic assertions; a specimen snapshot alone does not establish parity
or accessibility. Implement its controls using existing shared vocabulary first;
report missing capabilities instead of hiding renderer-specific fixes in the specimen.

Use a bounded coverage matrix for presentation, appearance, language, and deployment.
Select representative combinations and known stress cases rather than claiming a full
Cartesian product. Automation has no visual theme requirement and must retain stable
machine-readable output and renderer-free dependencies. Unsupported combinations
must be explicit. Catalog availability does not imply writing-system support.

These increments begin during Slice 0 and inform Slice 1's contracts. Slice 5 packages
the proven facilities; it is no longer the first introduction of localization. Public
crate extraction and format stability remain evidence/ADR gates.

## Implementation Slices

### Slice 0: Parity Contract And Backend Spike

**2026-12-09 progress:** the [initial corpus prototype](../../corpus/campaigns/unified-application-interface/README.md)
implements the small form in Ratatui and egui/eframe plus direct automation.
Runtime, widget-harness, and real terminal scenarios have evidence. A shared
input-driven adapter scenario compares terminal/egui outcomes; stable focus,
grapheme terminal editing, and egui editing during progress have regression checks.
Runnable hosts now use bounded background mock work, operation identities,
cancellation, and stale-result rejection; cancellation/failure/retry has paired
adapter evidence. Shared density/width/action-grouping hints now have adapter
mapping and outcome-invariance checks. Shared unsaved/active-work close decisions
now cover terminal Escape, the visible Close action, and deferred desktop viewport
close, with adapter scenarios and synthetic viewport-event tests. A user-supplied screenshot confirms baseline
desktop rendering. A stable-ID list/choice control now drives a typed build profile
in both adapters and automation. Real Windows input now verifies basic validation,
text entry, profile selection, save completion, and native close interception.
It exposed missing Escape dismissal; centered desktop modals now dismiss while
preserving drafts, with real-window and regression evidence. Full OS-level paired
scenarios, broader editing/accessibility, and backend acceptance remain open. This is an experimental milestone, not completion of Slice 0 or later slices.


- **Change:** define a small corpus application and evaluate one terminal and one
  desktop backend using the same semantic nodes, starting with Ratatui and egui +
  eframe. Record target OS/MSRV, compatible dependency versions, graphics/platform
  prerequisites, adapter code/state burden, and accessibility/input evidence.
- **Validation:** render a form, list, modal, and progress operation in both;
  demonstrate actual input dispatch and inspect backend dependency boundaries.
  Exercise stable IDs under reorder, multi-pass effect deduplication, focus/IME,
  asynchronous repaint, and clean-machine startup. Record usability limitations.
  If a requirement fails, investigate a focused alternative rather than assuming
  the renderer is accepted or implementing multiple full backends.
- **Exit criteria:** selected first backends and an ADR defining semantic parity,
  runtime ownership, unsupported controls, and initial platform support.

### Slice 1: Shared Model And Renderer-Free Runtime

- **Change:** implement stable IDs, typed commands/fields, view derivation, validation,
  navigation, effect outcomes, and deterministic test dispatch.
- **Validation:** domain-command tests and semantic scenario replay without a renderer;
  invalid input, duplicate submits, cancellation, stale results, unsaved changes,
  draft event ordering, and same-field conflict resolution.
- **Exit criteria:** one application definition completes the synthetic workflow
  through a renderer-free driver with no terminal/desktop dependencies.

### Slice 2: Interactive TUI Renderer

- **Change:** map the common widget set to a real terminal; implement focus,
  key bindings, resize behavior, input editing, and terminal lifecycle handling.
- **Validation:** pseudo-terminal input/output tests plus interactive checks across
  small/large dimensions, Unicode fixtures, no-color mode, and cancellation.
- **Exit criteria:** the shared scenario completes from terminal input without
  TUI-specific business logic or a separate screen definition.

### Slice 3: Desktop GUI Renderer

- **Change:** map the shared definition into egui controls hosted by eframe;
  integrate stable IDs, editing buffers, collected intents, focus, accessibility,
  dialogs, DPI/resize behavior, and asynchronous repaint.
- **Validation:** egui_kittest widget interaction checks plus real eframe-window
  input and accessibility inspection where supported. Verify list reorder,
  repeated rendering passes, duplicate-effect prevention, view rebuilds while
  typing, focus restoration, IME/font coverage, and close/shutdown behavior.
- **Exit criteria:** the same workflow completes in a real window, including invalid
  input and errors, with no duplicate domain rules or application-specific egui code.

### Slice 4: Parity Corpus And Automation CLI

- **Change:** add a paired renderer scenario harness and explicit CLI command bindings.
  Normalize semantic observations so renderer handles and pixel/cell coordinates
  do not become application identity.
- **Validation:** compare visible field meaning, action availability, validation,
  navigation, dispatched domain commands, and final results across both renderers.
  Invoke automation commands and compare equivalent outcomes. Add a supported
  field, validation rule, and command argument to the shared definition; require
  zero changes to either renderer, including application-specific egui code.
  Extend this evidence to the application-change matrix below, and exercise draft
  synchronization and semantic requirements under different presentation hints.
- **Exit criteria:** divergence produces an actionable failure; screenshots or
  terminal snapshots supplement semantic assertions rather than replace them.

### Slice 5: Reusable Host And Consumer Proofs

- **Change:** package renderer selection, platform service requests, localization,
  theming, lifecycle handling, and bounded diagnostics into reusable host APIs.
- **Validation:** add a second synthetic consumer, such as an installer-project
  authoring form or licensing-status administration demo, with mocked domain effects.
- **Exit criteria:** two consumers reuse the same infrastructure without framework
  types leaking into their domain models. Review the first consumer's source:
  application-specific definitions and operations are Rust, with no custom
  egui or Ratatui layout/event machinery. Record application source
  size and setup burden as evidence, not an arbitrary line-count pass threshold.
  Verify lightweight and desktop-enabled packaging independently. No real
  installation or licensing service is executed by the UI corpus.

### Later Slices

Multiple desktop windows, simultaneous presentations, out-of-process hosting,
a remote UI protocol, optional Tauri/TypeScript or browser rendering, richer widgets, general schema/codegen
authoring, persistent workflow recovery across presentations, and production
integrations need separate evidence and requirements.

## Corpus And Validation Strategy

Proposed location: corpus/campaigns/unified-application-interface/.

Use a synthetic resource/project manager with a shared form, document list,
filter, selectable record, confirmation dialog, long-running mock operation,
error/retry path, and unsaved-change prompt. This pressures state and command
ownership without requiring production RustEditor.

Run one semantic scenario specification through three drivers:

1. Renderer-free command/event driver for deterministic model assertions.
2. Real TUI driver using a pseudo-terminal and actual key input.
3. Real desktop driver using actual widget input and available accessibility
   inspection.

Do not call shared runtime methods directly and label the result a renderer test.
Each renderer proof must traverse its input adapter and observe its displayed
state. Ratatui test-backend buffer assertions can run without a terminal but cannot
replace real PTY input/lifecycle evidence. egui_kittest provides an additional
AccessKit-based widget interaction layer, but does not replace input through a
real eframe window, graphics startup, OS event routing, or screen-reader checks. Compare equivalent tasks and
outcomes without requiring identical gestures or interaction step counts.
The renderer-free driver remains useful but cannot prove focus, text entry,
layout, or platform event-loop behavior.

| Scenario | Shared assertion | Renderer-specific evidence |
| --- | --- | --- |
| Open and edit a form | Same fields, values, validation and commit outcome | Focus, labels, text entry and error placement |
| Invalid submit | Same rejected command and preserved input | Error visibility and keyboard path to correction |
| Select/filter a list | Same record identity and actions | Scrolling, focus restoration and row selection |
| Confirm/cancel destructive intent | Same confirmation and zero effect on cancel | Modal interaction and focus return |
| Progress and retry | Same operation lifecycle and result | Responsive input and readable bounded progress/log display |
| Resize or narrow viewport | Required controls remain reachable | Terminal cell layout and GUI DPI/window layout |
| Late async response | Stale result does not overwrite current state | Correct visible state after navigation/cancellation |
| Type during unrelated progress update | Draft preserved; submission uses intended input despite newer view revision | Real typing interleaved with snapshots; caret/composition preserved |
| Delayed edit processing or same-field conflict | Later input survives earlier results; conflicts require explicit resolution | Visible draft/current-value feedback and accessible resolution controls |
| Submit while edits are pending | Validated command uses latest intended draft exactly once | Actual submit input before pending edit processing |
| Reorder or rebuild view | Semantic target and draft remain attached to the same record | Stable egui IDs, cursor/selection and focus preservation |
| Repeat layout/render passes | One genuine activation produces one effect | egui multi-pass and repeated-frame checks without suppressing distinct activations |
| Change layout hints | Mandatory semantics and reachable actions remain unchanged | Wide/narrow layouts and alternate confirmation presentations |
| Close with unsaved work | Same preserve/discard/cancel policy | Window close, escape, terminal exit behavior |
| Automation command | Same domain validation and result for equivalent input | Structured stdout, stable exit outcome, no UI startup |

### Application-Change Reuse Matrix

For existing supported capabilities, make each change in the application definition
or resources and run both real-renderer scenarios plus equivalent automation checks
where applicable. Record the changed files and any adapter modifications.

| Application change | Expected renderer changes |
| --- | --- |
| Add a supported field or validation rule | Zero |
| Add a screen using supported controls | Zero |
| Add a confirmation requirement | Zero |
| Add a command and its argument mapping | Zero |
| Add a workflow using supported transitions/effects | Zero |
| Add a localization within supported language/input capabilities | Zero code changes; resource changes allowed |
| Add a previously unsupported widget or platform capability | Adapter changes may be required; expand capability and parity evidence |

The claim is bounded by the supported vocabulary. A new writing system, input
requirement, or accessibility capability may expose renderer work and must not be
reported as already supported. Do not hide application-specific presentation code
in host wrappers or callbacks to pass the zero-change criterion.

Capture source commit, backend versions, OS, terminal/window dimensions, locale,
theme/capabilities, semantic action trace, domain effects, observed semantic tree,
and final result. Use deterministic fake services and clocks. Redact secrets and
separate genuine platform observations from simulated input tests.

Pure/runtime tests belong in normal CI. Real desktop/terminal tests need appropriate
display/PTY environments; clearly report skipped/unavailable environments rather
than marking them passed. Snapshot tests are not sufficient evidence of usability
or accessibility, and manual checks must identify what was actually observed.

Existing workspace commands remain useful:

    cargo test --workspace --all-targets --locked
    cargo test --workspace --doc --locked
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo fmt --all -- --check

Runnable prototype commands and pinned dependency/platform details are documented
in the [corpus campaign](../../corpus/campaigns/unified-application-interface/README.md).
The [experimental path crates](../../crates/rustlibrary-ui/README.md) are available for evaluation under [ADR-0003](../adr/ADR-0003-experimental-ui-crates.md). Stable API support remains open.

## Risks And Unsupported Cases

| Risk or unsupported case | Mitigation or diagnostic |
| --- | --- |
| Shared interface becomes a lowest-common-denominator UI | Small strong common vocabulary, explicit capabilities, semantic fallbacks |
| Separate renderers accumulate business logic | Shared command validation, effect boundary, and paired consumer scenarios |
| A universal widget abstraction is designed before evidence | Prove one form/list/modal/progress workflow with two concrete backends first |
| Layout parity mistaken for fixed geometry | Shared structure and behavior with renderer-specific metrics/responsive layout |
| Unicode or focus identity breaks editing | Stable IDs, position contracts, composition-aware input, cross-backend fixtures |
| Async operations overwrite newer state | Operation identity/version checks, explicit cancellation and stale-result policy |
| View updates erase drafts or global revisions reject unrelated edits | Edit ordering, relevant preconditions, explicit conflict resolution, interleaved-input corpus |
| Styling hints accidentally control mandatory behavior | Separate semantics from hints; enforce confirmation/validation in Rust |
| Native event loops require incompatible threading | Backend spike and host-owned runtime integration; no hidden global event loop |
| GUI-only interaction makes terminal workflow incomplete | Keyboard path and explicit fallback required for common features |
| Full-screen TUI disrupts assistive tools or diagnostics | Separate validation and plain/automation alternatives; disciplined stdout/stderr |
| Renderer unavailable on a deployment host | Explicit launch mode and capability error rather than silent fallback |
| GUI framework types leak into consumers | Shared typed Rust contract, collected intents, zero-renderer-change extension test |
| Desktop graphics/platform requirements prevent startup | Verify clean-machine deployment and explicit failure behavior during the spike |
| Remote-service scope adds unnecessary security/lifecycle work | Typed in-process runtime; defer transport and remote service |
| Corpus success is mistaken for RustEditor compatibility | Synthetic consumers only; production integration explicitly deferred |

## Open Decisions

- Name of the shared interface family and whether its runtime needs a separate crate.
- Acceptance of Ratatui and egui + eframe after the spike, compatible crate/MSRV
  versions, graphics backend, and supported OS/terminal combinations.
- Typed builder versus macro syntax after the initial semantic model is proven.
- Minimum widget set and capability negotiation representation.
- State/effect update style, executor integration, and thread ownership.
- Minimal in-process edit ordering, relevant version/precondition, and submit-ordering
  policy that satisfies the draft synchronization scenarios.
- Packaging artifacts and desktop prerequisites established by clean-machine evidence.
- Accessibility acceptance criteria and automated/manual evidence requirements.
- Multi-window and simultaneous-renderer semantics after the single-session proof.
- Whether later serialized definitions are needed and how untrusted definitions
  would be restricted.

## Completion Criteria

- [ ] Versioned theme loading validates overrides and preserves last-good state on failure.
- [ ] Initial localization gate: one rich adapter, a second locale, and pseudolocalization work through both actual renderers.
- [x] Subsequent compatibility fixture gate: string-only .resx and versioned XML have syntax, placeholder, fallback, reload, and automation fixtures. Real desktop/PTY checks with these formats remain to be recorded.
- [ ] Permanent shared-definition specimen covers every supported control and presentation state without application-specific renderer code.
- [ ] Locale fallback, argument validation, and reload preserve stable IDs and user work.
- [ ] Expanded translations and a second real locale have paired renderer evidence.
- [ ] Machine-readable automation output remains independent of display locale.

- [ ] One application definition drives terminal and desktop presentations.
- [ ] No renderer owns a duplicate business-rule or screen/workflow implementation.
- [ ] Shared forms, lists, navigation, dialogs, and progress are usable in both.
- [ ] Keyboard, focus, resize, Unicode input, and failure paths have real-backend evidence.
- [ ] Automation commands share authoritative domain behavior and validation.
- [ ] Supported application changes satisfy the reuse matrix without renderer edits.
- [ ] Unrelated view updates and delayed edit processing preserve current typing.
- [ ] Same-field conflicts and submit ordering follow an explicit tested policy.
- [ ] Presentation hints cannot weaken mandatory behavior.
- [ ] First consumer source needs no application-specific egui or Ratatui code.
- [ ] Typed adapter intents preserve Rust authority; repeated render passes never duplicate effects.
- [ ] Terminal/automation builds exclude desktop dependencies; the initial desktop needs no JavaScript toolchain.
- [ ] Ratatui buffer, egui_kittest, real PTY, and real eframe-window evidence is distinguished.
- [ ] Paired corpus scenarios detect semantic divergence and preserve user input/work.
- [ ] Unsupported capabilities and unavailable environments fail or skip explicitly.
- [ ] Accessibility and deployment claims are limited to tested environments.
- [ ] At least two synthetic consumers demonstrate useful reuse.
- [ ] Production RustEditor remains unchanged unless separately requested.

## References

- [Ratatui rendering responsibilities](https://ratatui.rs/concepts/rendering/)
- [Ratatui TestBackend](https://docs.rs/ratatui/latest/ratatui/backend/struct.TestBackend.html)
- [egui rendering, identity, and multi-pass behavior](https://docs.rs/egui/latest/egui/)
- [eframe desktop hosting](https://docs.rs/eframe/latest/eframe/)
- [egui_kittest widget testing](https://docs.rs/egui_kittest/latest/egui_kittest/)
- [Tauri process model (deferred option)](https://v2.tauri.app/concept/process-model/)
- [Tauri IPC (deferred option)](https://v2.tauri.app/concept/inter-process-communication/)
- [Planning conventions](README.md)
- [Installer plan](rust-application-installer.md)
- [Licensing plan and shared prerequisites](rust-licensing-server.md)
- [Testing strategy](../testing-strategy.md)
- [Corpus conventions](../../corpus/README.md)
- [Existing RustEditor corpus](../../corpus/campaigns/rust-editor/README.md)

This proposal defines intent and test questions. Backend choices, support promises,
and accepted architecture require the corresponding implementation evidence and ADR.


### 2026-12-10 Specimen Progress

Both interactive hosts now route to a dedicated deterministic style-guide consumer
with `--specimen`, using the existing generic renderers and localization/theme paths.
The [coverage contract](../../corpus/campaigns/unified-application-interface/README.md#shared-style-guide-specimen)
records implemented states and limits. Input-driven GUI/TUI checks cover editing,
density, progress selection/cancellation, and confirmation acceptance. Complete
visual matrices, localized specimen configuration, severity/disabled-input vocabulary,
and direction-aware anchors remain outstanding.
