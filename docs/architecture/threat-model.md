# Clipboard workspace threat model

Status: initial planning model accepted by owner; not an independent audit or a claim that controls exist. Technical residual-risk acceptance still depends on evidence. Refs #30/#31/#60–#64/#76. Future credential vault and extension/MCP protocols require separate models before implementation.

## Assets, attackers and assumptions

Protect clipboard payloads/representations, images/OCR, history/search queries, snippets, file locations, exclusion rules, keys, exports and signing/update credentials. Preserve integrity of originals, layout and user actions as well as confidentiality and availability. OS clipboard and every copied representation are untrusted. A legitimate-looking local source can still supply malicious bytes.

Consider malicious clipboard producers, crafted imported backups/files, hostile websites/metadata endpoints, unprivileged users who obtain app files, another process under the user's account, a compromised UI/dependency, malicious updates and resource-exhaustion inputs. Assume the OS and cryptographic primitives work as documented. Root/admin access, injected code in the core, active logged-in malware and coercion are beyond a reliable confidentiality guarantee; controls reduce exposure but do not make those adversaries harmless. The shared system clipboard and third-party clipboard managers remain outside app storage control.

Trust boundaries are OS→capture memory, privacy gate→persistent dataset, UI→privileged commands, worker→core, dataset→backup/import, optional network→app and release infrastructure→installed binary. The [system diagram](system-design.md) and [storage plan](storage-security.md) define these boundaries.

| ID / threat | Proposed control and acceptance evidence | Residual risk / issue |
|---|---|---|
| T01 Secret or excluded payload persists | Honor markers/exclusions before any disk/derived work; synthetic secret test scans all artifacts | Heuristics miss unmarked passwords; source attribution can race; #60/#61 |
| T02 Privacy-mode race or stale OCR resurrects item | Generation tokens and writer barrier across mode/lock/purge; interrupt queued work at each publication boundary | Bytes may remain in OS-managed memory; #61/#62/#72 |
| T03 HTML/URL/script reaches privileged UI | Inert rendering, CSP, local-only UI, URI allowlist and explicit OS opening; injected HTML/JS/remote-image regression fixtures | Renderer vulnerabilities still matter; #30/#76 |
| T04 Decoder/parser compromises app | Restrict helper process, no network/key access, bounded formats/dimensions; fuzz and resource tests | Isolation enforcement must be demonstrated per OS; unsupported decoders disabled; #65/#66/#76 |
| T05 UI command accesses arbitrary files/history | Typed commands, ID lookup, per-call authorization, bounded responses, no generic shell/fs bridge; forged/stale ID tests | Compromised renderer sees content already displayed; #29/#76 |
| T06 Files/backup leak plaintext | Full artifact encryption, private ACLs, no payload logs; synthetic byte scans of DB/WAL/temp/backup | Sizes/timing and active-account compromise remain; #31/#62 |
| T07 Key unavailable, copied or reset | OS-protected bundle, fail closed, no silent reset/plaintext fallback, portable passphrase backup | Lost key/passphrase can mean permanent loss; #31/#59 |
| T08 Tampered blob or backup accepted | Authenticated decryption and manifest checks; reject truncation, reorder, missing final tag and wrong identity | Authentication is not protection against all rollback of an old valid dataset; #31/#76 |
| T09 Optional metadata SSRF/privacy leak | Default off, explicit scoped consent, redirect/address policy, no cookies/auth headers; block private/local destinations | Requests expose permitted URL/domain and client IP; feature can remain disabled; #63 |
| T10 Imports escape destination | Bounded versioned parser; reject absolute/traversal paths, symlinks and oversize/decompression payloads; stage then activate | Native parsers/filesystems need adversarial tests; #59/#76 |
| T11 Duplicate/copy loops or exhaustion | Versioned multi-format dedup, exact self-write token, bounded queues/jobs, query deadlines | Capture may be skipped under overload; user gets aggregate status; #36/#38/#75 |
| T12 Purge/retention destroys wrong data | Separate originals from owned copies, protected references, purge barrier, expiry/pin tests | Old exports/OS backups survive; physical SSD erasure unpromised; #39/#62 |
| T13 Update or build supply-chain compromise | Verify signed artifacts, protected release secrets, pinned/audited dependencies and review; tamper/offline tests | Compromised authorized signer remains serious; #34/#69/#85 |
| T14 Paste targets wrong/elevated window | Explicit action, target/focus validation and permission result; never retry into an unknown target | OS focus can change; copy-only fallback is always available; #65/#66 |
| T15 Rollback reintroduces deleted content | Prevent app-generated stale work/undo revival and reject incompatible restores; explain backup restore effects | Offline attacker replay of a valid old encrypted dataset is not solved without an external trusted counter; #30/#59/#62 |

## Security behavior in failure states

Empty or unsupported clipboard is a safe no-op. Malformed/oversized formats are skipped without raw bytes in diagnostics. Permission denial/key failure stops the affected operation and preserves data. Queue overflow does not create a disk spill. Invalid ciphertext is not partly displayed. Import failure does not modify the active dataset. An update verification failure leaves the existing installation usable offline. Unknown attribution with active exclusions follows the documented restrictive default rather than silently treating the foreground app as proven producer.

For optional network work, validate resolved addresses on every redirect/hop, bound time/bytes, disallow credentials and non-HTTP(S) schemes, and prevent DNS rebinding via the selected HTTP client's verified policy. This remains a proposed control; no external preview request is necessary for launch. Fonts, analytics, crash uploads and remote UI assets are not permitted to introduce hidden core-use network traffic.

## Review and residual-risk acceptance

Before readiness: assign an accountable maintainer, review T01–T15 against actual dependencies/configuration, select storage bindings and confirm platform restrictions. Record unresolved high/critical risks as blockers or explicitly deferred features; neither an open PR nor owner approval fabricates technical evidence. Before release: execute the security regression suite on both OSes, publish a verified private disclosure contact/policy, test signing/update rollback procedures, and review redacted diagnostics using synthetic data.

The password category remains a nonfunctional roadmap placeholder. Do not collect credentials, ship vault entry forms/autofill or reuse ordinary history keys/backup paths. Independent vault threat-model and encryption review is mandatory under #90/#91; this model does not satisfy it.

Credential manager expansion (#124): proposed threats T16–T25 for the browser extension, local IPC, CLI and process injection, AI agents and MCP, imports, the detected-secret prompt, provider validation and sync are listed in the [proposed security architecture](../planning/credential-manager/security-architecture.md). They will be modeled in V8-01 and are not part of this accepted model yet.
