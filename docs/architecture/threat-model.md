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

## Credential manager threats (proposed, #207)

Status: **proposed extension for review**, 2026-12-12. It covers the surfaces added by the credential manager plan (#124) and [ADR 0005](decisions/0005-credential-manager-architecture.md) (proposed). The vault core's own model and its independent review are #90. This section feeds that review and does not replace it. No control listed here exists yet.

**New assets:** vault items (passwords, notes, passkeys, API keys), vault, item, device and recovery keys, client pairing keys, grants and audit metadata, values held for the save prompt, and backup files.

**New adversaries:** hostile web pages and iframes, malicious or look-alike browser extensions, other processes running as the same user, AI agents following injected instructions, malicious import files, network attackers on optional validation and sync, and a thief holding a powered-off device or a copied vault file. Root/admin access and active malware running as the user stay outside a reliable guarantee, as in T01–T15.

**New trust boundaries:** web page → extension content script → extension background → native messaging proxy → broker; CLI, IDE and MCP clients → local IPC → broker; broker → child process environment (injection); vault → consent-gated network; vault → backup and sync files.

| ID / threat | Proposed control and acceptance evidence | Residual risk / issue |
|---|---|---|
| T16 Hostile page or iframe triggers fill, reads values or spoofs the inline menu | Fill only on user action. Browser-reported origin re-checked by the core. Cross-origin iframe confirmation. Inline menu in an extension frame with clickjacking checks. Hostile-page suite | Compromised legitimate site, or a subdomain sharing the registrable domain; #164, #166, #174, #178, #210 |
| T17 Malicious or spoofed extension talks to the native host | Host manifests pinned to exact extension IDs, plus pairing with a code confirmed in the desktop app and per-client keys | A user who approves a malicious pairing; #173, #149 |
| T18 Same-user process connects to IPC, squats the socket or pipe, or impersonates a paired client | Private socket folder or current-user pipe DACL, exclusive first pipe instance, pairing keys, replay protection, broker prompts the client cannot answer | Code injection into a paired client process; #149, #148, #211 |
| T19 Prompt-injected AI agent tries to read or exfiltrate secrets | Injection by default, raw reads need a separate human approval, output masking, names-only listing, per-client scopes and expiry | Transformed output (for example base64) escapes masking; a user approving a malicious request; #195, #196, #211 |
| T20 Injected secret leaks through process environment, arguments, temp files or output | Never in arguments. Optional temp file with owner-only permissions, deleted on exit. Masking. Document that same-user processes can read environments on some OSes | Child processes may log or forward values; #192, #211 |
| T21 Malicious import or backup file (CSV, JSON, dotenv, Atriveo backup) | Bounded parsers in the core, staged all-or-nothing commit, authenticated backups, fuzzing | Parser bugs found after release; #217, #185, #216, #212 |
| T22 Detected-secret prompt misused: value persists, prompt spoofed, or other managers' copies captured | In-memory zeroizing holder with 60-second limit, wiped on lock. High-confidence matches only. Concealed and transient copies never offered. Masked hint only in the prompt. Disk marker scans | The OS clipboard and other apps still see the value; #182, #209 |
| T23 Provider validation sends a key to the wrong host or leaks it in logs | Consent per provider, fixed official API hosts, TLS, no redirects to other hosts, metadata-only results, network-denied tests | Provider-side logging of the request; #190, #154 |
| T24 Sync replay, rollback, conflict abuse or a stolen paired device | End-to-end encryption, version vectors, device revocation with key rotation, rollback detection per ADR 0006 | Offline replay without a trusted counter; #219, #220, #221 |
| T25 Offline brute force against a copied vault file or backup | Argon2id calibrated per device, high-entropy recovery key, no password-equivalent stored, master password strength guidance | Weak master passwords; #145, #153, #157 |
| T26 Secret shown on screen, read aloud or kept in UI state | Reveal timeout, values dropped on hide or lock, screen-capture exclusion where the OS allows, screen readers announce masked fields only | Shoulder surfing and OS-level screen recording; #151, #152, #209 |
| T27 Biometric unlock weaker than it looks | Device key bound to keychain access control (`biometryCurrentSet`) in signed builds. A prompt alone never releases the key. Enrollment changes invalidate it | Unsigned builds have no biometric unlock; Windows Hello behavior unverified; #146, #141 |

**Review steps:** confirm T16–T27 against ADR 0005 once it is approved, add evidence from the spikes in #141, and hand this table to the independent reviewer for #90. High or critical residual risks block the related release phase until they are fixed or the owner accepts them in writing (#214).
