# System architecture

Status: owner-accepted architecture direction; implementation not started; Refs #29, #35–#40, #53, #60–#63. Read [ADR 0001](decisions/0001-desktop-stack.md), the [threat model](threat-model.md) and [storage plan](storage-security.md). Native integrations and guarantees described here are requirements for future verification, not implemented behavior.

## Components and trust boundaries

```mermaid
flowchart TD
    OS[OS clipboard: untrusted shared input] --> P[Platform adapter: bounded stable snapshot]
    P --> G[Privacy gate and session generation]
    G -->|Rejected| X[Discard without app persistence]
    G -->|Private| M[Bounded memory-only session]
    G -->|Normal and storage unlocked| C[Classification and exact duplicate policy]
    C --> W[Single storage writer]
    W --> DB[SQLite records and local FTS5]
    W --> A[Immutable managed attachments]
    W --> Q[Bounded derived-work queue]
    Q --> R[Restricted decode and OCR worker]
    R --> W
    DB --> S[Query and preview service]
    A --> S
    M --> S
    S --> IPC[Narrow validated command boundary]
    IPC --> UI[React workspace: inert previews]
    UI --> ACT[Explicit action commands]
    ACT --> P
```

The core owns privacy decisions, content identifiers, persistence and filesystem access. UI state is limited to navigation, selection, layout and already-authorized visible content. No database handle, encryption key, arbitrary path or shell capability reaches the webview. Do not load remote pages into the privileged workspace. Apply explicit window capabilities and CSP; custom commands also validate authorization and arguments on every call, rather than assuming plugin permissions cover application code. [Tauri capabilities](https://v2.tauri.app/security/capabilities/) and [CSP](https://v2.tauri.app/security/csp/) are mechanisms to configure and test, not a complete sandbox.

| Service | Owns | Must not do |
|---|---|---|
| Platform adapter | Change notifications, supported format reads/writes, shortcuts and explicit paste requests | Promise authoritative source identity or bypass OS permission denial |
| Privacy coordinator | Pause, exclusions, secret markers, heuristic screening, session/lock generation | Persist rejected content or silently override an exclusion |
| Capture coordinator | Stable multi-format snapshot, bounded queue, self-write suppression | Hold OS clipboard locks while doing OCR/storage work |
| Storage writer | Transactions, immutable blob publication, quotas, migrations and deletion barriers | Delete external originals or use UI-supplied paths |
| Derived-work supervisor | Local OCR, thumbnail jobs, quotas and cancellation | Run clipboard code, fetch remote URLs or revive deleted items |
| Query/action service | Cursor search, bounded detail, copy/paste and explicit export actions | Return all history on summon or auto-execute a snippet |
| UI | Horizontal columns, dock, search, accessible controls and feedback | Treat copied HTML as trusted DOM or expose a filesystem/network bridge |

## Capture lifecycle

At first run, explain local retention and monitoring, then require explicit activation. Pause, lock and permission denial are visible states. No historical system clipboard enumeration is assumed.

On a change, inspect allowed metadata/secret markers and source evidence before requesting payloads where possible. For allowed events, copy only supported formats within caps into process memory, recheck the native sequence/change token, and abandon/retry a changing snapshot at most three times within 250 ms. Never combine representations from different clipboard generations. A native API that blocks must be isolated or have a documented OS-specific limitation; a Rust thread timeout alone does not cancel an OS call. Skip unsupported delayed formats and report the limitation rather than hanging capture.

Evaluate exclusions and secret detection before any persistence, logs, OCR, index or thumbnail. Detection is defense in depth and misses arbitrary unmarked passwords. If an exclusion list is active and trustworthy source attribution is unavailable, propose skipping the event with an aggregate content-free status; users may explicitly choose a less restrictive policy after seeing its limitation. A foreground process is evidence, not proof of the producer.

Use a monotonically increasing session/privacy generation. Recheck generation before publishing any write or derived result. Entering private mode, pausing, purging or locking cancels queued work and revokes stale results through a writer barrier; show the transition complete only after the barrier. Prior accepted persistent items remain until an explicit purge. Private content never joins persistent deduplication, indexes, disk queues or backups; clear it on exit/lock/quit without promising control of OS swap/crash dumps. Switching back does not persist private content. Explicit saving out of a private session needs a separate confirmed action or is unavailable for v1.

Deduplication compares complete supported representation sets under a versioned policy, preserving originals and manual category overrides. A repeat may update recency/occurrence metadata; it does not discard distinct rich text because plain text matches. Hash values live inside the protected database. Track self-writes by expected sequence and ephemeral fingerprint; suppress only the matching event, never a blanket timed window that swallows another application's copy.

## UI commands and jobs

| Command family | Input and authorization | Result/failure |
|---|---|---|
| Search/list | Validated text, allowed category, cursor, maximum page size 100 | Visible summaries and cursor; stale cursor restarts safely |
| Detail/preview | Existing opaque item ID and bounded rendition | Inert text/image stream; deleted/unavailable/locked is explicit |
| Edit/pin/favorite/collection | Item ID, expected revision, bounded new values | New revision or conflict; originals retained according to policy |
| Copy/paste | Item ID, supported format/action, explicit user gesture and target state | Copied / paste attempted / denied; no false success |
| Layout | Versioned category IDs, finite widths and order | Validated persisted layout; restore without a second expanded row |
| Delete/export/import | Validated IDs/options, operation confirmation where destructive, brokered selected destination | Progress/cancel/result; no arbitrary file command |
| Privacy controls | Explicit action and current generation | Barrier completion and sanitized status |

Workers receive only one authorized job's bounded bytes/opaque handles and no history keys. Propose a helper process with filesystem/network restrictions; exact OS enforcement must be proven in #65/#66. If an adequate restriction cannot be achieved, disable the affected decoder/preview pending a revised ADR rather than describing a process boundary as a sandbox. Derived results carry item revision and generation; the writer rejects stale results after edits/deletion/lock. Rich previews default to plain text; no external resources, SVG scripts, HTML navigation or raw iframe embedding. Opening URLs/files is a separate user action with scheme validation and clear OS handoff.

## Concurrency, budgets and lifecycle

One writer serializes commits; read connections return bounded snapshots. Use parameterized SQL and bounded FTS query parsing; disable runtime SQLite extension loading and do not execute imported schema/triggers as trusted application migrations. OCR/search cancellation and query generations prevent stale UI updates. Initial safety caps for evaluation: capture queue 32 events and 64 MiB total, single event 32 MiB, decoded image 40 megapixels, one OCR/decode job at a time, 100 summaries/page and 256 KiB text preview. These are proposed limits, not measured budgets or a silent replacement for full-resolution viewing: bounded streaming/detail and explicit oversized-item feedback must be designed. Queue overflow discards new incoming work and reports an aggregate count, never spills rejected/private bytes to disk. Ratify caps with #70/#75 and update user-facing limits before launch.

A single-instance coordinator prevents concurrent writers; startup arguments must not expose history over an unauthenticated local endpoint. Start at login is opt-in. Close-to-tray behavior, explicit quit and monitoring state must agree. Screen lock clears visible details and private-session buffers, invalidates UI result handles, pauses capture and releases history keys after closing handles; unlock requires successful OS key access before resuming. The public API must not imply biometric protection for ordinary history. Crash startup validates storage before enabling capture. Corruption or missing keys opens recovery guidance, never an empty replacement database over the original.

Development organization is conceptual, not a scaffold: core domain/policy, storage, platform-macos, platform-windows, worker and UI packages with separate tests. Exact crates and build tooling require dependency review. Updates use signed verified artifacts with an explicit network policy and offline failure behavior; updater keys are separate from user data keys. [Tauri updater](https://v2.tauri.app/plugin/updater/). No application content enters release telemetry or crash uploads.
