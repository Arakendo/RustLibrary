# ADR-0003 Experimental shared UI crates

| Field | Value |
| --- | --- |
| Status | Accepted for experimental path dependencies |
| Date | 2026-12-17 |
| Decision owners | RustLibrary maintainers |
| Related request | [RL-KASEKI-001](../CRs/Kaseki/RL-KASEKI-001-response.md) |

## Context

Two generated browsers require the same navigation, inspection, paged results
and confirmation behavior. A single corpus package makes consumers inherit
the fixtures and application-specific dependencies.

## Decision

Extract the view model, intent batching, table state and optional TOML theme
support into rustlibrary-ui. Keep the default core dependency-free.
Place egui rendering and Ratatui input and drawing in separate packages.
Keep all three unpublished, on Rust 1.85, available by local path.

Hosts own event loops, clipboard delivery, fonts and terminal cleanup.
Consumers own authorization, disclosure, stale response checks, confirmation
validity and effects. Corpus applications retain their definitions, test
workflows, CLI syntax, catalog loaders and host configuration.

## Consequences

Consumers can use the core alone and choose either or both renderers.
Each adapter exposes version-specific toolkit types. Consumers must align
those versions. Some hints remain English only. API stability, production
integration and publishing require separate review.

## Alternatives considered

A single package with both hosts would add a windowing dependency to
terminal consumers. Keeping copies in each application would duplicate the
focus and identity rules that the transfer tests exercise.

## Validation

Run both generated consumers with the same build and compare intent,
selection, refusal and mock effect observations. Keep tests of the core
without features and independent renderer builds. See the
[Windows evidence](../../corpus/campaigns/unified-application-interface/evidence-2026-12-17.md#extracted-crates-and-paired-windows-run).
