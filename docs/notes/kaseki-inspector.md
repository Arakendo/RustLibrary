# Kaseki as a third interface consumer

| Field | Value |
| --- | --- |
| Status | Active |
| Authority | Observational evidence |
| Author | Kaseki engineering |
| Started / last updated | 2026-12-17 |

## Question and context

Can an external read-only consumer reuse the [UI campaign](../../corpus/campaigns/unified-application-interface/)
without changing either renderer? Kaseki commit
`1987e67a19accb41bd5be6b7fce564462a129ad8`, directory
`corpus/campaigns/rustlibrary-inspector`, exercised RustLibrary
`c4b6faf22913b7691f15b11dcbdcc30b0d7a4e6d` on Windows.

## Method and evidence

One synthetic snapshot supplied five investigation revisions and seven
sample transactions. A single Rust definition rendered controls through
both adapters and resolved automation requests through the same intents.
All 15 JSON selections matched across the combined and headless builds.
A pointer harness and terminal buffer tested sample selection. An 80 by
24 pseudo-terminal showed both outcomes. The native window opened and
closed cleanly after the host let native close proceed immediately for
an immutable view. The earlier deferred close test left a hidden process
running. That observation alone does not isolate the cause.

## Findings and next step

The consumer bypassed the two-variant Application enum with small hosts.
The adapters needed no source changes. Both hosts supplied separate
presentation code for the same read-only evidence rows. The fixed TUI
status region reserves space for idle progress and leaves little space
for results. Try a shared selectable label/value section with copyable
digests and wrapping, explicit reserved regions and optional progress.
Exercise it at 80 by 24 and with long unbroken identifiers. Consider a
consumer-neutral host interface if another integration needs one.

## Uncertainties

No real user evaluation, editable workflow, accessibility qualification
or support decision followed. Keep these observations with the
[unified interface plan](../plans/unified-rust-application-interface.md).
