# ADR 0005: Credential manager architecture and module boundaries

Status: **proposed**, 2026-12-12. Refs #140. The owner accepted the credential scope and decisions D17 and D18 on 2026-12-11 ([record](https://github.com/atishay-kasliwal/Atriveo/issues/124#issuecomment-7643796605)). This ADR needs its own owner approval. Approval would not replace the independent reviews in #90 and #91, final credential UI approval (#204), approval of technology decisions (#143) or explicit development authorization. No code or dependency is added.

Inputs: [reference research](../../planning/credential-manager/reference-research.md), [licensing review](../../planning/credential-manager/license-review.md), [Gitleaks evaluation](../../planning/credential-manager/gitleaks-evaluation.md), [tooling feasibility](../../planning/credential-manager/developer-tooling-feasibility.md), [platform feasibility](../../planning/credential-manager/platform-feasibility.md) (macOS measured, Windows pending) and the [proposed security architecture](../../planning/credential-manager/security-architecture.md). It builds on ADR 0002 (service boundaries), ADR 0003 (history protection) and ADR 0004 (storage crypto).

## Context

Atriveo already captures the clipboard (`src-tauri/src/capture/`) and stores ordinary history encrypted with SQLCipher and authenticated attachment streams (`src-tauri/src/storage/`). `capture::policy::evaluate` already skips concealed, transient, excluded-app and likely-secret content before anything is stored (`SkipReason::LikelySecret`). The credential modules must add a vault without weakening that path, and must keep history and vault fully apart.

## Decision

### 1. One vault core inside the Rust process, in a new `vault` module tree

| Module | Responsibility | Issue |
|---|---|---|
| `vault::store` | Separate SQLCipher database file in its own directory. Item records with secret fields sealed per item (XChaCha20-Poly1305). Its own schema versions | #144 |
| `vault::keys` | Argon2id password key, random vault key, HKDF-derived database and item keys, recovery and device wrapping | #145, #153 |
| `vault::keystore` | Device key in the OS store, protected by biometrics. Separate service names and items from `storage::keystore` | #146 |
| `vault::session` | Lock state, timers, OS lock events and a generation barrier | #147 |
| `vault::broker` | Every secret access is decided here: grants, prompts, revocation, metadata-only audit | #148 |
| `vault::ipc` | Local socket or named pipe server, pairing and per-client keys. The native messaging host is a separate thin proxy binary | #149 |
| `vault::clipboard` | Concealed and transient copies with auto-clear. Atriveo's own capture ignores them | #150 |
| `vault::detect` | Bundled rule pack (Gitleaks-derived, MIT notice), two confidence tiers | #180 |
| `vault::net` | The only module allowed network access for vault data. Every request passes a consent check | #154 |
| `password`, `secrets` | Feature logic for login items, notes, passkeys, projects, environments and imports. They call the broker and never open storage | Epics 3, 5 |

Rules:
- `vault::*` never imports `storage::history`, and `storage::*` never imports `vault::*`. A CI check enforces this, like the existing foundation boundary check.
- The webview gets typed Tauri commands backed by the broker. It never receives keys and receives a secret value only for an explicit reveal (#152).
- Vault types redact themselves in `Debug` and `Display`. A CI check forbids logging them (#151).

### 2. Detected secrets: extend the existing capture skip, never store

`SkipReason::LikelySecret` gains metadata (rule ID, provider, confidence tier) and never the value. The capture coordinator handles a skipped secret like this:

1. The value is **never** written to history, attachments, indexes, logs or diagnostics. That is today's behavior and stays unchanged.
2. If the user turned on the save prompt (D17), the match is **high confidence**, and the copy was **not** marked concealed or transient by another app, the coordinator hands the value to `vault::prompt`. That is a zeroizing, in-memory holder with a 60-second limit, wiped on ignore, timeout or lock.
3. Copies concealed by another password manager are never offered. That app already owns them.
4. Low-confidence matches are only skipped (the #60/D06 policy) and never prompt.

`capture::policy::looks_like_secret` and `vault::detect` share one rule pack, so history screening and the save prompt agree. The pack is versioned and bundled, and never downloaded.

### 3. Clients reach the vault only through the broker over local IPC

Extension (native messaging proxy), CLI, IDE extension and MCP server all use one versioned protocol over the local IPC server. Each client pairs once by confirming a code in the desktop app, then uses per-client keys. Peer process and code-signature checks are hints only. Grants are scoped and time limited, and they end at lock. The default for AI agents is **injection** (`atriveo run`, MCP `run_with_secrets`) with output masking. Raw values need a separate approval each time (#192, #195).

### 4. Biometric unlock is a signed-build feature

macOS measurements showed that biometric-protected keychain items and persistent Secure Enclave keys need entitlements (`-34018` in an unsigned build). So:
- Releases store the device key with `biometryCurrentSet` access control in the data-protection keychain. Signing and entitlements are added to #64 and #80.
- A LocalAuthentication prompt alone is never used to release the vault key.
- Unsigned development builds offer master password unlock only.
- Windows uses Windows Hello once its spike on real hardware is done (#141). Until then, Windows biometric unlock is unconfirmed.

### 5. Backups, imports and sync stay inside the vault boundary

Vault backups use their own password-based encryption and never include history (#215). Imports parse in the Rust core with limits, are staged, and commit all or nothing. Sync is optional, off by default and end-to-end encrypted, and its design is a separate ADR (#219).

## Consequences

- **Positive:** one audited path for every secret access; the history path stays unchanged; the detection rules are shared; the AI-agent default keeps values out of model context.
- **Negative:** biometric unlock depends on signing work. The vault adds a second encrypted database and key lifecycle to maintain. Every client needs pairing, which adds a step for users.
- **Risks to review in #90, #91 and #207:** same-user process attacks on IPC, prompt-injected agents, hostile pages, swap and crash-dump exposure, offline brute force against a stolen vault file, and rollback of an old vault file.

## Alternatives considered

- **Separate vault process.** Stronger isolation from webview bugs, but more IPC and a second signed binary. Revisit after #90 if the review asks for it.
- **Reuse history keys for the vault.** Rejected: it breaks isolation and the PRD.
- **Server-based sync like Bitwarden.** Rejected: Atriveo has no accounts or servers.
- **Embedding Gitleaks as a Go binary.** Rejected: an extra runtime, and the rules port cleanly to Rust.

## Open items

- Windows Hello spike on hardware, passkey provider packaging and native messaging evidence (#141).
- Exact crates and versions through dependency intake (#143).
- Whether vault metadata such as titles and URLs is also sealed per item (#91).
- The two-tier policy for low-confidence matches in history (#60, D06).
