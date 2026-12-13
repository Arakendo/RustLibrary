# Rust Application Installer

| Field | Value |
| --- | --- |
| Status | Draft proposal; implementation not started |
| Authority | Actionable intent, not an accepted architecture |
| Owner | RustLibrary maintainers |
| Created | 2026-12-08 |
| Last updated | 2026-12-08 |
| Target milestone | Corpus proof, then a Windows installer MVP |

## Problem And Evidence

Build a reusable Rust toolkit for authoring, building, and running application
installers, with an InstallShield-like product direction: developers describe a
product and its components, produce distributable setup artifacts, and give users
a coherent install, upgrade, repair, and uninstall experience.

"Rust application installer" means the tooling is implemented primarily in Rust.
It should package already-built applications written in Rust, .NET, C++, or other
languages without requiring those applications to adopt a Rust runtime or SDK.

RustLibrary already provides resource bundles, native directory adapters, IDs,
text codecs, and a corpus for executable consumer evidence. None currently provides
installer ownership, deployment registration, elevation, durable recovery, or
package authentication. The native adapter's new-directory export and explicit
partial-output errors are not an installer transaction engine.

The current development constraint is corpus-first validation. Actual production
RustEditor integration is deferred; use synthetic applications and disposable
test machines for installer evidence. This document creates a plan only.

## Goals

- Offer a versioned, declarative installer project with a reproducible build CLI.
- Package applications, assets, optional features, shortcuts, and supported OS
  registration through explicit platform capabilities.
- Separate the developer's authoring experience from the end user's setup wizard.
- Share validation and planning between interactive and unattended installation.
- Support the full product lifecycle: first install, upgrade, repair, and uninstall.
- Make payload ownership, configuration preservation, failure recovery, and
  unsupported operations observable and testable.
- Expose useful reusable crates that applications and alternative authoring tools
  can consume independently.
- Keep signing credentials and privileged operations outside ordinary project
  files and unprivileged authoring processes.

## Non-Goals

- Complete feature parity with InstallShield in the first release.
- Reimplementing Windows Installer, inventing cryptographic primitives, or writing
  a cross-platform package manager before proving a narrow consumer workflow.
- Building application binaries, replacing Cargo/MSBuild, or compiling user code.
- Automatic updates, background agents, binary delta patches, remote deployment,
  and prerequisite downloading in the MVP.
- Arbitrary script/custom-action execution, kernel drivers, services, COM
  registration, or system-wide file associations in the first lifecycle proof.
- Migrating or installing the actual production RustEditor during this plan.
- Promising rollback for irreversible external changes or user-data migrations.

## Proposed Product Shape

Two experiences should compose the same project model:

1. **Authoring:** CLI first, then a desktop project editor with component selection,
   destination mapping, feature trees, wizard configuration, validation, and build
   diagnostics. The desktop authoring tool must save ordinary reviewable project
   files and must not contain a second packaging engine.
2. **End-user setup:** a small install/maintenance wizard, plus unattended execution,
   with progress, cancellation, actionable errors, and a clear completion state.

The long-term deliverable may include a setup executable/bootstrapper, native
packages, an authoring application, and reusable crates. The MVP selects one
backend and artifact route rather than implementing all of them at once.

### Proposed First Scope

Start with Windows x64, an offline desktop application bundle, per-user installation,
a declared executable entry point, one optional feature, one shortcut, and native
installed-product registration. Prove first install, upgrade, repair, and uninstall
before adding machine-wide scope or a polished authoring GUI.

Windows version support, signing/distribution requirements, and the minimum Rust
version must be chosen and recorded during Slice 0. Existing RustLibrary MSRV is a
starting constraint, not evidence that every future platform dependency supports it.

macOS and Linux remain future backend work. Preserve platform-neutral project
concepts, but do not pretend elevation, services, package identity, or installation
roots have identical behavior across operating systems.

## Backend Decision To Resolve First

Evaluate Windows Installer/MSI as the first production backend, with Rust owning
authoring, validation, and orchestration. Windows Installer already provides native
installation/configuration and package management facilities.
[Microsoft Windows Installer documentation](https://learn.microsoft.com/en-us/windows/win32/msi/windows-installer-portal)

Evaluate MSIX against the selected sample application's requirements as a separate
route. MSIX uses Windows package identity and package-managed installation/removal;
packaging model and distribution channel are distinct choices.
[Microsoft MSIX overview](https://learn.microsoft.com/en-us/windows/msix/overview)

A custom Rust setup executable that directly mutates the machine is an alternative,
not the default assumption. It carries ownership of durable journals, recovery,
privilege boundaries, file-in-use handling, and native registration. It must earn
that complexity through requirements the selected native backend cannot satisfy.

Slice 0 should produce a concrete comparison using the same tiny application:

| Candidate | Evidence required before selection |
| --- | --- |
| Rust authoring with MSI emission/backend | Build-tool dependencies and licensing; feature mapping; install/upgrade/repair/uninstall; native registration; signing route |
| Rust authoring with MSIX packaging | Application compatibility; identity and signing; install scope; feature model; update and data-preservation behavior |
| Custom Rust executor and setup artifact | Necessity beyond native backends; durable recovery proof; privilege isolation; ownership receipts; substantially larger maintenance scope |

Choose one initial backend in a new ADR after the corpus spike. Do not create a
generic backend API that merely hides unproven differences. A native backend owns
its deployment transaction; the Rust layer must not introduce a competing journal
for those same machine mutations. Any bootstrapper-owned operations outside that
transaction need their own explicit recovery contract.

## Ownership And Boundaries

Provisional component names below describe boundaries, not committed crate names.
Split crates only when a slice establishes an independently useful contract.

| Component | Owns | Must not own |
| --- | --- | --- |
| Installer project/model | Schema, product/component identity, versions, targets, features, validation | Host mutation or UI state |
| Package builder | File inventory, payload assembly, deterministic metadata, backend emission | Signing secrets or installation execution |
| Planner | Feature resolution, preconditions, capability checks, previewable operations | Hidden effects during validation |
| Platform backend | Native artifact mapping, lifecycle operations, registration, privilege boundary | Application business logic or authoring UI |
| Runtime/orchestrator | Verified-input handoff, progress/cancellation, maintenance commands, outcomes | A second native package database |
| Setup UI | End-user choices, accessibility, progress, consent and errors | Bypassing the planner or backend |
| Authoring CLI/GUI | Project editing, diagnostics, build and inspect workflows | A separate project schema or packaging implementation |
| Corpus consumers | Synthetic apps, failure injection, independent machine-state observations | Production product deployment |

Allowed dependency direction: authoring/setup surfaces -> model/planner/runtime ->
selected backend and narrow shared utilities. Backend-independent model code must
not depend on platform SDKs or a UI framework.

Reuse resource-store for bounded metadata/assets where useful; large installer
payloads should be streamed rather than forced through its in-memory budgets.
The native resource adapter is suitable for trusted fixture preparation, not
privileged archive extraction or adversarial installation confinement. ULIDs may
identify build sessions and operations, but must not replace stable product,
component, or upgrade-family identities.

Relevant existing boundaries are [ADR-0001](../adr/ADR-0001-resource-store.md) and
[ADR-0002](../adr/ADR-0002-native-resource-adapter.md). This proposal does not change
either decision. Accepted installer boundaries should become their own ADR and
current design before production implementation.

## Project And Artifact Contracts

Define a schema with these concepts before fixing a serialization format:

- Schema version, stable product/upgrade-family ID, publisher, display name,
  application version, target OS/architecture, and chosen install scope.
- Components with stable IDs, source inputs, destination-relative paths, feature
  membership, entry points, and explicit dependencies.
- Declared installer-owned files versus user-owned configuration and documents.
- Shortcut and registration requests expressed as validated platform capabilities.
- License text, localization resources, default destination policy, and allowed
  user choices.
- Explicit package limits: file count, expanded bytes, per-file size, path depth,
  metadata size, and permitted compression.
- Payload inventory and integrity metadata; authenticated manifest/payload binding,
  with unsupported schema or signing policy rejected before privileged execution.

The CLI should eventually support validate, build, inspect, and plan operations.
Exact commands and flags are Slice 1 deliverables. Inspection and dry-run planning
must not create installation directories, write registration, or request elevation.

Unsigned build inputs should produce deterministic inventory and payload ordering.
Signed/timestamped distribution artifacts may differ; document which outputs are
reproducible rather than claiming every signed byte is deterministic.

Application versions and native package versions may follow different rules.
Specify comparison and mapping, upgrade-family compatibility, downgrade policy,
and behavior when the same version is rebuilt. Never infer identity from a display
name or decide update ordering through filename sorting.

## Lifecycle, Ownership, And Recovery

### Install

Validate project and payload trust, resolve features, inspect actual installed
state, check target architecture/scope, disk space and conflicts, then produce a
plan. Obtain any required elevation only for the minimal execution stage. Recheck
security-sensitive preconditions at execution; a prior dry run is not authority
to mutate an arbitrarily changed machine.

Record completion only after the selected backend has committed. Report distinct
outcomes for success, cancelled with no changes, recovered failure, incomplete
recovery requiring intervention, and deferred completion/reboot where supported.

### Upgrade And Repair

Resolve upgrades by stable product identity. Capture which files and registrations
the previous version owns. Preserve user-created files and configuration by default.
Make modified installed-file handling explicit: preserve/report, repair from trusted
payload, or a separately authorized reset policy.

Repair validates inventory and restores supported missing/damaged installer-owned
resources from a verified source. It must not silently repair from an untrusted
network location or use display names to match an installation.

A failed upgrade must either restore the supported previous state or expose a
specific incomplete-recovery outcome. Treat schema/data migrations as separate,
potentially irreversible operations; exclude them from the first upgrade proof.

### Uninstall

Remove only resources owned by the installation and still matching the ownership
policy. Keep user data by default. Never recursively delete a selected root merely
because it was once an install directory. Shared resources and independently
modified registrations require explicit ownership/conflict handling.

Ensure the maintenance entry point remains usable after the original setup file
is moved or removed; decide backend registration and verified payload/cache
requirements during the first lifecycle slice.

### Failure Model

Enumerate cancellation, process termination, disk-full, locked files, concurrent
installers, loss of privilege, corrupted cached payloads, and machine restart.
Distinguish transient progress from durable installed state. If using a custom
executor, recovery records need durable ordering, protected storage, operation
identity, restart detection, and idempotent compensation.

Native rollback also has authoring constraints: Windows Installer custom actions
require additional rollback authoring. Therefore arbitrary custom actions are
excluded from the initial proof.
[Microsoft rollback documentation](https://learn.microsoft.com/en-us/windows/win32/msi/rollback-installation)

## Implementation Slices

### Slice 0: Requirements And Backend Corpus Spike

- **Change:** create a proposed installer corpus campaign and a harmless synthetic
  application with version 1/version 2, a config file, and an optional resource.
  Evaluate the backend routes above; record Windows support and dependency policy.
- **Validation:** build and inspect a sample package; demonstrate basic install and
  uninstall in a disposable Windows VM; record native artifacts and observations.
- **Exit criteria:** one selected first backend, an accepted boundary ADR, explicit
  unsupported cases, and a scoped MVP. No real production application is touched.

### Slice 1: Versioned Project Model And Authoring CLI

- **Change:** implement schema parsing, stable IDs, component/feature dependencies,
  path rules, platform capabilities, and structured diagnostics.
- **Validation:** valid/invalid project corpus, dependency cycles, duplicate IDs,
  destination collisions, unsupported platforms, and dry-run no-side-effect checks.
- **Exit criteria:** a project can be validated and inspected headlessly; malformed
  or unsupported intent fails before packaging or host changes.

### Slice 2: Deterministic Package Build And Trust Boundary

- **Change:** map the project to the selected backend, stream payload assembly,
  emit inventory/provenance, and integrate external signing without storing keys.
- **Validation:** repeated unsigned builds, missing/changing inputs, corrupted
  payloads, invalid signatures, truncated metadata, path traversal, destination
  aliases, and decompression limits.
- **Exit criteria:** an inspectable offline artifact with documented trust policy;
  tampering is detected before execution. No custom cryptography is introduced.

### Slice 3: Headless Per-User Lifecycle

- **Change:** install, query installed state, repair, and uninstall the synthetic
  application through the chosen backend. Add ownership and preservation rules.
- **Validation:** clean install, repeat install, missing payload repair, user-added
  files, modified configuration, uninstall from the maintenance entry point, and
  conflicts with an existing unrelated destination.
- **Exit criteria:** native installed-state observations match expected ownership;
  user data survives supported maintenance operations.

### Slice 4: Upgrade, Cancellation, And Recovery

- **Change:** implement version transitions, conflict outcomes, concurrency control,
  cancellation points, and the selected backend's recovery integration.
- **Validation:** version 1 -> version 2, downgrade rejection, failed upgrades,
  process interruption at mutation boundaries, locked files, disk exhaustion, and
  restart recovery. Observe files and registrations independently of runtime logs.
- **Exit criteria:** every injected failure reaches a documented terminal/recoverable
  state; the tool never reports success while required operations remain incomplete.

### Slice 5: End-User Setup Wizard And Unattended Parity

- **Change:** add welcome/license, destination, feature selection, review, progress,
  completion, and maintenance flows over the same runtime. Select a Rust UI approach
  based on a tested accessibility/platform spike rather than preference alone.
- **Validation:** keyboard and screen-reader use, high-DPI layout, localization,
  cancellation, actionable error messages, and interactive/unattended plan parity.
- **Exit criteria:** a distributable setup experience with documented command-line
  options, exit outcomes, logs, and no duplicated installation logic.

### Slice 6: Distribution Readiness

- **Change:** finish signing/publisher verification, clean-machine smoke tests,
  artifact provenance, maintenance documentation, compatibility scope, and examples.
- **Validation:** launch and install on supported clean VM images; verify publisher,
  registration, uninstall, and offline behavior without developer tools present.
- **Exit criteria:** the Windows MVP completion checklist below passes. Record known
  limitations and release evidence; no registry publication is implied by this plan.

### Later Slices

A visual authoring studio, machine-wide installation/elevation, prerequisite bundles,
ARM64, services/associations, macOS/Linux backends, auto-update feeds, and delta updates
are follow-on work. Each needs its own consumer requirements and corpus evidence.
If a branded self-contained setup executable is required, select and prove its
bootstrapper boundary without assuming it replaces native package lifecycle handling.

## Corpus And Validation Strategy

Proposed location: corpus/campaigns/rust-application-installer/. Use its own synthetic
payloads and evidence; do not turn the RustEditor campaign into an installer test
against the actual editor.

Keep schema, planning, archive-validation, and recovery-state-machine tests in the
owning crates. Use corpus consumers to test composition and machine-level effects.
A mocked backend can exercise failure ordering but does not prove native recovery.

Run pure tests on ordinary CI hosts. Run registration, elevation, reboot, file-in-use,
and failure-recovery scenarios on disposable VM snapshots or dedicated isolated
runners. Tests must identify and verify their owned targets before mutation and
cleanup. Never install into the developer's real product directories.

Capture artifact digest, source commit, toolchain/backend versions, OS image,
install scope, scenario, before/after machine-state observations, exit outcome,
and recovery result. Redact personal paths, credentials, and secrets. Preserve
failed-run evidence rather than rewriting reports to show a clean result.

Existing commands remain useful for workspace regression:

    cargo test --workspace --all-targets --locked
    cargo test --workspace --doc --locked
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo fmt --all -- --check

No installer crate, executable, VM harness, or installer-specific command exists
yet. Add exact commands to this plan as each slice lands.

## Risks And Unsupported Cases

| Risk or unsupported case | Mitigation or diagnostic |
| --- | --- |
| Scope expands into an InstallShield clone | Ship one backend and one lifecycle before authoring studio or platform breadth |
| Conflicting native and custom installed state | Keep one authoritative owner per mutation; record backend boundary in ADR |
| Traversal, reparse points, links, or path aliases | Platform-specific extraction/execution confinement; do not reuse trusted-tree adapter as a security boundary |
| Unsafe elevation or changed input after validation | Minimal privileged executor, authenticated inputs, protected handoff, execution-time checks |
| Interrupted install or full disk | Backend recovery evidence, explicit incomplete-recovery outcomes, space/recovery budget |
| User data deleted during maintenance | Ownership inventory and preservation policy; no blanket recursive uninstall |
| Locked application files | Detect and report supported defer/retry/reboot behavior; no silent force termination |
| Simultaneous installers | Product/scope-aware coordination and stale-state detection |
| Unknown backend/tool licensing or availability | Inventory build/runtime dependencies during Slice 0; record redistribution constraints |
| Excessive payload memory usage | Streaming package processing and bounded parsing; finite limits in malformed-input tests |
| Cross-platform facade hides semantic differences | Capability-based rejection; native backends validated independently |

## Open Decisions

- First backend: MSI, MSIX, or justified custom runtime; required external tooling.
- Supported Windows versions, architectures, and per-user versus machine scope.
- TOML/JSON/other project representation and schema migration policy.
- Distribution artifact: native package, setup executable, or a tested combination.
- Signing policy, publisher trust, timestamping, and development-test credentials.
- Maintenance payload retention, repair-source availability, and cache ownership.
- Setup/authoring GUI framework and accessibility requirements.
- Whether a future update client belongs in this project or a separate toolkit crate.

The proposed defaults above keep work actionable without presenting these choices
as accepted decisions. Resolve the backend and trust boundary before implementing
privileged deployment behavior.

## Completion Criteria

- [ ] Slice 0 selects a backend and records the accepted ownership/trust boundaries.
- [ ] A versioned installer project builds a supported offline artifact.
- [ ] The synthetic application installs, upgrades, repairs, and uninstalls.
- [ ] Empty folders, feature choices, shortcuts, and registration match the plan.
- [ ] User data and unrelated resources survive maintenance.
- [ ] Invalid/tampered inputs fail before installation changes.
- [ ] Failure, cancellation, and restart outcomes are demonstrated on isolated hosts.
- [ ] Interactive and unattended flows use the same validated project and runtime.
- [ ] Clean-machine and accessibility evidence support the advertised MVP scope.
- [ ] Documentation, supported-platform matrix, examples, and release evidence exist.
- [ ] Production RustEditor integration remains deferred unless separately requested.

## References

- [Planning conventions](README.md)
- [Resource-store boundary](../adr/ADR-0001-resource-store.md)
- [Native adapter limitations](../adr/ADR-0002-native-resource-adapter.md)
- [Testing strategy](../testing-strategy.md)
- [Corpus conventions](../../corpus/README.md)
- [Microsoft Windows Installer](https://learn.microsoft.com/en-us/windows/win32/msi/windows-installer-portal)
- [Microsoft MSIX overview](https://learn.microsoft.com/en-us/windows/msix/overview)
- [Microsoft rollback installation](https://learn.microsoft.com/en-us/windows/win32/msi/rollback-installation)

External references were checked on 2026-12-08. They establish platform context,
not a dependency selection or a claim of compatibility with a commercial product.
