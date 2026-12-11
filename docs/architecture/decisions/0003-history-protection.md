# ADR 0003: Encrypted history and OS-protected keys

Status: accepted by owner as an architecture direction, 2026-12-10. Refs #31/#30/#59/#62. No cryptographic code or library dependency adopted.

Recommend SQLCipher Community for ordinary SQLite history/FTS and established authenticated stream encryption (libsodium secretstream was the original candidate; [ADR 0004](0004-storage-crypto-dependencies.md) selected RustCrypto XChaCha20-Poly1305 STREAM instead) for app-managed payloads. Keep separate random database/attachment keys in an OS-protected bundle: app-scoped Keychain on macOS and current-user DPAPI on Windows. Fail closed on unavailable keys; no implicit plaintext fallback. Details and alternative comparison are in [storage-security.md](../storage-security.md).

Plain SQLite plus disk encryption is simpler but does not cover app-file copies outside that OS protection. Field encryption complicates searchable content and completeness. A compulsory user master password conflicts with convenient background capture and is not recommended for ordinary history; portable backups use explicit independent passphrase protection. Crypto bindings/provider selection, file framing, KDF parameters, license obligations and all temporary-file coverage require review before implementation.

Consequences: encrypted attachments and derived data, key-loss recovery UX, backup portability, rotation/migration testing and both platform builds become first-class work. OS user unlock is not independent biometric vault protection; logged-in malware and old valid backups remain residual risks. Future vault stores/keys/consent/search/backups remain separate and require mandatory independent review. Owner acceptance is recorded in #29; this ADR grants no development authorization.
