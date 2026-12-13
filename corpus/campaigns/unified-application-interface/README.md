# Unified Application Interface Campaign

- Status: Active; initial Slice 0 experiment, backend acceptance pending.
- Owner: RustLibrary maintainers.
- Started: 2026-12-09.
- Consuming plan: [Unified Rust Application Interface](../../../docs/plans/unified-rust-application-interface.md).
- Evidence: [Initial observations](evidence-2026-12-09.md).

## Question And Scope

Can one Rust consumer definition provide a form, validation, confirmation, and
simulated progress through generic Ratatui and egui adapters, with a direct typed
automation command boundary? Can a supported field be added without adapter code?

This campaign pressures the consumer/renderer boundary. Unit tests alone cannot
establish that actual terminal and desktop adapters accept input or present
the same behavior. Evidence distinguishes runtime, widget harness, real terminal,
and OS-window observations; none establishes a supported toolkit API.

All code is incubating here until the contract earns extraction into shared crates.
No production RustEditor integration or real configuration/file writes occur.
Save captures validated settings in memory. A bounded background worker simulates
work in all runnable modes; deterministic ticks remain a harness-only executor.

## Layout

- src/model.rs: semantic controls, intents, confirmation, and frame batching.
- src/project.rs: consumer definition, typed commands, validation, draft/operation state.
- src/terminal.rs: generic Ratatui rendering/key mapping.
- src/desktop.rs: generic egui rendering and version-specific pass identity.
- src/worker.rs: bounded mock effect executor with cooperative cancellation.
- src/localization.rs and locales/: stable messages, bundled Fluent catalogs, and locale resolution.
- src/theme.rs: validated TOML theme model, file loading, diagnostics, and atomic replacement.
- src/bin/: presentation hosts and direct automation.

Renderers do not reference the consumer command enum. They emit stable IDs and
values; the consumer resolves those intents to validated typed commands.
Confirmation text and action labels belong to the shared definition.

## Run From Repository Root

Desktop (egui/eframe, OpenGL/glow; needs a usable display and graphics driver):

~~~powershell
cargo run -p rustlibrary-corpus-ui --features desktop --bin ui-desktop --locked -- --extended
~~~

Interactive terminal (needs actual terminal input/output, including SSH):

~~~powershell
cargo run -p rustlibrary-corpus-ui --features terminal --bin ui-terminal --locked -- --extended
~~~

Tab/Shift-Tab changes focus and skips unavailable actions. Left/Right move by
Unicode grapheme; Home/End moves to the start/end. Typing inserts at the cursor,
Backspace/Delete removes adjacent graphemes. Enter/Space activates a focused
action or toggle. Enter confirms the
confirmation screen; Escape dismisses it, otherwise Escape requests closure through
the shared unsaved-work policy.

Automation (no rendering dependencies):

~~~powershell
cargo run -p rustlibrary-corpus-ui --no-default-features --bin ui-automation --locked -- --name Corpus --description "Extra field" --backups --profile release
~~~

Success writes {"status":"saved","executions":1,"profile":"release"} to stdout
for that example. The profile defaults to development when omitted. Invalid input or
arguments produce diagnostics on stderr and exit code 2. Automation's explicit
Save invocation is its confirmation; it uses the same validation/operation boundary.

The --extended flag adds Description in the consumer definition using the existing
text control. Remove it to compare the baseline; neither adapter changes.

## Validation And Artifact Isolation

~~~powershell
cargo +1.85.0 test -p rustlibrary-corpus-ui --all-features --locked
cargo +1.85.0 build -p rustlibrary-corpus-ui --no-default-features --bin ui-automation --locked
cargo +1.85.0 build -p rustlibrary-corpus-ui --no-default-features --features terminal --bin ui-terminal --locked
cargo +1.85.0 build -p rustlibrary-corpus-ui --no-default-features --features desktop --bin ui-desktop --locked
cargo tree -p rustlibrary-corpus-ui --no-default-features --edges normal --locked
cargo tree -p rustlibrary-corpus-ui --no-default-features --features terminal --edges normal --locked
cargo clippy -p rustlibrary-corpus-ui --all-targets --all-features --locked -- -D warnings
~~~

The default feature set is empty. The desktop-tests feature enables egui_kittest
separately from the runnable desktop artifact. The lockfile includes optional and
cross-platform dependencies; its contents are not the compiled artifact graph.
Windows CI exercises egui widget tests and a shared cross-adapter scenario;
terminal tests run on Windows and Linux.
No CI claim of real OS-window interaction follows from these harness tests.

## Minimal Scenario

1. Activate Save with an empty name: error, no effect.
2. Enter a name, toggle backups, optionally fill Description.
3. Save then dismiss confirmation: draft preserved, no effect.
4. Save then confirm: progress advances and exactly one execution completes.
5. While work is pending, edit the draft: completion retains the captured save
   value without replacing the newer draft.
6. Cancel pending work: no later simulated completion.
7. Repeat with Description enabled: zero adapter changes.

Tests force extra egui layout passes and verify one activation is dispatched once.
The shared scenario in tests/parity.rs drives terminal keys and egui widget/input
events through validation, cancelled confirmation, confirmed save, progress, and
editing during work. A second scenario compares operation cancellation, visible
failure, and successful retry through both input adapters. It compares drafts, saved settings, execution counts, and
visible messages, then checks equivalent automation results. It is adapter-harness
evidence, not a substitute for a real-window/PTY paired scenario.

Frame batching commits final field values before actions. This is an initial
single-session policy, not a general transaction or synchronization API.

## Selectable Lists

Build profile is a shared list with stable item IDs: development, release, and test.
The consumer maps those IDs into a typed BuildProfile before capturing a save.
Desktop presents up to five selectable rows directly in the form; larger lists
use a bounded scroll area. The form itself scrolls on short windows. Terminal
presents a compact selected-item chooser
with Up/Down, Home/End, and Enter while focused. Tab still changes control focus.

Selection follows item identity rather than row position. Reordering does not
change the selected item. A missing selection displays No selection until an
explicit input chooses a current item; empty lists emit no selection intent.
Unknown IDs cannot alter the consumer's typed profile. Final selection events
are processed before Save, including across repeated rendering passes.

Automation accepts --profile development|release|test and reports the saved profile
in its JSON output. The scenario runner selects Release through both input adapters
and compares that result with automation. This is a small list/choice proof;
large lists, filtering, virtualization, and tables remain separate work.

## Editable Theme Proof

Both interactive hosts accept --theme <path>. Try the checked-in ocean theme:

~~~powershell
cargo run -p rustlibrary-corpus-ui --features desktop --bin ui-desktop --locked -- --theme corpus/campaigns/unified-application-interface/themes/ocean.toml
cargo run -p rustlibrary-corpus-ui --features terminal --bin ui-terminal --locked -- --theme corpus/campaigns/unified-application-interface/themes/ocean.toml
~~~

F5 explicitly reloads that file. F6 resets the active appearance to built-in defaults;
it does not change the file or forget its path, so F5 can load it again. There is no
file watcher. Hosts retain the same project, input adapter, and worker on reload.
Removing a property from the file restores its built-in value on the next valid load.

The current schema requires schema_version = 1. Optional sections are colors
(background, surface, text, muted, accent, error, focus as #RRGGBB), desktop.dialog
(padding 8..64 points; content_width 160..960), desktop.button (min_height 24..80),
and terminal (border = plain, rounded, or double). Unknown keys, non-finite/out-of-range
dimensions, malformed colors, invalid UTF-8, and files over 64 KiB fail validation.
Nested sections inherit defaults. The sample file is the initial executable format
example; this corpus schema is not a stable public API.

A failed reload keeps the entire last valid theme. Failed startup uses built-in
defaults. Diagnostics include the file path and error; a fixed white-on-black host
surface remains readable even with a poor palette. Terminal diagnostics occupy one
line and can truncate on narrow screens. Identical text/background or text/surface
colors produce a warning but still apply. This is a limited usability check, not a
contrast audit. F6 is the recovery shortcut if a theme is unusable.

Desktop maps palette roles into egui visuals and applies the size overrides. Terminal
uses RGB text/background, accent title, focus border, and the configured border shape;
other roles are retained for future semantic status styling. Terminal RGB degradation
and detection for limited-color terminals are not implemented. Desktop-only dimensions
do not affect terminal cells. The normal automation artifact has no theme dependencies.

Still pending: separate application/user theme layers, expanded typography/density
settings, full contrast checks, automatic file watching, all role/state mappings,
and localized diagnostics. Theme/locale combination and in-flight worker reload
scenarios remain subsequent evidence. The first bundled Fluent adapter is described below.

## Localization Proof

All three hosts accept --locale en, fr, or qps-ploc. The interactive hosts cycle
English → French → expanded/accented pseudolocalization → English on F7. Explicit
aliases en-US/en-GB and fr-FR/fr-CA select the base catalog. Unsupported locales
produce an argument diagnostic; system-locale detection is not implemented.

~~~powershell
cargo run -p rustlibrary-corpus-ui --features desktop --bin ui-desktop --locked -- --extended --locale fr
cargo run -p rustlibrary-corpus-ui --features terminal --bin ui-terminal --locked -- --extended --locale fr
cargo run -p rustlibrary-corpus-ui --no-default-features --bin ui-automation --locked -- --name Corpus --locale fr
~~~

The Fluent resources in locales/en.ftl and locales/fr.ftl are bundled defaults.
Optionally pass --catalog-dir <directory> containing en.ftl and fr.ftl to load external
messages. F8 rereads and validates both files before replacing the active pair;
F9 restores bundled messages while keeping locale, drafts, and operation state.
F9 retains the directory selection, so F8 can reapply the files. F7 changes locale
without reading files. There is no automatic file watcher. French is a corpus translation, not a reviewed
product-language support promise. Expanded text is a layout stress fixture.

Project labels, profile display labels, validation/domain errors, confirmations,
and operation statuses resolve through the shared catalog. Control IDs, profile
values, typed commands, and user-entered drafts remain unchanged. View labels are
owned strings; runtime statuses/errors retain a Message ID and optional typed numeric
count. Completed results can be re-expressed without executing another command.
The initial argument contract supports only count; arbitrary user-text interpolation,
date/currency formatting, and general named-argument schemas are deferred.

Catalog::from_sources rejects malformed Fluent syntax, duplicate definitions, and
sources over 64 KiB. Resolution reports missing messages, argument mismatch, and
formatting errors. French falls back per message to English; missing English yields
a visible [message-id] marker. The resolver returns diagnostics separately. Interactive hosts show loader errors
and fallback warnings on the same fixed high-contrast diagnostic surface used for
themes; terminal text can truncate to one line. Fluent plural selection has an
explicit fixture.

Automation JSON remains byte-equivalent across these locales. Domain-validation
stderr is localized; argument-parser/usage diagnostics and host/theme diagnostics
remain English. The terminal's generic key help, progress prefix, empty-state labels,
and minimum-size notice are also still English. UI accessibility labels reflect
resolved text, but screen-reader behavior is not established by that alone.

Automation now includes Fluent/language dependencies, but no renderer or theme loader.
Rust 1.85 builds verify the chosen fluent-bundle 0.15.3 and unic-langid 0.9.6 pins.
XML and string-only .resx now have initial bounded adapters described below; this is not general .NET resource compatibility.

### External Catalog Contract

~~~powershell
cargo run -p rustlibrary-corpus-ui --features desktop --bin ui-desktop --locked -- --extended --locale fr --catalog-dir corpus/campaigns/unified-application-interface/locales
~~~

Both filenames are required, UTF-8, and at most 64 KiB each. The English file must
contain every corpus message ID; French may omit messages and fall back to English,
with a warning. The pair replaces the active catalog rather than layering over it.
On interactive startup failure, bundled messages remain active with a diagnostic.
On reload failure, the entire last working pair remains active. Automation accepts
the same option but fails before starting work on invalid files (stderr, exit 2);
fallback warnings go to stderr and never contaminate JSON stdout.

The first external adapter accepts message text, comments, numeric/string literals,
$count for the two declared count messages, and Fluent selection/plural variants.
Validate variable references in every branch, including unselected variants.
Reject unknown IDs, duplicates, missing values, unsupported attributes, terms,
message references, and functions. This is an explicit corpus subset, not general
Fluent compatibility. The more general in-memory resolver remains separate from
this stricter file boundary. No format conversion or flattening takes place.

Reads are bounded in size but synchronous on explicit reload; slow filesystem I/O
can still pause the UI. Publication is atomic in memory only: two files are read
sequentially, so this is not a transactional filesystem snapshot. A future manifest
or generation protocol is needed for coordinated multi-file writers. Advanced Fluent
features, general argument schemas, automatic watching, and localized loader errors
remain pending. Parser diagnostics identify file/line/column instead of debug structs.

## Shared Layout Hints

The provisional [UI style guide](../../../docs/ui-style-guide.md) defines desktop
spacing and typography. Panel and modal roots apply the same adapter-local metrics.

The consumer supplies LayoutHints with density (Compact/Comfortable), form width
(Compact/Reading/Fill), inline-actions, and dock-actions preferences. Defaults are comfortable,
reading width, grouped actions, and preferred docking. These are presentation preferences only.

The desktop maps width to logical points, gives fields the available form width,
groups adjacent actions into a wrapping row, and scrolls the body between a fixed
heading and trailing action/status region when space permits. Only trailing actions
are docked, so control order is preserved. It estimates footer space from current
fonts, labels, wrapping, status, and progress, retaining at least 96 points for the
body. Under that budget or below 240 points of content width, the entire form scrolls.
Disabling dock_actions also uses whole-page scrolling. Text IDs and the scroll-region
ID remain stable across the transition.
It uses larger body text and spacing in comfortable mode. The terminal maps width
to cells and inserts extra row spacing only when all controls still fit. It keeps
actions stacked as its keyboard-friendly fallback. Neither renderer reorders
the shared controls or changes command availability to satisfy a hint.

The parity scenario runs all three representative hint configurations at 240- and
640-point desktop widths; terminal buffer scenarios cover a short viewport. Tests
compare values, validation, confirmation, and final effects. These are layout
regressions, not a complete visual/accessibility review.

## Operation Lifecycle

Each accepted save gets a monotonically increasing, session-local operation ID.
The runtime accepts progress/completion/failure only for its current operation.
Progress is monotonic; completion commits the captured settings without replacing
the editable draft. Cancel invalidates the current operation immediately. Failure
preserves the draft and enables Save again; retry receives a new ID.

One Worker belongs to one Project session for its whole lifetime. It owns one
thread, a single queued-job slot, and a 16-event result buffer. UI hosts poll it
without waiting. Progress may be dropped under backpressure; terminal results wait
for capacity unless cancelled or shutting down. Shutdown requests cancellation,
closes the job channel, and joins the cooperative thread. Mock delay checks stop
at 5 ms intervals; this is not a hard real-time shutdown guarantee.

The automation executable uses the same worker with zero artificial delay. Tests
also inject deterministic events to force out-of-order progress and late completions.
The execution counter counts accepted save requests, including cancelled/failed
attempts; it is not a count of committed saves.

This does not implement rollback or cancellation of arbitrary external I/O. The
mock worker writes no files and does not provide a general task executor API.

## Shared Close Policy

Close, terminal Escape, and the desktop window-close event use the same decision.
An unchanged, idle session closes immediately. An edited draft or active operation
opens a confirmation: Keep editing preserves both; Discard and close invalidates
pending work, approves host exit, and lets the worker shut down cooperatively.

Desktop confirmations use a centered modal with a dimmed backdrop. Escape chooses
Keep editing; backdrop clicks do not dismiss or accept the decision.

Dirty state compares the draft with the last completed in-memory save, or the
initial empty settings. Completion of an older captured save cannot make a newer
draft clean. Desktop close is deferred through CancelClose until shared approval;
same-frame pending field edits are applied before evaluating the request.

This corpus has no durable storage: even saved settings live only for this process.
The policy protects ordinary interactive closure, not process kills, crashes, or
forced OS shutdown. Modal focus trapping/restoration still needs platform evidence.

## Known Gaps And Next Evidence

- Deferred RTL anchor experiment: logical Start/End, inherited container direction,
  and physical-anchor mirror_in_rtl defaulting to false. Add paired LTR/RTL specimen
  and live-switch/resize tests using the [planned checklist](../../../docs/plans/unified-rust-application-interface.md#direction-aware-anchors-planned-not-implemented).
  No direction-aware anchor API is implemented yet; this is separate from text/bidi support.

- Next planned increment: typed theme tokens with validated TOML loading, shared
  message IDs/arguments, one rich catalog adapter (Fluent subject to MSRV checks),
  a second locale, and pseudolocalization. String-only .resx and versioned XML
  now have initial compatibility fixtures, alongside the first proof. See the [theme/localization plan](../../../docs/plans/unified-rust-application-interface.md#editable-themes-and-localization).
  A permanent shared-definition visual specimen will exercise the supported
  controls and states through both generic renderers alongside this workflow consumer.
  The first TOML loader and explicit reload/reset now exist as described above.
  The bundled Fluent and initial XML/.resx adapters now exist; the initial dedicated specimen now exists; expanded specimen coverage remains pending; external Fluent pair
  loading and F8/F9 replacement/reset now have real-input evidence. Continue testing fallback, placeholder validation,
  expanded translations, and theme/locale changes that preserve drafts and work.

- Real Windows input now covers empty-name validation, text entry, profile
  selection, confirmed save/progress/completion, and native close interception.
  Window-scoped capture exposes labelled fields and disabled controls. Full paired
  OS-window/PTY scenarios and screen-reader behavior remain unverified.
- Terminal focus follows stable control IDs across reorder, falls back to the first
  available control on removal/disable, and retains per-field grapheme cursors.
  Vertical scrolling keeps the selected row visible; horizontal text clipping keeps
  its cursor visible. Tested buffers include 24 x 8; smaller than 16 x 8 shows an
  explicit resize message. This is not full narrow-screen usability acceptance.
- Terminal selection, clipboard, IME, and native terminal font/emoji compatibility
  still need evidence.
- No table control, large-list filtering/virtualization, localization, or same-field
  conflict-resolution UI yet.
- Background execution is real, but the operation is simulated. A general domain
  executor, real I/O cancellation semantics, and durable recovery remain deferred.
- Centered egui confirmation blocks background input; Escape dismisses it and
  preserves the draft. Full keyboard focus cycling and restoration remain to be
  proven on the desktop.
- Drafts and saved settings are intentionally ephemeral. Persistence is out of scope.
- No real screen-reader, clean-machine, Linux desktop, or macOS evidence yet.
- Event batching coalesces identical activations within a frame. Controls requiring
  multiple same-frame activations need an explicit input-identity contract.
- Selected older crate versions preserve the tested Rust 1.85 baseline; they
  are experiment pins, not a long-term backend/version support promise.

Slice 0 remains open until remaining platform/input requirements and the backend
decision are recorded. Do not extract public crates or mark parity complete based
only on this initial proof.

### String Resource Format Contract

All three hosts accept `--catalog-dir PATH --catalog-format fluent|resx|xml`.
Omitting the format selects Fluent. A format without a directory, repeated format,
or unknown format is an error. Formats are explicit; files are not auto-discovered
or converted to Fluent. F8 reloads the selected pair; F9 returns to bundled Fluent
while retaining the selected file source for another reload. Locale changes remain F7.

| Format | English / French files | Count placeholder |
| --- | --- | --- |
| Fluent | `en.ftl` / `fr.ftl` | Existing `$count` and plural subset |
| RESX | `Strings.resx` / `Strings.fr.resx` | `{0}` on `saved` and `operation-count` only |
| XML | `en.xml` / `fr.xml` | `{count}` on those same messages only |

Checked-in examples live in `locales/resx/` and `locales/xml/`. For example:

```powershell
cargo run -p rustlibrary-corpus-ui --features desktop --bin ui-desktop --locked -- --extended --locale fr --catalog-dir corpus/campaigns/unified-application-interface/locales/resx --catalog-format resx
```

XML schema 1 uses `<resources schema_version="1" locale="en">` with
`<message id="save"><value>Save</value><comment>Optional note</comment></message>`.
The locale must match the file's base locale. RESX uses `<root>` with
`<data name="save" xml:space="preserve"><value>Save</value><comment>Optional note</comment></data>`.
Only absent type or `System.String` (optionally assembly-qualified) is accepted.
Standard reader/writer/version/resmimetype headers and xsd/xs schema trees are inert
metadata; nothing is instantiated or loaded from them. Values and comments preserve
whitespace, with XML newline normalization. Translator comments are available through
`Catalog::translator_comment`; these adapters do not provide a resource writer.

Both string adapters support text, CDATA, predefined/numeric XML entities, and
`{{` / `}}` for literal braces. Other placeholders, alignment, format specifiers,
plural expressions, objects, binary data, file references, unknown elements/attributes,
DTDs, and processing instructions are rejected. XML declarations must specify version
1.0 and UTF-8 if an encoding is given. Inputs are limited to 64 KiB per file, 16
nesting levels, and 2,048 elements. No external entity/schema resolution takes place.
The operation-count examples deliberately use a neutral count label instead of
pretending to translate Fluent plural branches into plain strings.

English must contain every known message. French may omit messages with diagnostic
English fallback; unknown or duplicate IDs and empty values fail validation. The
whole pair is validated before publication; errors retain the previous catalog.
Fixed English/French filenames are the initial proof: arbitrary locale discovery,
culture-parent chains, UTF-16 RESX, general .NET formatting, and resource round trips
remain unsupported. Existing synchronous read and multi-file generation limitations
also apply. Automated fixtures verify these formats; the earlier live desktop/PTY
observations used Fluent and do not establish fresh live evidence for XML/RESX.


### Shared Style-Guide Specimen

Pass `--specimen` to either interactive host to replace the project workflow with
`src/specimen.rs`, a separate consumer of the same View/Control/Intent vocabulary.
No specimen drawing code is added to either renderer. The default project consumer
and automation contract are unchanged; `--extended` only affects the project consumer.

```powershell
cargo run -p rustlibrary-corpus-ui --features desktop --bin ui-desktop --locked -- --specimen
cargo run -p rustlibrary-corpus-ui --features terminal --bin ui-terminal --locked -- --specimen
```

The specimen exposes compact/comfortable density, reading/fill width, all four current
control types, selection, a long-label case, a validation status, disabled action,
fixed 45% progress, cancellation, and confirmation acceptance/dismissal. All effects
are deterministic and in memory; no worker runs for this consumer. Confirmation
acceptance increments a specimen counter rather than saving project settings. Closing
exits the specimen without a dirty-project prompt. Draft text survives state and
layout changes. Progress and validation are selected demonstrations, not background
work or actual field validation. Current vocabulary has only a plain status string;
severity-specific validation styling and disabled text/toggle controls are not yet
represented and are not implied by this specimen.

Existing theme/catalog options and F5–F9 shortcuts work in both hosts. Sample labels,
messages, and dialogs use the existing localized contract; specimen configuration
labels and the title prefix remain English. RTL remains deferred. The larger control
collection deliberately exercises body scrolling; Tab reaches off-screen controls.

Input-driven tests use egui widget events and terminal key events to edit, change
density, select progress, cancel, and accept a confirmation, then compare draft,
counter, status, and layout state. A narrow terminal check verifies the edited field
remains visible. This is an initial specimen, not a complete visual/accessibility
coverage matrix or proof of every viewport/theme/locale combination.

Specimen validation is recorded in [2026-12-10 evidence](evidence-2026-12-10.md).
