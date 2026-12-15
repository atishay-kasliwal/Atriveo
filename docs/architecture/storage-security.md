# Storage, encryption and recovery plan

Status: owner-accepted encryption/storage direction for #31; related #35/#37/#39/#59/#61/#62. No cryptographic implementation or key exists in this package. [ADR 0003](decisions/0003-history-protection.md) records the accepted direction; exact libraries/providers and build/runtime evidence remain pending.

## Logical dataset

| Record or artifact | Contents | Lifetime and protection |
|---|---|---|
| Items and representations | Random item ID, category/manual override, timestamps, revisions, supported original bytes or blob IDs | Encrypted history; no payload-bearing filenames |
| Collections and memberships | Explicit permanent snippets, favorites and pin metadata | Same protected dataset; permanence is distinct from favorite |
| FTS and OCR | Approved local text with item/revision links | In same encrypted database; never a plaintext side index |
| Blobs | Images, rich payloads, approved preserved files, thumbnails | Random immutable IDs, authenticated encryption, encrypted staging |
| Settings/layout | Category widths/order, theme and sensitive exclusions | Protected dataset; minimal content-free bootstrap outside |
| Key envelope/bootstrap | Format version, dataset/key IDs, OS-protected key envelope on Windows | Minimal metadata, owner-only access; never raw keys |
| Diagnostics | Allowlisted event codes/counters and versions | Bounded retention; no copied strings, query text, paths, domains or key material |
| Private session | Temporary items and derived content | Bounded memory only; never this dataset |

Use OS application-data locations resolved by platform APIs, private permissions/ACLs and no world-readable temporary directory. Avoid shared/network/cloud-synced storage paths for the active dataset. File sizes, counts, access times and OS-level backups can still reveal metadata. Layout bootstrap must not duplicate exclusion lists or content titles in plaintext. Blob integrity is checked by authenticated decryption and protected lengths/digests; filenames do not expose content hashes.

## Alternatives and recommendation

| Approach | Benefit | Limitation and decision |
|---|---|---|
| Plain SQLite + permissions/full-disk encryption | Simple, fewer dependencies, OS storage baseline | App files/backups can expose history outside OS protection; do not recommend as the default privacy posture |
| Application field encryption | Can protect selected fields | Complicates FTS, migrations and complete coverage; too easy to leave indexes/plaintext derivatives |
| SQLCipher + authenticated blob encryption | Protects database contents and separate payloads using established libraries | More build/recovery complexity; must verify every transient file and both platform builds; recommended pending review |
| User-passphrase gate for every session | Additional separation from automatic OS unlock | Background capture/recovery friction; not proposed as a compulsory launch requirement |

Recommend SQLCipher Community for the SQLite store, with all ordinary indexes/metadata inside it, and libsodium secretstream for immutable external payloads and portable backup streams. Libraries/providers, bindings and pinned versions remain unselected pending maintenance, build and license review. SQLCipher documents encrypted database/journal pages but warns other temporary files need explicit handling; require memory-only SQLite temp storage, verified build options and a scan of WAL/journal/temp artifacts using synthetic markers. [SQLCipher design](https://www.zetetic.net/sqlcipher/design/). Check required notices and provider dependencies against [SQLCipher licensing](https://www.zetetic.net/sqlcipher/license/); this does not select the project license. Libsodium documents an authenticated streaming API suitable for bounded file processing. [Secretstream](https://doc.libsodium.org/secret-key_cryptography/secretstream). **Update (ADR 0004, owner accepted 2026-12-11):** attachment and backup streams use RustCrypto XChaCha20-Poly1305 STREAM (`chacha20poly1305` + `aead-stream`) instead of libsodium. On Windows, libsodium links prebuilt binaries that its build script downloads at build time.

Encryption must not be disabled silently to satisfy startup or performance targets. If key access fails, stop capture, protect existing files and show recovery options. OS disk encryption remains recommended independently; the app cannot enforce it or protect against an already compromised logged-in user.

## Keys and lock states

Generate independent random 256-bit database and attachment-domain keys using the selected library's secure generator; do not derive one by a homemade hash of the other. Keep a versioned protected key bundle with dataset ID and rotation generation. Any per-file derivation must use an established reviewed KDF with domain separation, not a new algorithm. The exact envelope serialization and Rust binding need a security review before code.

On macOS, store the bundle using Keychain Services with access policy scoped to the signed app and no intentional sync; verify the actual chosen Keychain class, access controls, lock behavior and update identity on supported systems. [Apple Keychain Services](https://developer.apple.com/documentation/security/keychain-services). On Windows, protect the bundle with current-user DPAPI, store the protected envelope under a restrictive ACL, and avoid machine-wide protection. DPAPI is normally tied to the user and computer, so it is not a portable backup key. [Microsoft CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata). Neither mechanism grants reliable protection against all processes acting as the logged-in user; no biometric-per-read claim is made.

States: uninitialized → provision keys and dataset; unlocked → capture allowed; locked/unavailable → capture stopped and handles closed; damaged/missing → recovery only. Failed provisioning deletes only newly created incomplete artifacts; it never replaces an existing dataset. Never store raw keys in logs, JavaScript, environment variables, URLs or project configuration. Best-effort zeroization limits key lifetime but cannot guarantee absence from OS memory snapshots. Rotation stages new generation keys, re-encrypts in resumable batches with an encrypted progress record and verifies completion before removing old references. Old exports/backups remain separately recoverable; rotation cannot revoke them.

## Attachment commit protocol

SQLite and filesystem updates are not one transaction. Treat publication as a recoverable protocol:

1. Validate eligibility, caps, generation and revision. Allocate a random immutable blob ID and write ciphertext to private staging on the same filesystem as the final blob directory.
2. Finish authenticated stream output, flush the file, rename to its final immutable location and use the supported OS durability operations. Never claim rename alone guarantees power-loss durability on every filesystem.
3. Recheck eligibility under the storage writer's barrier and commit metadata/representation references, FTS changes and ownership in one SQL transaction. Only then publish the item to queries.
4. A crash before commit leaves an unreferenced blob. Startup reconciliation removes it after checking in-progress restore/backup pins. A missing/invalid referenced blob marks the item unavailable and offers recovery; it never crashes browsing.

A crash after commit but before UI notification is handled by querying the committed revision on restart. Disk-full, permission denial or failed commit must not produce a visible phantom item. Derived blobs follow the same protocol and must match the live item revision. Reference counts and a protected deletion queue prevent a shared blob being deleted while still owned. Hold a backup lease before snapshotting so garbage collection cannot remove snapshot-referenced blobs.

## Retention, deletion and private transitions

Propose normal expiration by age/item/byte limits; pins and explicitly permanent snippets/collections are exempt from automatic eviction, favorites alone are not. When exempt data fills the quota, pause new persistence and ask the user to manage storage; never silently delete permanent content. Exact default days/items/bytes remain product decisions in #39. File references are not preserved copies by default; opt-in copies consume managed storage and never authorize deletion of the original.

Ordinary deletion may use a bounded undo record in the protected dataset; undo content counts toward quota and must expire. Privacy purge bypasses undo. It increments a generation, cancels workers and exports, establishes the writer barrier, deletes records/FTS/OCR/blob ownership, removes queued/temporary derivatives and then reconciles owned blobs. Restart must resume a pending purge before capture. Full dataset deletion also removes OS key material after verifying the target dataset; it does not claim SSD-sector erasure or removal of OS clipboard history, backups or exported copies. Clearing the system clipboard is separate and must compare the current sequence before overwriting another app's content. Private content never enters persistent undo or export.

## Backup, restore and migration

Never copy a live .db file alone. Propose pausing dataset mutations for a consistent encrypted SQLite snapshot through a supported backup API, plus a lease on the immutable blob set. Read the snapshot's blob manifest and package exactly those blobs, protected settings and version metadata. Resume capture after the snapshot/lease exists; all retained artifacts remain encrypted. SQLCipher destination-key behavior and actual backup API integration require verification; SQLite's backup API explains snapshot semantics, not attachment or encryption completeness. [SQLite backup API](https://www.sqlite.org/backup.html).

A portable backup must not rely only on the current device's OS key. Recommend an explicit user backup passphrase, independently generated backup key and an authenticated versioned manifest/stream using established library APIs. Derive passphrase protection with libsodium's documented password-hashing API, recording algorithm/salt/cost parameters; exact parameters require hardware testing and bounded import limits. [Libsodium password hashing](https://doc.libsodium.org/password_hashing/default_phf). The portable authenticated envelope must contain the dataset data-key bundle protected inside the independently encrypted backup stream, or re-encrypt every snapshot/blob under export-specific keys; merely packaging encrypted blobs without recoverable keys is invalid. Recommend the first route for a bounded v1 format: never emit unprotected keys outside the authenticated stream. No forgotten-passphrase recovery promise. Plaintext text/image exports need explicit warning/confirmation and exclude private content and the future vault. Do not include the active OS-protected envelope as a substitute for portable recovery.

**Update (#59, implemented for ordinary history):** the second route was built instead of the recommended first one. Each backup gets a random backup key and a one-time database key, and attachments are re-encrypted into the backup stream, so the device's own keys are never in the file. The cost is re-encrypting attachments on each backup, which also checks that every one can be read. Passphrases use Argon2id from RustCrypto `argon2` (256 MiB, 3 passes, 4 lanes; imports accept 8 MiB–1 GiB, 1–10 passes, 1–8 lanes). Mutations are not paused: a read snapshot plus a lease on attachment files gives the same consistency. Format and behavior: [history storage](history-storage.md#backup-and-restore-59). No independent cryptographic review has been done.

Restore uses the authenticated portable key bundle only in core memory, verifies the snapshot and payloads, and re-encrypts imported content into a fresh local dataset/key bundle protected by the destination OS. Restore authenticates before publishing, rejects path traversal/symlinks/oversized manifests and decompression bombs, and uses a separate private staging dataset. Recheck free space, schema compatibility, references and authenticity before activating. Recommend replacing the current dataset only after a consistent pre-restore backup and user confirmation; merge/dedup import is a separate operation. Cancellation/key failure leaves the original active dataset intact. A crash-safe activation record and startup reconciliation retain the previous generation until the replacement opens successfully; do not assume an atomic directory swap across both OSes.

**Update (#59):** the current history is kept in place instead of being copied to a pre-restore backup. The activation record is one small file, `active-history.json`, replaced by a single rename; no directory is swapped. The restored history must open before the record changes. There is no explicit free-space check: a full disk fails before activation.

Migrations run with capture paused and a validated backup, in transactions where supported. Record format and schema versions, test interruption at each step and reject downgrade opens of a newer dataset. A prior app binary is not a safe rollback if its schema is incompatible. Recovery creates no plaintext emergency copy. Corrupted content is quarantined with consent, excluded from diagnostics, and never silently sent to a service.
