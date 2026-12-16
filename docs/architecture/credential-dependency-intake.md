# Credential module dependency intake (proposed, #143)

Status: **proposal for owner approval.** No dependency has been added and no license allowlist has been changed. This record follows [dependency intake](dependency-intake.md), the 14-day version policy from [ADR 0004](decisions/0004-storage-crypto-dependencies.md), and the architecture in ADR 0005 (proposed, #140). Recorded 2026-12-13.

Nothing here authorizes implementation. The vault still needs the independent threat-model and encryption review (#90, #91) before any of these crates are used.

## Summary

| Need | Proposed | Version (≥14 days old) | License | Status |
|---|---|---|---|---|
| Password KDF | `argon2` (RustCrypto) | 0.6.0, 2026-08-27 | MIT OR Apache-2.0 | Propose |
| Key derivation | `hkdf` + `hmac` (RustCrypto), with `sha2` already locked | 0.13.0, 2026-03-30 / 0.13.0, 2026-03-29 | MIT OR Apache-2.0 | Propose |
| Secret wrappers | `secrecy` (iqlusion) | 0.10.3, 2024-10-09 | Apache-2.0 OR MIT | Propose |
| Strength estimation | `zxcvbn` (Rust port) | 3.1.1, 2026-04-24 | MIT | Propose |
| Passphrase words | EFF large word list (7,776 words), vendored data file | 2016 list | CC BY 4.0 by EFF site policy, **unconfirmed** | Owner decision |
| Origin matching | `psl` (addr-rs), list compiled in | 2.1.266, 2026-11-28 | MIT OR Apache-2.0; list data MPL-2.0 | Propose |
| Pairing key exchange | `x25519-dalek` | 3.0.0, 2026-07-06 | BSD-3-Clause | Propose |
| IPC transport | `tokio` (already locked 1.54.1) Unix socket and named pipe | — | MIT | No new crate |
| Serialization | `serde` / `serde_json` (already locked) | — | MIT OR Apache-2.0 | No new crate |
| Windows Hello | `windows` (already locked 0.62.2, new features only) | — | MIT OR Apache-2.0 | No new crate; needs #141 hardware evidence |
| Passkey authenticator | `passkey-authenticator` / `passkey-types` (1Password) | 0.6.0, 2026-10-01 | MIT OR Apache-2.0 | **Defer** until passkey provider feasibility (#141) |
| Extension build | TypeScript 7.0.2 and Vite 8.4.2 (already pinned) | — | Apache-2.0 / MIT | No new package |
| Extension types | `@types/chrome` | 0.3.9, 2026-11-27 | MIT | Propose, dev only |
| Firefox lint and packaging | `web-ext` | 10.8.0, 2026-10-15 | MPL-2.0 | Propose, dev only, separate lockfile |

Versions are the newest non-prerelease releases at least 14 days old on 2026-12-13. They will be re-checked when each dependency is added, because the policy applies on the day of adoption.

## Evidence method

- Versions, release dates, licenses and download counts were taken from the crates.io and npm registry APIs.
- Each proposed crate archive was downloaded from `static.crates.io` and inspected offline: manifest, dependencies, features, build scripts and `unsafe` use. Archive SHA-256 values are listed below.
- Transitive crates were compared with the current `src-tauri/Cargo.lock`.
- **Not done:** `cargo tree`, `cargo audit` and the license check script on a resolved graph. The Rust toolchain is on an external disk that wasn't mounted during this review. These run in the PR that adds each dependency, and that PR must attach the output.

| Archive | SHA-256 |
|---|---|
| argon2-0.6.0.crate | `134c52ddac6d63c576bef8168db10c83c49c26444ecbc68060fef078925a901c` |
| hkdf-0.13.0.crate | `4aaa26c720c68b866f2c96ef5c1264b3e6f473fe5d4ce61cd44bbe913e553018` |
| hmac-0.13.0.crate | `6303bc9732ae41b04cb554b844a762b4115a61bfaa81e3e83050991eeb56863f` |
| secrecy-0.10.3.crate | `e891af845473308773346dc847b2c23ee78fe442e0472ac50e22a18a93d3ae5a` |
| zxcvbn-3.1.1.crate | `f9eaee90f4a795d1eb4ba6c51e1c1721d4784d550e8efa7b2600f29c867365e0` |
| psl-2.1.266.crate | `f7f5c6a15f97e7cce4912311348122307cfa7c32b2449155b1fcad0fa914cdc2` |
| x25519-dalek-3.0.0.crate | `e7e8131a03190127fb2263afc72b322ecadae46b6ff8c6f399ff5d02f5559af6` |
| passkey-authenticator-0.6.0.crate | `5fb7e1cb79a932ac3a5ceb0fa73b25a6028ef1bd69a007441e6cce9ecf2e6e0f` |

None of the eight archives has a build script, so none can download anything at build time.

## Details

### Argon2id: `argon2` 0.6.0

- **Why:** same RustCrypto family and `digest` 0.11 generation as `chacha20poly1305` 0.11 and `sha2` 0.11, which ADR 0004 already approved. libsodium was not selected in ADR 0004.
- **New transitive crates:** `blake2`, `base64ct`. `digest` is already locked.
- **Features:** `default-features = false`, with `alloc` and `zeroize`. Leave out `password-hash` (PHC strings aren't needed; parameters are stored in the vault header) and `parallel`, which pulls in `rayon` (no thread pool for unlock).
- **`unsafe`:** 13 occurrences. They are in the memory-block arena (`block.rs`, `memory.rs`) and the AVX2 compression path. Review these in #91.
- **Audit:** no published third-party audit of this crate was found. The encryption review (#91) should cover it, or the owner should accept the risk explicitly.
- **Proposed parameters:** Argon2id, version 0x13. Floor of m = 64 MiB, t = 3, p = 4, which is the second recommended option in RFC 9106. At vault creation, calibrate upward until unlock takes about 0.5–1 s on that device, capped at 1 GiB. Store the parameters in the vault header and never go below the floor. Without `parallel`, the four lanes run one after another, so calibration measures the real cost. Re-calibrate when the master password changes, and offer it after restoring on a new device.

### HKDF and HMAC: `hkdf` 0.13.0, `hmac` 0.13.0

- No `unsafe` and no new transitive crates beyond `digest` and `sha2`, which are already locked.
- Uses: database, item and client keys from the vault key with separate labels; pairing transcript MAC.

### Secret wrappers: `secrecy` 0.10.3

- One source file, no `unsafe`. Depends only on `zeroize`, which is already locked.
- Last release 2024-10-09. It is small and stable, but it is a maintenance risk to note. If it stops being maintained, the wrapper is small enough to replace with an in-house type.

### Strength estimation: `zxcvbn` 3.1.1

- **New transitive crates:** `fancy-regex`, `itertools`, `lazy_static`. `regex` and `time` are already locked.
- **Features:** `default-features = false` to drop `derive_builder`.
- **`unsafe`:** four calls, all reading the clock on WebAssembly targets. They don't apply to desktop builds.
- **Data:** frequency lists come from the original zxcvbn under MIT. Estimates are English-centric; localization is a known limit.
- **Scope:** desktop core only. The extension asks the desktop app and never bundles a second estimator.

### Passphrase word list: EFF large list

- 7,776 words, five dice per word, about 12.9 bits per word. The proposed default is six words (about 77 bits). Source: `https://www.eff.org/files/2016/07/18/eff_large_wordlist.txt`, vendored as a data file with its SHA-256 recorded at adoption.
- **License (needs owner decision):** the word list pages state no license. EFF's site-wide copyright page says original material may be distributed under Creative Commons Attribution 4.0, "unless otherwise noted". The badge on that page links CC BY 3.0 US, which doesn't match. Treat the list as CC BY 4.0 with attribution only if the owner accepts that reading, or ask EFF to confirm.
- **Allowlist change (proposed, not applied):** allow `CC-BY-4.0` for vendored **data files only**, with attribution in the third-party notices. Code under CC BY stays disallowed.

### Origin matching: `psl` 2.1.266

- The Public Suffix List is compiled into the crate, so there are no runtime downloads and no build-time fetches. One new transitive crate: `psl-types`.
- The crate's version changes whenever the list changes, so the 14-day rule applies to list updates too. Update about monthly through a normal dependency PR.
- **Why not `publicsuffix`:** it parses a list at runtime, so we would have to vendor and update the list ourselves. `psl` does that in the published crate.
- The list data is MPL-2.0, which is already on the allowlist. Release notices must include it.

### Pairing: `x25519-dalek` 3.0.0

- **Proposed protocol:** each side creates an X25519 key pair. The desktop app and client show a short code derived from the HKDF of the exchange transcript, and the user confirms the codes match (board 08 in the credential UI studies). After confirmation, both sides derive a per-client key. Later messages are sealed with XChaCha20-Poly1305, which is already approved.
- **Why not a PAKE (`spake2`):** its last release was 2023-07-28. Comparing a displayed code also matches the planned UI better than typing a code.
- **New transitive crates:** `curve25519-dalek`, `rand_core`. Features: default `zeroize`; keep `precomputed-tables` (speed). Disable `serde`.
- **License:** BSD-3-Clause, which is already allowed.
- The protocol itself needs review under #91. This crate choice doesn't approve the protocol.

### IPC framing and serialization: no new crates

- **Transport:** `tokio` Unix domain sockets on macOS (`peer_cred` for the UID check) and `tokio::net::windows::named_pipe` on Windows, with `first_pipe_instance(true)` and a current-user ACL. Client process ID lookup on Windows uses `windows-sys`, which is already locked.
- **Framing:** 4-byte little-endian length prefix and UTF-8 JSON, with a 1 MiB maximum frame. This matches browser native messaging, so the native messaging proxy forwards frames without re-encoding them.
- **Schema:** every message has `v` (protocol version), `id` and `type`. Unknown fields are rejected, using `serde`'s `deny_unknown_fields`. A version mismatch closes the connection with an error that says which side to update.
- **Considered:** `interprocess` (0BSD OR Apache-2.0). It's not needed while `tokio` covers both platforms.

### Windows Hello: existing `windows` crate

- `UserConsentVerifier` and `KeyCredentialManager` are WinRT APIs in the `windows` crate (0.62.2, already locked through Tauri's WebView2 dependency). Only new features are needed: `Security_Credentials`, `Security_Credentials_UI`.
- Blocked on the Windows Hello hardware run in #141.

### Passkeys: defer

- `passkey-authenticator` and `passkey-types` 0.6.0 (1Password, MIT OR Apache-2.0) are the leading Rust authenticator libraries. They pull `ciborium`, `async-trait`, `coset` (Apache-2.0) and `passkey-crypto`, whose crypto backend is chosen by features: RustCrypto `p256` or `aws-lc-rs`. If adopted, choose RustCrypto to avoid a native crypto build.
- Defer selection until #141 shows how a third-party passkey provider can register on macOS and Windows. The provider model decides whether these crates are needed at all.

### Browser extension toolchain

- **Build:** TypeScript and Vite, already pinned in the repository. Separate builds per browser from one source tree, for Chrome/Edge/Brave (MV3), Firefox (MV3) and Safari (Xcode wrapper, later).
- **Rules:** no remote code; all scripts in the package. No `eval` and no runtime code loading. A strict extension Content Security Policy.
- **APIs:** use `chrome.*` (Firefox supports the namespace in MV3) behind a thin wrapper. `webextension-polyfill` is not needed. Its last release was 2024-05-14.
- **Dev only:** `@types/chrome` 0.3.9 (MIT) for types, and `web-ext` 10.8.0 (MPL-2.0, 26 direct dependencies) for Firefox linting and packaging. Keep `web-ext` in the extension's own package and lockfile so its tree stays out of the desktop app's lockfile. Neither ships in a bundle.

## License allowlist changes (proposed, not applied)

| Change | Reason | Scope |
|---|---|---|
| Add `CC-BY-4.0` | EFF word list, if the owner accepts the site-policy reading | Data files only, with attribution in notices |

Every other proposed package uses MIT, Apache-2.0, BSD-3-Clause, 0BSD or MPL-2.0, which `scripts/check-licenses.mjs` already allows.

## Owner decisions needed

1. Approve or change the proposed crates and versions. Each one is then added in the PR for the feature that first needs it, not all at once.
2. Accept or reject the CC BY 4.0 reading of the EFF word list, and the data-only allowlist addition.
3. Accept that `argon2` has no published third-party audit, or require #91 to cover it.
4. Defer passkey libraries until #141 completes.

Approval is recorded on #143. Until then, no dependency is added.
