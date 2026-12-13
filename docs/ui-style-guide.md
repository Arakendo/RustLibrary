# RustLibrary UI Style Guide

Status: provisional, 2026-12-09. Scope: the unified-interface corpus and its next
iterations. These are working presentation conventions, not a supported toolkit
API or backend acceptance decision. [Implementation plan](plans/unified-rust-application-interface.md)
and [corpus evidence](../corpus/campaigns/unified-application-interface/README.md).

## Principles

Give content room to breathe. Keep related labels and controls together, separate
workflow sections, and distinguish actions from explanatory text. Define the
meaning and order once; map spacing to each renderer's units. Layout must not
change validation, availability, confirmation, or domain effects.

Use a small spacing scale: 4, 8, 12, 16, 20, 24, and 32 logical desktop points.
These are logical points, not physical screen pixels. Avoid scattered widget-local
numbers. Incubate tokens in the desktop adapter before extracting a public theme API.

## Initial Desktop Tokens

| Purpose | Comfortable | Compact |
| --- | --- | --- |
| Page inset on each side | 20 | 12 |
| Dialog inset on each side | 24 | 16 |
| Vertical item gap | 12 | 8 |
| Horizontal action gap | 12 | 12 |
| Additional gap before dialog actions | 12 | 8 |
| Body text size | 16 | 14 |
| Heading size | 24 | 24 |
| Button text size | 14 | 14 |
| Action minimum height | 36 | 32 |
| Action minimum width | 96 | 96 |
| Button internal padding, horizontal / vertical | 12 / 8 | 12 / 8 |

These values describe the current experiment. Label-to-field grouping, secondary
headings, and dense data layouts need separate visual review before becoming rules.

## Forms And Choices

Align field edges and use a readable form width (560 points by default). Keep page
padding even when the form is narrower than its window. Let the page scroll when
height is limited; do not shrink text or touch targets to force everything onscreen.
Wrap action groups on narrow windows without changing their shared order.

Show lists of up to five choices directly in the form. Longer lists may use a
bounded scroll region. Never give a three-option choice an unnecessary nested
scrollbar. Selection must remain recognizable without relying on color alone;
accessible selected-state reporting and keyboard focus need continuing review.

Scrollbars must reserve a gutter and never cover text fields or action hit areas.
The desktop uses a solid 10-point scrollbar with an 8-point inner gap; the gutter
is included in the form's preferred width. Small choice lists still remain inline.

## Anchoring And Docking (Initial Experiment)

Use WinForms-style resize relationships as inspiration, expressed relative to the
parent container rather than physical screen coordinates. Candidate hints include
start/end/center/stretch alignment, minimum/preferred/maximum size, and docked
header/body/footer regions. Keep these outside command and validation semantics.

The initial desktop layout experiment keeps the heading at the top, trailing
actions/status at the bottom, and lets the body fill remaining space and scroll.
A shared dock_actions preference enables this mapping; it is enabled by default. Stretch text fields between
the body's left/right insets; wrap actions when width is limited. Preserve semantic
order and keyboard traversal across regions. A short viewport must have an explicit
fallback (for example, whole-page scrolling) so docked content cannot make the body
unreachable. Terminal mapping should use cells and stacked regions as needed.

Before adding public anchor flags, test resize, long translations, wrapped actions,
focus visibility, scroll-to-focused-field, modal bounds, and minimum-size fallback
in both renderers. The desktop docks only the trailing contiguous action group, preserving control
order; earlier actions remain in the body. It reserves footer space using current
font metrics, action labels, status wrapping, and progress. If fewer than 96 logical
points remain for the body, or the content width is under 240 points, it falls back
to whole-page scrolling. Terminal retains its fixed title/status and stacked controls.
General per-widget anchor flags, arbitrary regions, and full localization/RTL layout
remain proposed rather than implemented.

### RTL Anchor Mirroring (Planned)

Prefer logical Start/End anchors for forms: Start resolves to left in LTR and right
in RTL, with End resolving oppositely. Physical Left/Right anchors remain physical
by default. A proposed mirror_in_rtl boolean defaults to false; when enabled it
swaps physical horizontal bindings and associated margins/offsets in RTL. Resolve
logical anchors once, without applying that flag again.

Direction inherits from the parent container unless explicitly overridden by LTR or
RTL; the root uses the application's direction/locale policy. Top, bottom, and center
remain unchanged. Both-edge stretching stays stretched; opted-in asymmetric left/right
offsets exchange sides. This does not implicitly reverse action order, tab traversal,
text, icons, or unrelated container padding.

This behavior is future work. Add paired LTR/RTL specimen cases, nested overrides,
asymmetric spacing, resizing, scrolling, and live direction changes before accepting
it. Preserve stable IDs, focused edits, selection, and operation state. Text shaping,
bidirectional text, alignment, icons, and accessibility still require separate tests.
See the [anchor contract and deferred checklist](plans/unified-rust-application-interface.md#direction-aware-anchors-planned-not-implemented).

## Confirmation Dialogs

Center the modal and dim the background. Apply the same typography and button
metrics as the form explicitly: separate egui UI roots do not inherit local styles.
Use a target content width of 360 points, bounded by available viewport width.
Allow messages and actions to wrap. Dialog insets are separate from content width.

Use a title, explanatory message, then a visibly separated action group. Keep
explicit action labels such as Keep editing and Discard and close. Escape dismisses
without executing the action; backdrop clicks do not answer the decision. Preserve
shared action order. Focus return, focus cycling, long translations, very short
windows, and screen-reader announcements remain acceptance checks, not guarantees.

## Terminal Mapping

Desktop points are not terminal cells. Preserve semantic order, labels, selection,
availability, and decisions. Use borders, indentation, and blank rows when space
permits. Compact terminals may omit optional blank rows and stack actions. Keep
focused content visible and retain the explicit minimum-size message. This revision
changes desktop styling only; further terminal spacing changes require PTY review.

## Color And Accessibility

Continue using the backend theme for now. No custom palette or contrast certification
is established here. Errors, disabled states, progress, selection, and keyboard focus
need readable text or structural cues in addition to color. Review dark and light
themes, DPI scaling, keyboard-only use, and screen-reader output before claiming
accessibility support. Do not hide unavailable actions merely to simplify layout.

## User-Editable Themes (Initial Corpus Proof)

The corpus now has an initial typed TOML model with built-in defaults and one
override file, explicit F5 reload, and F6 reset. See the [theme proof](../corpus/campaigns/unified-application-interface/README.md#editable-theme-proof)
for implemented properties and limitations. Separate application/user layers remain
planned, with precedence of built-in defaults, application settings, then user overrides. Semantic color roles include background, surface, text, muted, accent,
error, and focus. Keep desktop logical-point dimensions separate from terminal
cells and color capabilities. The following matches the initial corpus schema,
which is experimental rather than a stable public format:

~~~toml
schema_version = 1

[colors]
background = "#181818"
surface = "#242424"
text = "#eeeeee"
accent = "#168aad"

[desktop.dialog]
padding = 24
content_width = 360

[desktop.button]
min_height = 36

[terminal]
border = "rounded"
~~~

CSS could later be an input syntax for the same tokens. Full CSS, browser layout,
and a general selector/cascade engine are not part of the initial plan. Validate
values and report unsupported properties. Failed reload retains the last valid theme;
initial failure uses built-in defaults. Distinguish schema/syntax errors, invalid
ranges, and usability warnings. Zero-sized text is an invalid range; syntactically
valid but unreadable color combinations merit explicit contrast warnings. Keep an
independent readable fallback diagnostic surface and a reset-to-defaults path.
Document thresholds before claiming accessibility conformance. A theme cannot change semantic behavior,
validation, required confirmation, or action availability.

## Localization And Layout (Initial Fluent Proof)

Use stable message IDs with arguments for every user-facing label, status, error,
confirmation, and accessibility description. Control IDs remain unchanged when text
changes. Plan catalog adapters for Fluent .ftl, string-only .resx, and a documented
versioned XML schema. Preserve translator comments and resource keys. File format
is an authoring concern, not a renderer concern; formatting remains adapter-aware.
See the [implementation contract](plans/unified-rust-application-interface.md#editable-themes-and-localization)
for placeholders, fallback, unsupported resources, and diagnostics.

Allow labels and messages to grow and actions to wrap; never shrink translated
text to preserve an English screenshot. Do not concatenate sentence fragments or
bake text into images. Locale-aware numbers, dates, and plurals need deliberate
formatting. Theme/locale switching must preserve drafts, selection, focus identity,
and operation ownership. Machine-readable output and error codes are not translated.

Prove the catalog contract with Fluent first, subject to dependency/MSRV validation.
The corpus now also includes bounded string-only .resx and versioned XML adapters.
Their explicit placeholder subsets do not provide Fluent plural semantics; see the
[format contract](../corpus/campaigns/unified-application-interface/README.md#string-resource-format-contract).

Start validation with English, a second real locale, and expanded/accented
pseudolocalization. Font coverage, shaping, bidi/RTL layout, IME, terminal cell width,
and screen-reader behavior require separate platform evidence. A translation file
alone does not establish language support. The corpus now resolves application
messages through bundled English/French Fluent catalogs and an expanded pseudo-locale.
F7 switches language without replacing application state. External Fluent pairs now load from --catalog-dir with F8 reload and F9 bundled
reset; failures retain the previous presentation. XML/.resx use the same reload path. Broader argument types,
and generic host/help translation remain pending.
Theme reload and locale switching have separate real desktop and PTY observations,
documented in the corpus.

## Permanent Visual Specimen (Initial Corpus Implementation)

Maintain a dedicated corpus consumer as the living style guide. Author it with the
same shared application vocabulary used by ordinary consumers and run it through
both generic renderers. Do not create independent egui and Ratatui showcase apps.
The existing project configuration consumer remains the workflow example.

Include all supported controls, density variants, disabled/error states, selection,
focus, dialogs, progress, theme roles, expanded translations, and narrow/short
viewports. Add a specimen case whenever the vocabulary grows. Use deterministic
mock state and effects. Keep theme, locale, density, dimensions, and expected
semantic observations reproducible; screenshots complement input-based regression
checks and do not replace them. Surface missing vocabulary rather than adding
renderer-specific special cases for the showcase.

## Review Checklist

- Inspect baseline and extended forms, plus Save and Close confirmations.
- Check comfortable and compact layouts, narrow width, and short height.
- Check readable labels, wrapping, clipping, scrolling, and button hit areas.
- Exercise Escape, Tab/Shift-Tab, explicit confirmation, and focus return.
- Re-run semantic parity scenarios when styling changes widget arrangement.
- Record actual screenshots/window observations separately from harness results.
- Check expanded translations, missing-message fallback, and format/argument errors.
- Switch theme/locale during editing and work without losing drafts or focus identity.
- Verify malformed theme reload keeps the previous appearance and reports an error.
- Check XML/.resx simple-message equivalence and Fluent-specific plural behavior.

The next refinements are tighter label/control grouping, explicit focus treatment,
status/error styling, and the permanent shared-definition specimen described above.


The initial shared specimen is available in both corpus hosts through `--specimen`.
See its [usage and coverage](../corpus/campaigns/unified-application-interface/README.md#shared-style-guide-specimen).
It uses the same generic renderers as project configuration and provides deterministic
state and layout selectors. Specimen control labels are currently English, while
sample content uses the selected catalog. Severity styling, disabled input fields,
and broader visual/locale/resize coverage remain follow-up work.
