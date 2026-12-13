# Rust Licensing Server And Client SDK

| Field | Value |
| --- | --- |
| Status | Draft proposal; implementation not started |
| Authority | Actionable intent, not an accepted architecture |
| Owner | RustLibrary maintainers |
| Created | 2026-12-08 |
| Last updated | 2026-12-08 |
| Target milestone | Corpus proof, then an activation and offline-lease MVP |

## Problem And Evidence

Create a reusable licensing system for applications consuming RustLibrary:
a server issues and manages entitlements, a Rust SDK verifies and renews them,
and each application decides how its licensed features behave.

The system should support commercial desktop products without every application
reimplementing activation, signature verification, expiration policy, device limits,
offline operation, or licensing diagnostics. It should remain separate from the
[application installer](rust-application-installer.md), with optional integration.

Licensing does not fundamentally depend on obfuscation. Cryptographic verification
addresses forged or altered entitlements; server policy controls issuance and
server-hosted capabilities. A user controlling a desktop machine may still modify
the executable to ignore local checks. Obfuscation can raise reverse-engineering
cost but cannot remove that limitation.
[OWASP obfuscation guidance](https://mas.owasp.org/MASTG-KNOW-0111/)

The current development scope is corpus-first validation. Use synthetic products,
customers, devices, and signing keys. Do not integrate with or modify production
RustEditor, deploy a service, or collect real customer data as part of this plan.

## Goals

- Provide a versioned entitlement model and independently usable Rust verification
  core, network client, and license-server application.
- Support online activation with renewable, bounded offline access.
- Support product/feature entitlements, expiration, activation limits, deactivation,
  and explicit device transfer.
- Keep signing private keys on the server; applications receive verification keys
  and scoped activation credentials, never an issuer-wide secret.
- Make issuance, renewal, revocation, concurrency, and retry behavior testable.
- Return structured licensing states so applications can preserve user work and
  explain outages, expiry, and recovery without interpreting string messages.
- Keep account administration, billing, signing, and application feature policy
  behind separate ownership and authorization boundaries.
- Build a corpus that demonstrates both supported behavior and unavoidable limits.

## Non-Goals

- Unbreakable DRM, proof that a client binary is unmodified, or preventing all
  copying on a user-controlled machine.
- Designing cryptographic algorithms or relying on embedded shared secrets.
- Floating/concurrent seat licensing, air-gapped issuance, customer-hosted license
  servers, hardware dongles, or platform attestation in the MVP.
- Payment processing, a full subscription storefront, or a public developer portal.
- An obfuscator, anti-debugging framework, or application protection packer.
- Modifying production RustEditor or its existing resource/licensing systems.
- Deleting, encrypting, corrupting, or withholding existing customer documents
  because activation or renewal failed.

## Proposed MVP

One issuer-operated server, one synthetic product, a small feature set,
activation-count limits, and a Rust client that obtains and caches a signed
offline lease. A minimal authenticated administration CLI creates entitlements,
revokes activations, and inspects audit history. A graphical admin portal is later.

Start with a fixed activation binding to a locally generated device key.
Where supported, store the private device key and activation credentials in OS
credential/key storage through a replaceable adapter. A software-backed key is
not proof of unique physical hardware: cloned machine state can clone identity.
Avoid a large opaque hardware fingerprint as the default customer identifier.

The server's entitlement database is authoritative for future issuance.
The verifier decides whether a presented signed lease is acceptable under its
trusted-key and time policy. These are related but separate state machines.

Lease duration, renewal interval, and offline allowance must be explicit policy,
not hidden constants. Illustrative corpus fixtures may use a 72-hour lease with a
24-hour renewal target; those numbers are examples, not an accepted product policy.

## Ownership And Boundaries

Names below are provisional until their contracts are demonstrated.

| Component | Owns | Must not own |
| --- | --- | --- |
| Licensing model/core crate | Claims, bounded parsing, signature verification, pure policy evaluation, typed outcomes | HTTP, databases, UI, private issuer keys |
| Licensing client crate | Activation/renewal protocol, retry scheduling, cache coordination, injected clock and credential adapters | Issuer administration or application feature implementation |
| Signing service boundary | Authorized signing requests, key IDs, algorithm policy, private-key access | Unchecked client-provided entitlement claims |
| License-server application | Entitlement records, activation accounting, lifecycle transitions, authorized issuance, audit events | Desktop UI decisions or trusting local feature checks |
| Persistence adapter | Transactions, uniqueness, idempotency, durable activation/lease state | Treating a cache as authoritative |
| Admin CLI/API | Authenticated operator workflows and scoped administration | Public activation credentials as administrative authority |
| Application consumer | Feature mapping, user messages, preserve-work behavior | Signature parsing or a duplicate issuer implementation |
| Corpus campaign | Synthetic clients, fake clocks, failure injection, independent observations | Production customer records or real signing material |

Allowed direction: application -> client -> verification core; server -> shared
model and selected persistence/signing adapters. Keep server-only secrets and
administration dependencies out of the distributable client closure.

Existing ULIDs may identify audit events and issuance operations, but are not
activation secrets, authentication credentials, or proof of authorization.
Resource-store can hold bounded fixture assets; its in-memory state does not
supply a durable licensing database or secure credential vault.

Server-hosted features must check authentication and entitlement server-side.
A client's assertion that it passed a local check is not authorization.
[MITRE CWE-602](https://cwe.mitre.org/data/definitions/602.html)

## Shared Crate Prerequisites And Candidate Coverage

This is a speculative dependency inventory, not a decision to create every crate
before starting licensing. Prefer maintained ecosystem implementations for crypto,
TLS, HTTP, database access, and serialization. Add RustLibrary wrappers only where
shared policy, safer defaults, provider substitution, or repeated consumer needs
justify a stable contract. A capability can initially be a module.

Names below are provisional. "MVP" means the capability is required, not that a
new standalone crate must implement it. Installer reuse refers to the proposed
installer, not an existing consumer.

### Existing Building Blocks

| Existing crate | Possible reuse | Explicit limit |
| --- | --- | --- |
| rustlibrary-ulid | Issuance, activation-event, build-session, and audit correlation IDs | IDs are not secret tokens, credentials, or cryptographic nonces |
| rustlibrary-resource-store | Bounded public test-key sets, fixture bundles, synthetic product assets | Not durable entitlement storage, a secret vault, or a permission boundary |
| rustlibrary-resource-store-fs | Trusted fixture import/export for corpus and build tooling | Not atomic credential persistence, privileged extraction, or hostile-path confinement |
| rustlibrary-text-codec | Explicit legacy text conversion at import edges | Signed bytes must never pass through implicit text conversion or normalization |
| rustlibrary-data-structures / rustlibrary-diff | Future authoring/admin tools and corpus consumers | No direct licensing-security prerequisite; do not add them to the verifier dependency closure |

### Candidate Shared Crates

| Provisional crate/capability | What it might cover | Priority and consumers |
| --- | --- | --- |
| rustlibrary-security | A small policy-facing facade: approved algorithms, typed public/secret key roles, security error categories, safe defaults | Optional facade; avoid a mandatory dependency on every security subsystem |
| rustlibrary-crypto | Hashing, signatures, authenticated encryption, key derivation, secure random generation through vetted providers | MVP signing/verification/randomness; encryption only for identified secret-data use cases; licensing and installer integrity |
| rustlibrary-signed-envelope | Bounded standard-envelope parsing, authenticated headers, schema/purpose/version checks, explicit trust/key selection | MVP signed leases; potentially signed manifests later, with distinct trust domains |
| rustlibrary-key-store | Key handles, public-key lookup, protected private-key operations, OS credential providers, remote KMS/HSM adapters, rotation metadata | MVP verification keys and credential storage; production signing provider before service deployment |
| rustlibrary-secret-types | Redacted Debug/display, controlled exposure, minimized cloning, best-effort zeroization and explicit secret serialization policy | MVP client/server hygiene; reuse a suitable existing secret-type library where possible |
| rustlibrary-auth | Scoped credentials, challenge/proof binding, enrollment authentication adapters, operator principal and permission checks | MVP enrollment/admin boundaries; keep entitlement policy in licensing, not generic authentication |
| rustlibrary-http-client | TLS-backed requests, connection/request timeouts, response limits, cancellation, retry classification, credential-safe redirects | MVP online client; possible future installer downloads |
| rustlibrary-service-support | Request limits, authenticated endpoint context, rate limiting, structured failures, correlation IDs, health hooks | MVP server composition; wrap framework integration only if reuse is demonstrated |
| rustlibrary-persistence | Transaction boundaries, migrations, optimistic concurrency, unique constraints, idempotency records, outbox/recovery patterns | MVP durable server state; use a real database provider, not an in-memory substitute |
| rustlibrary-clock | Injectable wall/monotonic clocks, skew policy helpers, deterministic test clocks | MVP expiry/renewal tests; no claim of tamperproof client time |
| rustlibrary-retry | Bounded exponential backoff, jitter, cancellation, retry budgets, operation-idempotency classification | MVP renewals and service recovery; may initially belong in the HTTP client |
| rustlibrary-audit | Structured security events, redaction, actor/subject/correlation context, sink adapters, retention hooks | MVP server audit; licensing and installer operations |
| rustlibrary-config | Typed validated configuration, secret references, environment/source precedence, policy versioning | MVP operational configuration; never treat untrusted client configuration as issuer policy |
| rustlibrary-atomic-file | Same-directory staged writes, cache replacement semantics, ownership/permissions, corruption recovery, durability options | MVP lease cache if file-backed; do not promise identical atomicity on every filesystem |
| rustlibrary-test-support | Fake clocks/transports, deterministic test-only entropy, fault schedules, isolated storage, parallel request barriers | Early corpus support; never selectable as production crypto or authentication defaults |

The licensing-core/client/server pieces remain product-domain components built
on these capabilities. "Shared" does not mean a generic library should know about
license tiers, customers, subscription pricing, or the installer's UI.

### Security And Cryptography: Likely Submodules

A SecurityTools-like family is plausible, but keep cryptographic primitives,
protocol validation, secret storage, and authentication separate enough that a
verification-only desktop client does not pull in private-key provisioning,
database drivers, or server administration.

| Capability | Candidate coverage | Boundary to preserve |
| --- | --- | --- |
| Digital signatures | Evaluate Ed25519 for a compact lease-signing profile; RSA-PSS where selected envelope, platform, or existing PKI interoperability requires it | Pick one explicit MVP profile; verification policy controls allowed algorithms and keys |
| RSA interoperability | Public/private key import/export in supported standard formats, size/padding policy, RSA-PSS signatures; RSA-OAEP only for a justified key-transport use case | No raw/textbook RSA, no arbitrary bulk-data encryption, and no "encrypt with the private key" licensing API |
| Authenticated symmetric encryption | AES-GCM or ChaCha20-Poly1305 for selected encrypted data/cache/envelope requirements; associated data for format/purpose/version binding | Safe nonce uniqueness and key lifecycle; reject altered ciphertext before exposing plaintext |
| Hashing and message authentication | SHA-256-family content digests, HMAC for genuinely shared-secret server-side protocols, constant-time verification through vetted implementations | A plain hash is not proof of publisher identity; a client-shipped shared MAC key is not issuer-only authority |
| Key derivation | HKDF-style derivation with explicit purposes/context; separation between signing, encryption, and authentication keys | Never reuse an issuer signing key as a general encryption secret |
| Password handling | A password-hashing provider such as Argon2id, only if local password authentication is actually chosen; bounded verification costs | Passwords are hashed, not reversibly encrypted; delegated identity may eliminate this prerequisite |
| Entropy and token generation | OS-backed cryptographic randomness, fallible key/nonce/token generation, format and length validation | Deterministic generators are test-only; ULIDs and timestamps do not replace entropy |
| Key formats and certificates | Bounded PEM/DER or envelope-required formats, strict key type/use checks; X.509 integration only when the selected protocol needs it | Importing a key or parsing a certificate does not establish trust by itself |

RSA-PSS is a signature scheme; RSA-OAEP is an encryption scheme. The RSA support
surface must expose that distinction rather than a generic RSA operation.
[RFC 8017](https://www.rfc-editor.org/rfc/rfc8017)

Ed25519 and ChaCha20-Poly1305 are candidates with existing specifications, not
selections or a reason to implement primitives ourselves.
[RFC 8032](https://www.rfc-editor.org/rfc/rfc8032),
[RFC 8439](https://www.rfc-editor.org/rfc/rfc8439)

Signed license claims usually need authenticity rather than secrecy. Do not
encrypt leases merely to hide feature names; encrypt identified sensitive data
only when there is a useful key-ownership model. Cipher choice, authenticated
modes, secret minimization, and key storage should be evaluated together.
[OWASP cryptographic storage guidance](https://cheatsheetseries.owasp.org/cheatsheets/Cryptographic_Storage_Cheat_Sheet.html)

Key generation, distribution, rotation, backup, retirement, and compromise recovery
are first-class requirements, not convenience functions added after encryption.
[OWASP key-management guidance](https://cheatsheetseries.owasp.org/cheatsheets/Key_Management_Cheat_Sheet.html)

Selecting RSA or AES does not make a crate or application FIPS-validated. If a
consumer requires a validated module, choose the actual provider, operating mode,
platform, and certification boundary explicitly. Keep that conditional requirement
out of the MVP unless a real consumer needs it.

### Suggested Prerequisite Order

1. **Corpus foundations:** injectable clocks and transport, test-only keys,
   redacted diagnostics, malformed-input fixtures, and independent expected outcomes.
2. **Offline verification proof:** selected signature provider, signed-envelope
   validation, public trust-key lookup, and licensing-core policy. Prove tampering
   and wrong-product rejection before building the server.
3. **Transactional issuance proof:** persistence, authenticated administration,
   signing-key provider, audit events, and idempotent activation accounting.
4. **Online client proof:** HTTP/TLS, scoped activation credentials, protected
   key/cache storage, atomic replacement, and bounded renewal retries.
5. **Operational proof:** signing isolation, rotation, restoration, rate limiting,
   tenant isolation, and deployment configuration.
6. **Conditional additions:** encrypted payloads, RSA compatibility, local password
   hashing, HSM providers, certificate handling, and obfuscation only when selected
   requirements justify their cost.

For every proposed shared crate, record the first consumer, public contract,
ecosystem implementation/provider, target platforms and MSRV, dependency/license
review, failure semantics, and corpus evidence before treating it as a prerequisite
for other projects. A second consumer should justify broader abstractions.

### Candidate Cross-Project Reuse

Licensing and the installer can share redaction, bounded signed-document parsing,
hashing/signature providers, key-provider interfaces, audit shapes, and failure-test
utilities. Their trust policies must remain separate: a valid license does not
authorize a package publisher, and a signed installer does not grant application
features. Platform package signing may require native certificate/tool integration
beyond the lease-signing provider.

Do not block licensing on completing the full installer or a universal security
framework. The first milestone needs a narrow, testable signing/verification path;
the inventory above is a map of likely reuse, not a requirement to build a dozen
empty crates in advance.

## Entitlement And Lease Model

Separate long-lived entitlement records from activation credentials and the
short-lived signed artifact clients use offline.

### Server Records

- Customer/organization and product identity.
- Entitlement identity, enabled feature IDs, validity interval, activation limit,
  and explicit policy version.
- Activation identity, device public-key binding, lifecycle status, and transfer/
  deactivation history.
- Issuance records: request/idempotency ID, activation, signed claims or artifact
  identity, expiration, signing-key ID, and delivery outcome.
- Administrative actions with actor, scope, reason, time, and correlation IDs.

Collect only data needed for the selected binding and support model. Do not put
customer email addresses, machine serial numbers, or other unnecessary personal
data into signed artifacts that may appear in diagnostics.

### Signed Lease Claims

Define a strict, versioned schema containing at least:

- Issuer, intended product/audience, entitlement ID, and activation ID.
- Device-key binding where selected, plus the features/capabilities granted.
- Issued-at, not-before where needed, renewal target, and a hard expiration.
- Policy/schema version and an issuance identifier.
- Key identifier in an authenticated envelope, with a verifier-controlled
  algorithm allowlist.

Select a standard signed envelope and maintained cryptographic implementation in
Slice 0. Specify exactly which bytes are authenticated, how duplicate/unknown
fields are handled, and which schema extensions are safe. Reject unsigned or
algorithm-confused input, wrong issuer/product, malformed claims, excessive
sizes, unsupported versions, and unknown/disallowed keys.

A signature authenticates claims; it does not encrypt them. The application
contains public trust anchors, not a common signing or symmetric validation secret.
Key IDs must not authorize fetching arbitrary URLs supplied by an untrusted token.

## Protocol And State Transitions

### Activation

1. Authenticate activation using a narrowly scoped enrollment credential or
   authenticated customer flow. A typed-in license code is not an admin password.
2. Bind the activation to the selected device identity, with proof of possession
   where used. Bound challenges must be fresh and resistant to replay.
3. Check entitlement validity, feature policy, and activation capacity in a durable
   transaction. Parallel requests cannot both claim the same final slot.
4. Reserve/record authorized issuance durably before returning a signed artifact.
   Define recovery for failures between reservation, signing, and response.
5. Deliver a lease bound to the expected issuer/product/activation. The client
   verifies it before atomically replacing a valid cached artifact.

Repeated requests with the same idempotency key and same authenticated request
must not consume extra seats. Reusing that key with different input must fail.
Timeouts after a server commit must be recoverable by retry/query rather than
blindly allocating another activation.

### Renewal And Offline Use

Renew with scoped activation credentials and device proof where selected.
Reevaluate entitlement status on the server; do not simply re-sign client claims.
Use bounded retries with jitter/backoff and distinguish network failure from an
explicit denial. Do not replace a valid cached lease with a malformed response.

Offline access ends at the signed hard expiration, including any intentionally
authorized grace period. The renewal target is advisory and cannot extend validity.
Restarting the application or failing another request must not reset the grace
window. Lease expiry must respect entitlement policy; do not accidentally extend
a subscription beyond its authorized interval through automatic renewal.

Client states should distinguish valid/online, valid/offline, renewal-due,
expired, not-yet-valid/clock-suspect, invalid artifact, revoked/denied when observed,
and unavailable-without-a-valid-lease. Applications map these states to behavior;
a server outage must not be reported as proof of customer misconduct.

### Deactivation, Transfer, And Revocation

Deactivation prevents further issuance for the old activation. Transfer requires
an explicit policy for releasing or retaining its slot and enrolling the new
device. Lost-device recovery belongs in an authenticated operator/customer flow.

An offline old lease may remain usable until its signed expiration even after
server-side deactivation or revocation. Choose between retaining the slot until
outstanding leases expire, or allowing a documented overlap window. Do not claim
strict global concurrent-seat enforcement while permitting disconnected leases.

Revocation of an entitlement or signing key cannot instantly reach a disconnected
client. Online refresh can distribute updated revocation/trust state; offline
exposure remains bounded by the policy and what the client actually knows.

## Time, Keys, And Local Storage

### Time Policy

Pure verification should receive an explicit time source and skew allowance.
Record trusted server-time observations when online and use monotonic elapsed
time within a session where appropriate. Define behavior for clock rollback,
large jumps, suspended sessions, timezone changes, and reboot.

Persisted last-seen time and device keys are useful signals, not tamperproof
facts on a machine controlled by the user. Restoring a VM snapshot can restore
both cached leases and local time state. Corpus results must expose this limit
instead of implying offline expiration is perfectly enforceable.

### Signing-Key Lifecycle

Use separate development/test and production trust roots. Signing access requires
authorization independent of public enrollment. Select a managed key or protected
signing integration during the service-design slice; do not commit private keys.

Plan rotation with key IDs, overlapping trusted verification keys, old-lease
compatibility, and a retirement interval tied to maximum outstanding lease life.
Define compromise response separately from routine rotation. Do not permanently
trust a compromised key merely to preserve offline convenience.

Protect and version trust-key updates. An untrusted lease cannot choose a new
root of trust. Algorithm and format selection require reviewed standards and
maintained implementations, not a custom format justified by obfuscation.

### Credential And Cache Boundaries

Use encrypted transport with normal certificate/hostname validation.
Protect enrollment secrets, refresh credentials, device keys, and admin tokens
from logs and crash reports. Keep them out of installer manifests and command-line
arguments where feasible.

Cache signed leases with atomic replacement, bounded sizes, ownership checks,
and corruption recovery. Secure storage may reduce accidental disclosure but
cannot make the client authoritative against a local administrator.

## Application And Installer Integration

The installer may offer activation or pass control to the application after
installation. Activation should also work after install, reinstall, or a device
transfer. Installing binaries and granting a runtime entitlement are independent
operations; a failed activation must not leave setup in an ambiguous half-installed
state or silently consume repeated activations.

Treat package-signing trust and license-signing trust as separate domains.
The installer must not embed signing authority or acquire license-server
administrative permissions.

The synthetic application should demonstrate a benign feature gate, an expiry
message, and a preserve-work path. Existing documents remain readable/exportable;
never abruptly terminate with unsaved work because renewal failed. Decide any
restrictions on starting new premium operations explicitly at the product layer.

Optional obfuscation/tamper resistance is a later product-specific hardening
experiment. Measure maintenance cost, debugging/accessibility impact, signing
compatibility, and resistance under an explicit threat model. It must not be a
prerequisite for correctness or a substitute for server authorization.

## Implementation Slices

### Slice 0: Policy And Threat-Model Corpus Design

- **Change:** define one synthetic product, activation semantics, offline policy,
  time assumptions, binding model, trust roots, and protocol/envelope candidates.
- **Validation:** threat-model review and a matrix of honest-client failures versus
  hostile-client limitations; compare candidate envelope/key/storage dependencies.
- **Exit criteria:** selected MVP protocol and verification policy, scoped server
  responsibilities, and an accepted ADR. Proposed names become real crate boundaries
  only when justified. No live server or customer activation is required.

### Slice 1: Pure Verification Core

- **Change:** implement bounded claims parsing, signature verification, issuer/product/
  device checks, time evaluation, and stable structured outcomes.
- **Validation:** known-answer cryptographic vectors plus malformed, tampered,
  wrong-product, wrong-key, unknown-version, duplicate-field, boundary-time,
  and oversized-input fixtures. Inject clocks; do not sleep to test expiry.
- **Exit criteria:** verification is independently consumable and deterministic.
  Negative controls show invalid leases do not grant features.

### Slice 2: Server Entitlements And Transactional Issuance

- **Change:** add authenticated administration, entitlement/activation persistence,
  atomic capacity checks, issuance records, idempotent activation, and signing.
- **Validation:** simultaneous last-slot activation, retries, conflicting request IDs,
  crash/timeout at each commit/sign/respond boundary, and cross-customer isolation.
- **Exit criteria:** no over-allocation under the selected activation policy;
  persisted state and issued artifacts reconcile after restart.

### Slice 3: Rust Client And Offline Lease Lifecycle

- **Change:** implement activation, verification-before-cache, renewal, deactivation,
  injected transport/clock/storage, backoff, and structured status reporting.
- **Validation:** offline launch, server outage, malformed response, timeout after
  commit, cache corruption, expiry, clock anomalies, and client/server restart.
- **Exit criteria:** valid cached access survives supported outages; retries neither
  extend unauthorized access nor consume duplicate activations.

### Slice 4: Synthetic Application And Installer-Style Consumer

- **Change:** build a corpus-only application with a feature gate and preserve-work
  behavior; add an optional installer-style activation handoff fixture.
- **Validation:** first activation, repeat launch, reinstall, expiry during editing,
  transfer, old-device offline overlap, explicit revocation, and user-facing errors.
- **Exit criteria:** policy and limitations are observable without any production
  RustEditor integration or real customer records.

### Slice 5: Operations And Service Hardening

- **Change:** add role-scoped admin operations, rate limits, audit records, key rotation,
  backup/restore, health signals, privacy/retention policy, and configuration docs.
- **Validation:** unauthorized admin requests, enumeration/replay attempts, key rotation,
  key compromise rehearsal, signing outage, database recovery, and lease-expiry spikes.
- **Exit criteria:** the system can be operated and recovered with documented
  limitations; restored data cannot silently reset activation/revocation history.

### Later Slices

Floating seats with explicit checkout/heartbeat/borrow semantics, offline signed
license files for air-gapped customers, customer-hosted deployments, billing
adapters, an admin portal, other-language bindings, hardware-backed device keys,
and product-specific obfuscation are separate follow-on scopes.

## Corpus And Validation Strategy

Proposed location: corpus/campaigns/rust-licensing/. No licensing implementation
or campaign exists yet.

Keep contract and parser tests with their owning crates. Use a synthetic server,
controlled persistence, disposable test credentials, and an independent consumer
to pressure the complete activation/renewal/recovery boundary. Fake transports
exercise error ordering; real local transport and persistent-server restart
tests are also required before claiming service-level behavior.

| Scenario | Required evidence |
| --- | --- |
| Correct signed lease | Only intended product/features accepted during its permitted interval |
| Modified or substituted artifact | No access granted; typed failure without secret/payload leakage |
| Two requests for the final slot | Exactly the allowed number commits; the loser receives a defined conflict |
| Timeout after issuance | Retry/query recovers the original activation without consuming another slot |
| Valid lease during outage | Offline operation remains available only within signed policy |
| Expiry or clock rollback | Documented state and preserve-work behavior; no hidden grace reset |
| Revoked activation offline | Evidence records delayed effect until lease expiry/refresh, not instantaneous revocation |
| Key rotation | Intended old leases survive the defined overlap; unknown/untrusted keys fail |
| Corrupt cache or denied storage | Recoverable diagnostic; no silent permanent entitlement |
| Restart/backup recovery | Activation accounting and revocation state remain consistent |
| Modified local feature check | Report the client enforcement limit; server-hosted features remain independently authorized |

Capture source commit, protocol/schema version, public test-key ID, policy,
clock sequence, server/client states, activation counts, expected/actual outcome,
and injected failure point. Never put real secrets or customer identifiers into
corpus evidence. Reproducible private test keys, if used, must be unmistakably
test-only and impossible to select through production defaults.

Existing workspace regression commands:

    cargo test --workspace --all-targets --locked
    cargo test --workspace --doc --locked
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo fmt --all -- --check

Add concrete licensing commands when the corresponding crates/campaign exist.
Do not present fake-server success as evidence of production availability,
hostile-client resistance, or cross-platform secure storage.

## Risks And Unsupported Cases

| Risk or unsupported case | Mitigation or explicit limit |
| --- | --- |
| Client checks patched out | Treat obfuscation as optional friction; authorize hosted capabilities server-side |
| Private signing key leaks | Protected signing boundary, separate environments, rotation and compromise playbook |
| Activation race or retried request | Transactional reservation and authenticated idempotency |
| Device cloning or VM restore | Document software-binding limits; do not promise unique physical-device enforcement |
| Clock manipulation offline | Bounded lease policy and explicit clock-suspect behavior; no claim of tamperproof local time |
| Offline revocation/transfer overlap | Reserve through outstanding expiry or explicitly accept bounded overlap |
| Server outage blocks legitimate users | Cached verified leases and visible outage status; finite policy-defined validity |
| Customer work lost on expiry | Preserve-work/read/export policy; never mutate documents as enforcement |
| Cross-tenant administration | Scoped authorization, isolation tests, and auditable operator actions |
| Fraud via key enumeration or replay | Scoped enrollment credentials, rate limits, fresh bound challenges, minimal responses |
| Backup restores stale entitlement state | Reconciliation/runbook and explicit outstanding-lease/revocation policy |
| Licensing expands into billing/DRM suite | Keep MVP narrow; separate billing, floating seats, and hardening milestones |

## Open Decisions

- Entitlement type: subscription, perpetual with maintenance, trial, or a narrowed MVP subset.
- Lease lifetime, renewal target, allowed skew, and offline/grace policy.
- Activation limit versus concurrent-seat semantics and transfer-overlap policy.
- Signed envelope, algorithm, trusted-key distribution, and key-management provider.
- Device/user binding and platform credential-store coverage.
- Server framework, persistence engine, deployment model, and service availability target.
- Enrollment authentication and operator/customer device-recovery process.
- Data retention, support diagnostics, and privacy requirements.
- Installer integration depth and whether later non-Rust bindings are needed.

## Completion Criteria

- [ ] MVP policy, threat model, signing format, and ownership ADR are recorded.
- [ ] Invalid, altered, wrong-product, and expired artifacts fail appropriately.
- [ ] Activation limits remain correct across concurrency, retry, and restart.
- [ ] Offline operation and grace cannot silently exceed the signed authorization.
- [ ] Rotation, revocation delay, device cloning, and clock limitations are documented.
- [ ] Synthetic application preserves user work during expiry and service outages.
- [ ] Secrets stay outside client packages, installer manifests, logs, and evidence.
- [ ] Administration is scoped and auditable; backup/recovery behavior is demonstrated.
- [ ] Corpus results distinguish mocked contracts from full protocol/service evidence.
- [ ] Production RustEditor remains untouched unless separately requested.

## References

- [Installer plan](rust-application-installer.md)
- [Planning conventions](README.md)
- [Testing strategy](../testing-strategy.md)
- [Corpus conventions](../../corpus/README.md)
- [Resource-store boundary](../adr/ADR-0001-resource-store.md)
- [Native filesystem adapter boundary](../adr/ADR-0002-native-resource-adapter.md)
- [OWASP: Obfuscation](https://mas.owasp.org/MASTG-KNOW-0111/)
- [MITRE CWE-602: Client-side enforcement](https://cwe.mitre.org/data/definitions/602.html)

External references were checked on 2026-12-08. They support the security boundary
discussion, not an assertion that an unimplemented licensing system is secure.
