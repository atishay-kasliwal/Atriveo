# ADR 0004: Storage, encryption and key-store dependencies

Status: **accepted by owner as recommended**, 2026-12-11 ("approve 114 as recommended"). The owner chose option B for attachments, the `rusqlite` 0.43 pins, the license allowlist additions and the 14-day version policy. Refs #31, which is part of the stage 2 storage authorization recorded on #32. It implements the direction accepted in [ADR 0003](0003-history-protection.md). This record selects libraries and pins. It does not add any dependency. The spike that adds them and proves the builds is a separate PR after this decision.

## How this was reviewed

- Candidate crate archives were downloaded from crates.io into an isolated folder and inspected without running anything: manifests, features, build scripts, bundled sources and licenses.
- Version history and release dates were checked through the crates.io API.
- **Version policy (proposed):** storage and crypto dependencies use a release that has been public for at least 14 days, unless a newer release fixes a security issue that affects us.

## Decisions

### 1. Encrypted database: SQLCipher through rusqlite

| Item | Choice |
|---|---|
| Binding | `rusqlite` **0.43.0** (2026-11-15) with `libsqlite3-sys` **0.40.0** |
| Bundled source | `sqlcipher-src` **=420.0.0**: SQLCipher 4.20.0 on SQLite 3.54.1 |
| Not chosen yet | `rusqlite` 0.44.0 / `libsqlite3-sys` 0.41.0 / SQLCipher 4.21.0, released 2026-12-10. Re-evaluate once it is 14 days old |
| macOS feature | `bundled-sqlcipher` → Apple **CommonCrypto** (`-DSQLCIPHER_CRYPTO_CC`, links `Security.framework`). Uses the system crypto library, which Apple patches through OS updates. No OpenSSL in the macOS app |
| Windows feature | `bundled-sqlcipher-vendored-openssl` → OpenSSL built from source by `openssl-src`, statically linked. Needs Perl on build machines; GitHub's Windows runners include it |
| Licenses | `rusqlite`/`libsqlite3-sys`: MIT. `sqlcipher-src`: `MIT AND BSD-3-Clause AND blessing AND WTFPL`. `openssl-src`: MIT/Apache-2.0, and OpenSSL itself is Apache-2.0 |

Findings:

- **No silent plaintext.** With the `bundled-sqlcipher` features, the build always compiles SQLCipher with `SQLITE_HAS_CODEC`. There is no plain-SQLite path in the same binary. We must still make sure no other dependency pulls in a second, plain `libsqlite3-sys`; the spike adds a `cargo tree` check for this.
- **Temp files.** The build sets `SQLITE_TEMP_STORE=2`, which means temp storage stays in memory unless a pragma changes it. We will also force `SQLITE_TEMP_STORE=3` (always memory) through `LIBSQLITE3_FLAGS`, and set `PRAGMA temp_store=MEMORY` at runtime. The spike checks both.
- **No build-time downloads.** The SQLCipher and OpenSSL sources ship inside the crates, so builds work offline.
- **Supply chain.** `sqlcipher-src` is a third-party repackaging with one maintainer, not Zetetic's official distribution. It ships `SHA256SUMS` for every bundled file, generated from signed SQLCipher and libtomcrypt releases. **Mitigation:** CI compares the bundled amalgamation against the official signed SQLCipher 4.20.0 release before we rely on it.
- **License allowlist change needed.** `blessing` is SQLite's public-domain dedication, and `WTFPL` is one of libtomcrypt's options. libtomcrypt's sources are shipped in the crate but not compiled on macOS or Windows. Both are permissive, so this ADR proposes adding them to `scripts/check-licenses.mjs`. Release notices must include SQLCipher's BSD-3-Clause text and OpenSSL's Apache-2.0 notice (#64).
- **Two providers.** CommonCrypto and OpenSSL produce the same SQLCipher file format; the `sqlcipher-src` CI checks this. Our database files are never moved between machines anyway: backups use their own portable encryption (#59).

### 2. Attachment and backup encryption: owner choice needed

ADR 0003 named libsodium secretstream as the candidate. The review found a problem with it on Windows.

| | A: libsodium (`libsodium-sys-stable` 1.24.6) | B: RustCrypto (`chacha20poly1305` 0.11.0 + `aead-stream` 0.6.0) |
|---|---|---|
| Construction | libsodium `secretstream` (XChaCha20-Poly1305) | XChaCha20-Poly1305 in the STREAM construction (Hoang, Reyhanitabar, Rogaway and Vizár, 2015) |
| macOS build | Compiles C from a signed source tarball bundled in the crate | Pure Rust, no C compiler |
| Windows build | **Uses prebuilt MSVC binaries that are *not* in the crate. The build script downloads them over `http://` at build time**, then checks a minisign signature. Avoidable by committing the signed archive and setting `SODIUM_DIST_DIR`, but Windows would still link prebuilt binaries while macOS builds from source | Same code on both platforms, built from source, no downloads |
| Maturity | libsodium is very widely deployed; this binding is maintained by libsodium's author | `chacha20poly1305` is widely used (138M downloads) and had a third-party audit of an earlier release. `aead-stream` is newer and less used (0.6M downloads) |
| License | MIT OR Apache-2.0, plus libsodium's ISC | Apache-2.0 OR MIT |

**Recommendation: B.**
- Identical, source-built, download-free builds on both platforms fit our offline and no-build-download policy (#34).
- It removes a second native C library.
- The construction is an established, published one: no homemade cryptography.
- The cost is a less-used streaming crate. We would wrap it in a narrow module with known-answer and tamper tests, and include it in the independent crypto review the readiness plan already requires.

If the owner prefers A, the condition is to commit the signed Windows archive and set `SODIUM_DIST_DIR`, so builds never download.

### 3. Key storage

| Platform | Choice | Notes |
|---|---|---|
| macOS | `security-framework` **3.7.0** (2026-02-20) with `default-features = false`, so its TLS features are off | Store the key bundle as a generic password item with synchronization off and the accessibility setting "after first unlock, this device only". Unsigned development builds use the login keychain. Signed releases should use the data-protection keychain, which needs a code-signing entitlement (#64). No build script, no downloads |
| Windows | `windows-sys` **0.61.2**, already in our lockfile through Tauri, plus the `Win32_Security_Cryptography` feature | `CryptProtectData` with current-user scope and no machine-wide flag. The protected envelope sits in the private data directory. Adds no new crate |

### 4. Key handling helpers

| Crate | Version | Use |
|---|---|---|
| `getrandom` | 0.4.4, already in the lockfile | Generate keys from the operating system's random number generator |
| `zeroize` | 1.9.2 | Wipe key buffers after use. Best effort only; it cannot guarantee keys never reach swap or crash dumps |

## Next step after approval: build spike (separate PR)

Add the chosen dependencies, then prove on macOS and Windows CI, with fake data only:

1. `PRAGMA cipher_version` reports SQLCipher 4.20.0, and `cipher_provider` reports CommonCrypto on macOS and OpenSSL on Windows.
2. Opening the database with a wrong key fails, and opening it with no key fails.
3. Write a fake marker string, then scan the database, `-wal` and `-journal` files and the temp directory. The marker must never appear in plaintext.
4. Temp storage is memory-only.
5. `cargo tree` shows exactly one `libsqlite3-sys`, with SQLCipher enabled.
6. Attachment stream round-trip, tamper and truncation tests, plus known-answer vectors.
7. Keychain/DPAPI store, load and delete with a test-only service name.
8. The license check passes, with `blessing` and `WTFPL` added.

The spike builds encryption only, with no history features.

## Spike results (2026-12-11)

The build spike adds the dependencies above and a `storage` module (`src-tauri/src/storage/`). The module is exercised only by tests and is not wired into the app.

| Check | Result on macOS 27.2 arm64 (local) |
|---|---|
| `cipher_version` / `cipher_provider` | `4.20.0 community` / `commoncrypto` |
| Compile options | `HAS_CODEC` and `TEMP_STORE=3` (forced by `.cargo/config.toml` `LIBSQLITE3_FLAGS`). Runtime `temp_store` = memory |
| Plaintext scan | A synthetic marker written 200 times to a table, an index and an FTS5 table never appears in the database or `-wal` files, during or after the session, including after a sort that needs temp storage |
| Wrong key, no key, damaged header | All rejected as `WrongKeyOrDamaged`. The file is left byte-for-byte unchanged and still opens with the right key |
| One SQLite per target | `scripts/check-storage-deps.mjs`: exactly one `libsqlite3-sys`, with SQLCipher, on macOS arm64/x64 and Windows x64/arm64. Runs in CI |
| Attachment streams | Round trips at 0, 1, chunk−1, chunk, chunk+1 and multi-chunk sizes. Rejects bit flips (header, body, tag), truncation (inside the header, at chunk boundaries, mid-chunk), trailing bytes, swapped chunks, the wrong key, the wrong owner context and an unknown version |
| Primitive | Matches the published XChaCha20-Poly1305 vector (draft-irtf-cfrg-xchacha-03, A.3.1). A known-answer test pins our framing |
| Keys | Independent random 256-bit database and attachment keys. Wiped on drop; `Debug` never prints them. Malformed bundles are rejected |
| OS key store | Keychain (macOS) and DPAPI (Windows) store, load and delete, and never overwrite existing keys. **Runs in CI only**, with a throwaway item (`ATRIVEO_KEYSTORE_TESTS=1`), so the developer's own keychain isn't touched |
| Licenses | 430 Cargo + 89 npm packages, all allowed after adding `blessing` and `WTFPL` |
| Version policy | `ctutils` is held at 0.4.8, because 0.4.9 is only 5 days old. `openssl-src` resolves to 300.6.1+3.6.3 (OpenSSL 3.6.3, June 2026) |

Windows results come from CI on this PR.

**Still open:**
- Compare `sqlcipher-src`'s amalgamation against the official signed SQLCipher 4.20.0 release.
- Data-protection keychain and access control for signed builds (#64).
- The key-rotation and recovery flows (#35).
