# Architecture and security review package

Status: architecture direction owner approved, 2026-12-10; implementation readiness remains open. No production code, dependency installation or native prototype is included. Refs #29–#32; platform evidence #65/#66; benchmark planning #70.

The approved stack is Tauri 2, Rust, React/TypeScript, SQLite/FTS5 and local managed attachment files ([ADR 0001](decisions/0001-desktop-stack.md)). The owner accepted the service/security direction in ADR 0002/0003. Detailed bindings/providers and evidence remain open; no safeguard is claimed implemented.

| Review artifact | What it resolves | Tracking |
|---|---|---|
| [System architecture](system-design.md) | Responsibilities, command boundaries, lifecycle and concurrency | #29 |
| [Application lifecycle and local data](application-lifecycle.md) | Implemented data directory, preferences, single instance and background behavior; platform differences and evidence | #33 |
| [Storage and key management](storage-security.md) | Data model, consistency, encryption alternatives, backups and deletion | #31, #37, #59, #62 |
| [ADR 0004: storage crypto dependencies](decisions/0004-storage-crypto-dependencies.md) | Owner-accepted SQLCipher, attachment-encryption and key-store libraries, pins and spike plan | #31 |
| [Credential dependency intake](credential-dependency-intake.md) | Proposed libraries, versions and licenses for the credential modules; none added | #143 |
| [Threat model](threat-model.md) | Assets, attackers, trust boundaries, controls and residual risk | #30 |
| [Platform plan](platform-compatibility.md) | Separate OS APIs, constraints and required evidence | #65, #66 |
| [Verification and readiness](verification-readiness.md) | Acceptance scenarios, benchmarks, execution order and remaining gates | #32, #70–#79 |
| [ADR 0002](decisions/0002-service-boundaries.md) | Accepted Rust ownership and constrained UI commands | #29 |
| [ADR 0003](decisions/0003-history-protection.md) | Accepted encryption direction and OS-bound keys | #31 |
| [Security regression suite](security-regression.md) | Threats T01–T15 mapped to the automated tests that cover them, plus known gaps | #76 |
| [Accessibility and localization checks](accessibility.md) | Automated contrast, right-to-left, long-text and keyboard checks; manual screen-reader passes still to do | #77 |
| [Managed copies of referenced files](managed-copies.md) | Evaluation of reference-only versus opt-in kept copies; proposed policy awaiting owner approval | #47 |

## Recommendation for review

Keep privileged capture and persistence in Rust behind narrow commands; use an isolated, bounded worker for untrusted decoding. Recommend encrypted ordinary history by default using SQLCipher Community plus established authenticated attachment encryption, with keys protected by the OS. No plaintext fallback when keys are unavailable. Back up a consistent logical dataset with an independently portable encrypted export. File references remain references unless the user explicitly preserves a copy. The owner accepted this direction; exact dependency/build and runtime evidence is still required.

## Decisions still needed

1. Confirm exact maintained Rust bindings, cryptographic provider, build configuration and licenses before dependency adoption. Service boundaries/encryption direction are accepted.
2. Agree minimum supported OS versions/CPU architectures after platform evidence; current documents do not claim a tested support matrix.
3. Resolve defaults for retention, quotas, pinned content and unknown source attribution; proposed policies and their tradeoffs are explicit in the linked plans.
4. Appoint security/disclosure and release-signing owners before distribution. Apache-2.0 is selected; transitive dependency notices remain to verify.
5. Complete evidence review, backlog estimates and explicit #32 readiness approval. Approval of this package alone does not start development.

No independent security audit has occurred. The credential vault is excluded from implementation and from ordinary history/search/backups; its mandatory independent review remains separate.

The [readiness report](../planning/readiness-review.md) records actual evidence, the resolved policy merge and proposed first development scope.

Proposed: [ADR 0005, credential manager architecture](decisions/0005-credential-manager-architecture.md) (#140). It is not approved and does not authorize implementation.
