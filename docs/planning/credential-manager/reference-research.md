# Reference research: Bitwarden, Infisical and Gitleaks

Status: **planning research, proposal only.** Refs #124 and the Epic 1 issues (V1-01 to V1-03). The repositories were read through the GitHub API on 2026-12-11. Nothing was copied from them. This document describes patterns in our own words so that Atriveo, which is Apache-2.0, stays clean-room. See [license-review.md](license-review.md).

| Reference | Commit read | License summary |
|---|---|---|
| [bitwarden/clients](https://github.com/bitwarden/clients) | `707d337e0ae7` | GPL-3.0 by default. Bitwarden License v1.0 in `bitwarden_license/` |
| [bitwarden/sdk-internal](https://github.com/bitwarden/sdk-internal) | `3bc960095e35` | GPL-3.0 or the Bitwarden SDK License v2.0. `bitwarden_license/` is SDK License only |
| [Infisical/infisical](https://github.com/Infisical/infisical) | `d4da74a6cd48` | MIT outside `ee/` |
| [Infisical/cli](https://github.com/Infisical/cli) | `b2ee3b0eb088` | MIT outside `ee/` |
| [gitleaks/gitleaks](https://github.com/gitleaks/gitleaks) | `5f6ec56cfa6f` | MIT |

## 1. Bitwarden clients (password manager reference)

### What the repository contains

- `apps/`: `browser`, `desktop`, `cli` and `web`, all TypeScript (Angular for UI), managed with Nx.
- `libs/`: shared domain libraries, including `key-management`, `vault`, `auth`, `importer`, `unlock`, `user-crypto-management`, `platform`, `state` and `ui`.
- `apps/desktop/desktop_native/`: Rust crates for OS integration. They include `biometric`, `proxy` (the native messaging bridge), `autofill_provider` (macOS credential provider), `win_webauthn` and `windows_plugin_authenticator` (Windows passkeys), `secure_memory`, `process_isolation`, `ssh_agent` and `chromium_importer`.
- `apps/browser/src/autofill/`: form detection, fill orchestration, an inline menu overlay, notification bars for save/update, FIDO2 (passkey) handling and written design notes (`principles.md`, `autofill.design.md`).
- `sdk-internal/crates/`: Rust SDK used by every client. Relevant crates include `bitwarden-crypto`, `bitwarden-vault`, `bitwarden-generators`, `bitwarden-fido`, `bitwarden-importers`, `bitwarden-exporters`, `bitwarden-unlock` and `bitwarden-ipc`.

### Architecture patterns

| Area | How Bitwarden does it | Atriveo verdict |
|---|---|---|
| Key derivation | Master password through PBKDF2-SHA256 or Argon2id (minimums enforced in `bitwarden-crypto/src/keys/kdf.rs`), stretched, then used to unwrap a random user key | **Adapt.** Argon2id only, calibrated per device. Random vault key wrapped by the password-derived key (V2-02) |
| Item encryption | Fields encrypted individually as typed "encrypted strings" (AES-256-CBC with HMAC-SHA256). A COSE-based format is being introduced | **Adapt.** Seal secret fields per item with XChaCha20-Poly1305, inside a SQLCipher database (V2-01). No custom formats |
| Unlock and biometrics | Desktop app holds a biometric-protected key in the OS store. The browser extension asks the desktop to unlock over native messaging | **Adopt pattern** (V2-03, V3-04, V4-03) |
| Auto-lock | Timeout and OS-event based lock with "lock" versus "log out" states | **Adopt** a single lock state. No logout concept without accounts (V2-04, V3-05) |
| Desktop ↔ extension | Native messaging host proxy plus an encrypted channel with a key exchange and user-verified fingerprint | **Adopt pattern** with our own protocol (V2-06, V4-03) |
| Autofill | Content scripts collect page details, the background decides, fill happens on user action or opt-in page-load fill. Inline menu in an extension-controlled frame | **Adapt.** User action only by default. Strict origin checks in both extension and core (V3-10, V3-12, V4-04) |
| URI matching | Base domain (public suffix aware), host, starts-with, exact, regular expression, never | **Adopt** without regular expressions at first (V3-02) |
| Passkeys | Extension intercepts WebAuthn for supported sites. Desktop acts as OS passkey provider on macOS and Windows | **Adapt in phases**: extension first, OS provider after feasibility (V3-13, V1-06) |
| Generator | Random passwords and EFF word list passphrases | **Adopt** behavior (V3-06) |
| Import/export | Many importers, including Chromium/Firefox CSV, and password-protected encrypted JSON export | **Adopt formats, not code** (V3-14 to V3-16, V9-01) |
| Server sync and organizations | Account-based server sync, sharing and enterprise policy | **Avoid.** Atriveo has no account or server. Optional sync is designed separately (V9-05) |

### Lessons for Atriveo

- Keep cryptography in one small Rust module with known-answer tests, as Bitwarden does with `bitwarden-crypto`.
- The desktop app should be the only place keys live. The extension is a thin client.
- Write design notes for autofill before building it. Bitwarden's documentation shows how many edge cases (iframes, shadow DOM, single-page apps) there are.
- Process isolation and secure memory are best effort. Bitwarden documents them as defense in depth, not guarantees.

## 2. Infisical (developer secrets reference)

### What the repository contains

- `backend/src/services/`: services for `project`, `project-env`, `secret`, `secret-folder`, `secret-import`, `secret-tag`, `secret-reminder-recipients`, `secret-sync`, `secret-validation-rule` and `secret-sharing`, plus identity, integration and PKI services.
- `Infisical/cli`: Go CLI with login, `run` (inject secrets into a child process), `export`, secret management and a `scan` command based on detection rules.

### Model and patterns

| Concept | Infisical | Atriveo verdict |
|---|---|---|
| Hierarchy | Organization → project → environment (development, staging, production, custom) → folder path → secret | **Adapt** as project → environment → secret, with optional folders. No organization layer (V5-05, V5-06) |
| Injection | `infisical run -- <command>` starts a child process with secrets as environment variables | **Adopt** as `atriveo run` (V6-02) |
| Secret references and imports | Secrets can reference others and import whole folders across environments | **Future.** Not in the first plan |
| Reminders and rotation | Per-secret reminders, and automated rotation for some providers | **Adapt.** Local reminders and manual rotation with provider links (V5-09, V5-10). No automated rotation in the first plan |
| Versioning | Secret versions and point-in-time recovery | **Adapt** as encrypted per-item version history (V5-01) |
| Scanning | CLI scan with a Gitleaks-derived rule set | **Adopt approach** (V5-02) |
| Server encryption and identities | Server-side KMS, machine identities and many auth methods | **Avoid.** Local only. Local clients pair with the desktop app instead (V2-06) |

## 3. Gitleaks (credential detection reference)

- Rules live in `config/gitleaks.toml`. At the commit read there were **222** rules. Each has an `id`, a `regex`, optional `keywords` used as a fast prefilter, an optional `entropy` threshold, a `secretGroup` and allowlists.
- Rules exist for every provider named in the request, including `openai-api-key`, `anthropic-api-key`, `anthropic-admin-api-key`, `github-pat`, `github-fine-grained-pat`, `github-oauth`, `github-app-token`, `aws-access-token`, `stripe-access-token`, `cloudflare-api-key`, `cloudflare-global-api-key` and `cloudflare-origin-ca-key`.
- The engine is Go and uses RE2-style regular expressions. The Rust `regex` crate also avoids backreferences and look-around, so most rules should port. V1-03 measures exactly how many do.
- Gitleaks targets repositories and files. Atriveo needs short, bounded scans of a single clipboard event in memory before anything is stored. Keyword prefilters and entropy matter more for short inputs.

**Recommendation (for V1-03 to confirm):** translate the rule pack into a bundled, versioned Rust rule set with MIT attribution. Do not ship a Go binary, and never download rules at runtime.

## 4. Platform notes collected so far

These are research leads to confirm in V1-06 and V4-01, not verified Atriveo results.

- **Clipboard concealment.** macOS has the `org.nspasteboard.ConcealedType` and `TransientType` conventions. Windows has the `ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory` and `CanUploadToCloudClipboard` formats (V2-07).
- **Browsers.** Chrome, Edge and Brave (Chromium) and Firefox support native messaging hosts registered per browser and per OS. Safari uses a Safari Web Extension inside a signed macOS app, which talks to the app instead of to a host manifest. Safari has no Windows version.
- **Passkeys.** Bitwarden's `autofill_provider`, `win_webauthn` and `windows_plugin_authenticator` crates show that third-party passkey providers are possible on both OSes. Minimum OS versions and Tauri packaging need our own evidence.
- **Cursor.** Cursor installs VS Code extensions from Open VSX, so the IDE extension should be published to both marketplaces (V6-04).
