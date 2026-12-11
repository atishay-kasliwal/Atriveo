# Dependency and build intake

Status: direct-source review for #19/#31/#34; 2026-12-10. Architecture direction accepted; exact published versions and build results remain pending. No packages were installed and no lockfile was generated. Mutable upstream branch manifests below establish available integration options, not approved release pins.

| Component | Observed source and licensing | Planned integration / required evidence |
|---|---|---|
| Tauri 2 / official tooling | Workspace manifest declares Apache-2.0 OR MIT. [Manifest](https://github.com/tauri-apps/tauri/blob/dev/Cargo.toml) | Adopt a reviewed published stable 2.x release, pin compatible Rust/tooling and actual lockfile; reject development-branch dependencies |
| React | MIT license. [License](https://github.com/react/react/blob/main/LICENSE) | Local bundled assets only; no remote scripts/fonts or mandatory analytics |
| TypeScript | Apache-2.0. [License](https://github.com/microsoft/TypeScript/blob/main/LICENSE.txt) | Development/build tooling; version matched with frontend dependencies and lockfile |
| rusqlite / libsqlite3-sys | MIT rusqlite manifest exposes SQLCipher and backup features. [Manifest](https://github.com/rusqlite/rusqlite/blob/master/Cargo.toml) | Preferred SQLite binding candidate; review feature unification so every connection uses the intended cipher build, not a second plain SQLite |
| SQLCipher Community | BSD-style license with notices requirements. [Licensing](https://www.zetetic.net/sqlcipher/license/) | Approved encryption direction; exact bundled source/provider pinned and tested on both OSes; prove cipher_version, encrypted reopen/wrong-key failure, FTS5/backup and memory-only temp behavior |
| OpenSSL/provider | rusqlite exposes a bundled-SQLCipher/vendored-OpenSSL route; provider notices/version depend on actual build. [Build source](https://github.com/rusqlite/rusqlite/blob/master/libsqlite3-sys/build.rs) | Prefer reproducible vendored provider route if build/size/security checks pass; track native CVEs/updates; do not infer provider version from wrapper version |
| libsodium / Rust FFI | Maintainer-owned libsodium-sys-stable manifest declares MIT OR Apache-2.0. [Manifest](https://github.com/jedisct1/libsodium-sys-stable/blob/master/Cargo.toml) | Preferred binding candidate for library secretstream/KDF APIs; narrow reviewed Rust safety wrapper, no new cryptographic algorithm; include upstream library notices separately |
| libsodium build | README documents local distribution archives and a fetch-latest feature. [Build options](https://github.com/jedisct1/libsodium-sys-stable/blob/master/README.md) | No fetch-latest or host-specific CPU optimization in releases; pin verified source archive/checksum, review build script downloads and portability |
| Native OS bridges | AppKit/Security APIs and Microsoft Win32/DPAPI; binding crates not yet selected | Minimal maintained bindings; audit unsafe boundaries, permissions and redistribution obligations before adoption |
| OCR, highlighting, icons, test/build tools | No specific packages selected by this document | Review exact release, maintainers, security history, license/assets and transitive graph before adding; native platform choices need separate evidence |

The [SQLCipher design](https://www.zetetic.net/sqlcipher/design/) documents journal protection and temporary-file caveats. Declaring a feature does not prove every required compile option is active. Inspect actual compile options and all outputs using synthetic markers; never create a plain-SQLite fallback when a dependency fails to link. A locked Rust graph and npm lockfile must be committed together with toolchain/build prerequisites during the approved foundation work, then tested on both operating systems.

## Release dependency policy

Review direct and transitive packages, build scripts, optional features, native source archives, licenses/notices and known advisories. Minimize renderer authority and dependency count. Use verified source and fixed releases; no unpinned main/master/dev Git dependencies. A lockfile pins resolution, but does not by itself validate a native download performed by a build script. Record hashes/provenance for that source too. Review supply-chain risk of CI actions and pin trusted action revisions under #34.

Generate an SBOM/license inventory from the actual resolved build and ship required third-party notices in a user-accessible place. Apache-2.0 applies to Atriveo-owned work, not a relicensing of third-party code/assets. Project license selection does not prove every possible future package is compatible. Dependency updates follow issue/branch/PR review, build checks and relevant regression tests. No clean-advisory or whole-graph compatibility certification is claimed here.
