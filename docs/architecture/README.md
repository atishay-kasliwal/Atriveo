# Architecture and security review package

Status: proposed architecture for owner review, 2026-12-10. The owner authorized this planning stage after accepting the stack. No production code, dependency installation or native prototype is included. Refs #29–#32; platform evidence #65/#66; benchmark planning #70.

The approved stack is Tauri 2, Rust, React/TypeScript, SQLite/FTS5 and local managed attachment files ([ADR 0001](decisions/0001-desktop-stack.md)). The proposals below explain how to use it safely; they are not already approved encryption or implementation decisions.

| Review artifact | What it resolves | Tracking |
|---|---|---|
| [System architecture](system-design.md) | Responsibilities, command boundaries, lifecycle and concurrency | #29 |
| [Storage and key management](storage-security.md) | Data model, consistency, encryption alternatives, backups and deletion | #31, #37, #59, #62 |
| [Threat model](threat-model.md) | Assets, attackers, trust boundaries, controls and residual risk | #30 |
| [Platform plan](platform-compatibility.md) | Separate OS APIs, constraints and required evidence | #65, #66 |
| [Verification and readiness](verification-readiness.md) | Acceptance scenarios, benchmarks, execution order and remaining gates | #32, #70–#79 |
| [ADR 0002](decisions/0002-service-boundaries.md) | Proposed Rust ownership and constrained UI commands | #29 |
| [ADR 0003](decisions/0003-history-protection.md) | Proposed default encryption and OS-bound keys | #31 |

## Recommendation for review

Keep privileged capture and persistence in Rust behind narrow commands; use an isolated, bounded worker for untrusted decoding. Recommend encrypted ordinary history by default using SQLCipher Community plus established authenticated attachment encryption, with keys protected by the OS. No plaintext fallback when keys are unavailable. Back up a consistent logical dataset with an independently portable encrypted export. File references remain references unless the user explicitly preserves a copy. These are recommendations awaiting architecture/security acceptance.

## Decisions still needed

1. Accept or revise service boundaries and the encryption proposal. Confirm exact maintained Rust bindings, cryptographic provider, build configuration and licenses before dependency adoption.
2. Agree minimum supported OS versions/CPU architectures after platform evidence; current documents do not claim a tested support matrix.
3. Resolve defaults for retention, quotas, pinned content and unknown source attribution; proposed policies and their tradeoffs are explicit in the linked plans.
4. Appoint security/disclosure and release-signing owners; approve the project license separately.
5. Complete evidence review, backlog estimates and explicit #32 readiness approval. Approval of this package alone does not start development.

No independent security audit has occurred. The credential vault is excluded from implementation and from ordinary history/search/backups; its mandatory independent review remains separate.
