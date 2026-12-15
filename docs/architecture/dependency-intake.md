# Dependency and build intake

Status: direct-source review for #19/#31/#34, 2026-12-10. Foundation dependencies were pinned, locked and checked on 2026-12-11; see [Foundation dependency evidence](#foundation-dependency-evidence-34) below. The table below still describes candidates for later slices, not approved pins.

| Component | Observed source and licensing | Planned integration / required evidence |
|---|---|---|
| Tauri 2 / official tooling | Workspace manifest declares Apache-2.0 OR MIT. [Manifest](https://github.com/tauri-apps/tauri/blob/dev/Cargo.toml) | Adopt a reviewed published stable 2.x release, pin compatible Rust/tooling and actual lockfile; reject development-branch dependencies |
| React | MIT license. [License](https://github.com/react/react/blob/main/LICENSE) | Local bundled assets only; no remote scripts/fonts or mandatory analytics |
| TypeScript | Apache-2.0. [License](https://github.com/microsoft/TypeScript/blob/main/LICENSE.txt) | Development/build tooling; version matched with frontend dependencies and lockfile |
| rusqlite / libsqlite3-sys | MIT rusqlite manifest exposes SQLCipher and backup features. [Manifest](https://github.com/rusqlite/rusqlite/blob/master/Cargo.toml) | Preferred SQLite binding candidate; review feature unification so every connection uses the intended cipher build, not a second plain SQLite |
| SQLCipher Community | BSD-style license with notices requirements. [Licensing](https://www.zetetic.net/sqlcipher/license/) | Approved encryption direction; exact bundled source/provider pinned and tested on both OSes; prove cipher_version, encrypted reopen/wrong-key failure, FTS5/backup and memory-only temp behavior |
| OpenSSL/provider | rusqlite exposes a bundled-SQLCipher/vendored-OpenSSL route; provider notices/version depend on actual build. [Build source](https://github.com/rusqlite/rusqlite/blob/master/libsqlite3-sys/build.rs) | Prefer reproducible vendored provider route if build/size/security checks pass; track native CVEs/updates; do not infer provider version from wrapper version |
| libsodium / Rust FFI | Maintainer-owned libsodium-sys-stable manifest declares MIT OR Apache-2.0. [Manifest](https://github.com/jedisct1/libsodium-sys-stable/blob/master/Cargo.toml) | Preferred binding candidate for library secretstream/KDF APIs; narrow reviewed Rust safety wrapper, no new cryptographic algorithm; include upstream library notices separately **Not selected:** see ADR 0004. |
| libsodium build | README documents local distribution archives and a fetch-latest feature. [Build options](https://github.com/jedisct1/libsodium-sys-stable/blob/master/README.md) | No fetch-latest or host-specific CPU optimization in releases; pin verified source archive/checksum, review build script downloads and portability **Not selected:** see ADR 0004. |
| Native OS bridges | AppKit/Security APIs and Microsoft Win32/DPAPI; binding crates not yet selected | Minimal maintained bindings; audit unsafe boundaries, permissions and redistribution obligations before adoption |
| OCR, highlighting, icons, test/build tools | No specific packages selected by this document | Review exact release, maintainers, security history, license/assets and transitive graph before adding; native platform choices need separate evidence |

The [SQLCipher design](https://www.zetetic.net/sqlcipher/design/) documents journal protection and temporary-file caveats. Declaring a feature does not prove every required compile option is active. Inspect actual compile options and all outputs using synthetic markers; never create a plain-SQLite fallback when a dependency fails to link. A locked Rust graph and npm lockfile must be committed together with toolchain/build prerequisites during the approved foundation work, then tested on both operating systems.

## Release dependency policy

Review direct and transitive packages, build scripts, optional features, native source archives, licenses/notices and known advisories. Minimize renderer authority and dependency count. Use verified source and fixed releases; no unpinned main/master/dev Git dependencies. A lockfile pins resolution, but does not by itself validate a native download performed by a build script. Record hashes/provenance for that source too. Review supply-chain risk of CI actions and pin trusted action revisions under #34.

Generate an SBOM/license inventory from the actual resolved build and ship required third-party notices in a user-accessible place. Apache-2.0 applies to Atriveo-owned work, not a relicensing of third-party code/assets. Project license selection does not prove every possible future package is compatible. Dependency updates follow issue/branch/PR review, build checks and relevant regression tests. No clean-advisory or whole-graph compatibility certification is claimed here.

## Foundation dependency evidence (#34)

Recorded 2026-12-11 for the foundation slice only.

**Pins.** Node 26.10 and npm 11.19.1 are set through `.node-version` and `engines` (`engine-strict`). Rust 1.100.1 is set in `rust-toolchain.toml`. Direct dependencies use exact versions (`save-exact`, `=` in Cargo). `package-lock.json` and `src-tauri/Cargo.lock` are committed, and CI uses `npm ci` and `--locked`. npm install scripts are disabled (`ignore-scripts`). GitHub Actions are pinned to full commit SHAs that were checked against their release tags.

**Resolved graph.** 406 Cargo packages, counted across all target platforms, and 89 npm packages. Seven npm packages are runtime dependencies (two of them, `@types/react` and `csstype`, are type definitions only); the rest are build and test tools.

**Licenses.** `scripts/check-licenses.mjs` evaluates every package's SPDX expression against an allowlist: 0BSD, Apache-2.0 (including the LLVM exception), BSD-2/3-Clause, CC0-1.0, ISC, MIT, MIT-0, MPL-2.0, Unicode-3.0, Unlicense and Zlib. It fails on a missing or disallowed license, and CI uploads the full inventory as an artifact. Result: all pass.

- MPL-2.0-only crates in the shipped graph: `cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext` and `selectors`. MPL-2.0 is file-level copyleft. They are used unmodified, and release notices must include the MPL-2.0 text and a source link.
- `lightningcss` (MPL-2.0) is a build-time tool only.
- A full third-party notices file is a release requirement (#64). It is not produced yet.

**Build scripts.** All 76 Cargo build scripts in the resolved graph were searched for network access (HTTP clients, sockets, curl/wget/git downloads). None download anything. External commands are limited to `rustc` version probes, `emcc` (WebAssembly targets only), `freebsd-version`, and one local `git rev-parse` in `wasm-bindgen-shared` that only reads version metadata. On Linux, native GTK/WebKit libraries come from the system through pkg-config. macOS uses system frameworks, and Windows uses the system WebView2 runtime.

**Advisories.** CI runs `npm audit --audit-level=high` and `cargo audit` (cargo-audit 0.23.0, installed with `--locked`) on every push and pull request. Known vulnerabilities fail the job. Unmaintained-crate warnings are reported but don't fail it, because the current ones come from Tauri's Linux-only GTK dependencies. Revisit this before any Linux support. Local result on 2026-12-11: npm 0 vulnerabilities. The cargo audit result comes from CI.

**Release secrets and provenance (planned, not implemented).** There are no signing keys or release secrets yet. When signing is introduced (#64):

- Keys live only in a protected `release` GitHub environment with required owner approval, and are never exposed to `pull_request` workflows.
- Release artifacts are built in CI from a tagged commit and get GitHub build-provenance attestations.
- Updater keys stay separate from code-signing keys and from user data keys.

## Shortcut and login-item plugins (#56, #67, #68)

Recorded 2026-12-13.

| Direct dependency | Version and release date | License | Why |
|---|---|---|---|
| `tauri-plugin-global-shortcut` | 2.4.1, 2026-10-10 | Apache-2.0 OR MIT | System-wide summon shortcut (macOS Carbon hot keys, Windows `RegisterHotKey`) through `global-hotkey` 0.8.0 |
| `tauri-plugin-autostart` | 2.7.0, 2026-10-01 | Apache-2.0 OR MIT | Per-user login item through `auto-launch` 0.6.0: a LaunchAgent on macOS, the `Run` key on Windows |

- **Version policy:** the newer 3.0 releases are alphas and are not used. `auto-launch` 0.6.1 (2026-12-04) is under 14 days old, so the lockfile pins 0.6.0 (2026-01-10). The newest of the 30 added packages is `tauri-plugin` 2.8.0 (2026-11-28, 14 days).
- **Licenses:** all 30 added packages are on the allowlist (MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception, Zlib alternatives). Linux-only packages (`x11rb`, `nix`, `rustix` and others) are in the lockfile but not in macOS or Windows builds.
- **Renderer authority:** neither plugin's permissions are granted to the window. Both default permission sets are empty or unused, and `check-foundation-boundary.mjs` still requires the exact command list.
- **Not used:** the AppleScript login-item mode, which would send Apple Events to System Events and trigger an Automation prompt.

## Backup passphrase hashing and file dialogs (#59)

Recorded 2026-12-14.

| Direct dependency | Version and release date | License | Why |
|---|---|---|---|
| `argon2` (RustCrypto) | 0.6.0, 2026-08-27 | MIT OR Apache-2.0 | Argon2id for backup passphrases. Default features off; only `alloc` and `zeroize` |
| `rfd` | 0.18.0, 2026-11-07 | MIT | Native save and open dialogs, shown by the core so the window never handles a path. macOS and Windows builds only |

- **Added packages:** seven. Besides the two above: `base64ct` 1.8.3, `blake2` 0.11.0, `password-hash` 0.6.1, `phc` 0.6.1 and `objc2-uniform-type-identifiers` 0.3.2. All are more than 14 days old, and all licenses are on the allowlist. Existing lockfile versions did not change.
- **`argon2` has no published audit** that we know of. Two known-answer tests check it: the RFC 9106 Argon2id vector and a value computed with OpenSSL.
- **Scope:** `argon2` is also proposed for the credential modules (#143). Using it for history backups decides nothing for the vault, whose parameters and review remain separate.
- **Not used:** `tauri-plugin-dialog`, which would give the window its own dialog permission.
