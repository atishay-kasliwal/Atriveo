# Encrypted history storage (#37, #35, #62, #59)

Status: implemented in `src-tauri/src/storage/`. The app opens (or creates) the encrypted history at launch and shows its status in Settings, with *Delete all history* and, for unreadable history, *Set aside and start fresh*. Items are added only while [capture](clipboard-capture.md) is turned on. Built on the ADR 0004 libraries.

## Layout

| Path (in the app's local data directory) | Contents |
|---|---|
| `active-history.json` | Written by the first restore. Names the history in use and the one kept from before it (random IDs only). Without it, the history in this folder is used |
| `history-<random id>/` | A restored history, with the same layout as below and its own keys |
| `history.db` (+ `-wal`, `-shm`) | SQLCipher database: items, representations, attachment index and the full-text search index. Every page is encrypted |
| `blobs/<random id>` | Encrypted attachment files (XChaCha20-Poly1305 STREAM), for representations over 64 KiB. Names are random 128-bit IDs, never derived from content |
| `staging/` | Encrypted files being written. Anything left here after a crash is removed on the next open |
| Keychain item / `*.keyenvelope` | The key bundle (database key + attachment key), held by the OS key store |

Schema version 1 (`user_version`):
- `items`: random ID, category, timestamps, revision, pinned, permanent.
- `representations`: one row per format. Data is inline, or a reference to an encrypted blob; never both.
- `blobs`
- `items_fts`: FTS5.

Tables are `STRICT`, with CHECK constraints on category and representation shape.

## Behavior

| Situation | What happens |
|---|---|
| First open, no keys, no database | Generate independent random keys, store them in the OS key store, create the database. If anything fails, remove only what was just created |
| Keys present | Open with them. Wrong key or damage → `WrongKeyOrDamaged`; the file is never replaced |
| Database exists but keys are missing | `KeysMissing`: recovery only. A new empty history is never created over the old one |
| Database from a newer app version | `NewerSchema`; the file is left untouched |
| Migration fails part-way | That migration's transaction rolls back; the database stays at the previous version |
| Every open | `PRAGMA quick_check`. Damage → `Damaged`, and the file is left as it is |
| Before migrating an existing schema (version ≥ 1) | Full check: SQLCipher `cipher_integrity_check` (HMAC of every page) plus `integrity_check`. Then an encrypted safety copy `history.pre-migration-v<N>.db` is made with `sqlcipher_export`, under the same key and never in plaintext. The copy is removed only after the migrated database passes a full check. A copy left by an interrupted attempt is never overwritten |
| History cannot be opened (missing keys, wrong key, damage) | Only on an explicit user action, `recovery::set_aside` moves `history.*`, `blobs/` and `staging/` into `recovery-<time>/` so a new history can start. Nothing is deleted, and preferences stay. The set-aside copy still opens with its original keys |
| Insert | Large formats are encrypted to `staging/`, flushed and renamed into `blobs/`. Then one SQL transaction adds the item, its representations and its search text. The item is visible only after commit |
| Crash after a file is written but before commit | The unreferenced file and any staging leftovers are removed on the next open (`OpenReport.orphan_files_removed`) |
| Referenced attachment file missing | The item still lists. Reading that format reports `BlobMissing`; browsing never crashes |
| Delete | One transaction removes the item, its representations, search entry and blob rows. Files are removed after commit; a crash in between leaves orphans that the next open cleans up |
| Privacy purge | Advances the privacy generation, deletes every row and search entry, truncates the WAL, VACUUMs (with `secure_delete` on), then removes every attachment file |
| Write that started before a purge (or, later, pause/lock/private mode) | Rejected as `Superseded` at the writer barrier, and its staged files are discarded. It can never publish after the privacy change |
| Destroy dataset | Remove the database and its WAL, any migration safety copies, attachment and staging files, and set-aside `recovery-*` folders, then delete the OS-held keys. Preferences (`settings.json`) are kept, because they are not history |
| List | Newest first, optional category, at most 100 per page, stable keyset cursor (`updated_at`, `id`) |
| Search | Every word is quoted as an FTS5 prefix term, so user input is never interpreted as query syntax. Control characters are stripped |
| Formats | Must be MIME-style `type/subtype`, at most 16 per item, no duplicates |

Limits that remain proposals for #39 and #70: the 64 KiB inline threshold, 100 items per page, 256 KiB of search text per item, and a 240-character preview.

**Not claimed:** erasure of SSD sectors, OS backups or exported copies. Protection against software already running as the logged-in user. Pause, lock and private mode themselves (they need capture, #60/#61); only the barrier they will use exists.

## In the app

| Health (from `history_status`) | Settings shows | Action offered |
|---|---|---|
| `ready` / `created` | "Encrypted on this device · N items." | *Delete all history* when N > 0, behind a confirmation step |
| `keysMissing` / `damaged` | That history can't be unlocked or read and has not been changed | *Set aside and start fresh*: moves it to `recovery-<time>/`; nothing is deleted |
| `newerVersion` / `keystoreUnavailable` / `unavailable` | Explanation that nothing was changed | None |

The commands check the calling window and protocol on every call. The destructive ones also require a fixed confirmation phrase (`delete-all-history`, `set-aside-history`). Responses are content-free: health, an `encrypted` flag and the item count. A launch creates the macOS Keychain item `com.atriveo.workspace.history` / `default`, or on Windows the DPAPI envelope file in the data directory.

## Backup and restore (#59)

*Settings → Backup* saves the whole history to one encrypted file and restores it on the same or another computer, macOS or Windows. The code is in `storage/backup.rs` (format), `storage/active.rs` (which history is in use) and `storage/service.rs`.

**What a backup contains:** every item with its formats, attachments, collections, retention limits and app exclusions, plus the theme, column layout and saved layouts. **What it never contains:** private sessions, items waiting in Undo, this device's keys, the files that file references point to, and anything from the future vault.

### File format (version 1, `.atriveobackup`)

| Part | Contents |
|---|---|
| Header, 109 bytes | Magic and version, Argon2id cost, random salt and nonce, and a random backup key sealed with the passphrase key (XChaCha20-Poly1305). The cost and salt are authenticated |
| Body | One XChaCha20-Poly1305 STREAM, bound to the header: a manifest, a one-time key, an SQLCipher copy of the database under that key, then the attachment contents |

- **Passphrase:** at least 12 characters, hashed with Argon2id (256 MiB, 3 passes, 4 lanes). One hash took 0.36 s on the development Mac; other machines are not measured. There is no recovery for a forgotten passphrase.
- **Device keys stay on the device.** `storage-security.md` offered two routes: put the device's keys inside the encrypted stream, or re-encrypt under keys made for the export. This uses the second one, so a leaked backup and passphrase never expose the keys of the live history.
- **Visible to anyone with the file:** that it is an Atriveo backup, its size, and the hashing cost.

### Making a backup

1. The system's save dialog picks the place. The core opens it, so the window never sees or sends a path.
2. A database snapshot and a lease on its attachment files are taken together. Capture continues, and deleted attachments stay until the backup has read them.
3. The file is written beside its destination under a temporary name, read back and checked in full, then renamed. A failure leaves an earlier backup with that name as it was.
4. A privacy purge or the start of a private session cancels a backup in progress.

Attachments that are already missing or damaged don't stop a backup. They are left out and counted in the result.

### Restoring

1. The backup is decrypted and checked into a **new** history folder with new keys. The current history isn't touched.
2. One atomic rename of `active-history.json` switches to it. A crash before that leaves the old history in use, and the next launch removes the unfinished folder.
3. The earlier history is kept, encrypted. Settings offers **Switch to it** and **Delete it**. A second restore replaces the kept one, and the form says so first. **Delete all history** removes both.

| Situation | Result |
|---|---|
| Wrong passphrase, another kind of file, newer format, damage, full disk | A distinct message; nothing is changed |
| Current history can't be opened | Restore is still offered; the unreadable history is kept |
| Items are older or larger than the limits allow | The limits that would delete them are lifted, and the result says so |
| App exclusions differ | Both lists are kept, so a restore never starts capturing from an app that was excluded here |
| Capture, summon shortcut, background behavior | Never changed by a backup |
| `active-history.json` is damaged, or missing while restored histories exist | Reported as unreadable history. Nothing is guessed, replaced or removed |

**A backup file is untrusted input.** Its database is never used directly. Rows are copied one at a time into this app's own schema after validation. Files with triggers or views, or where an expected table is missing or virtual, are refused. Other tables are never read. Sizes and hashing costs have fixed limits. Nothing in the file names a path.

**macOS and Windows:** the format is the same on both. The dialogs are native on each, and new keys go to the Keychain or a DPAPI envelope.

**Not built yet (#59 stays open):** merging a backup into the current history, exporting selected items as plain text with a warning, a cancel button, and a free-space check before starting (a full disk fails safely instead).

**Limits of protection:** a backup keeps items you delete later, until you delete the file. Restoring an old backup brings them back.

## Retention and limits (#39)

Limits are stored in the encrypted database (schema v4, `retention`) and edited in *Settings → Keep history*. `0` means no limit.

| Limit | Default (proposed; adjustable) | Choices in the UI |
|---|---|---|
| Age | 90 days | 1 week, 1 month, 3 months, 1 year, forever |
| Items | 5,000 | 1,000, 5,000, 20,000, no limit |
| Size (all stored formats) | 2 GB | 512 MB, 2 GB, 10 GB, no limit |

**Enforcement:** the oldest unpinned items beyond any limit are deleted through the normal delete path, which removes their search entries and attachment files. This runs at startup, right after each new item, once a minute, and immediately when limits change or an item is unpinned.

**Pinned items are never removed automatically.** If pinned items alone exceed the item or size limit, capture switches to **Storage full**. It stops saving new copies and explains how to make room: unpin, delete or raise the limit. It never deletes pinned items.

The defaults are proposals recorded for #39. The owner may adjust them.

**Duplicates (#38):** copying identical content (same formats and bytes) moves the existing item to the top instead of storing it twice. The fingerprint is a SHA-256 kept inside the encrypted database.

## Organizing items (#40, #45, #48)

- **Move to category** (#40): item details include a category picker for correcting the automatic classification. Copying identical content again keeps the corrected category.
- **Permanent snippets** (#48): **Save as snippet** moves an item to *Snippets* and marks it permanent. Like pinned items, permanent items are never removed by retention. **Remove from snippets** clears the flag.
- **Color formats** (#45): color items show HEX, RGB and HSL, computed locally from the stored text. Saved palettes remain open in #45.

## File references (#46)

Copied files are stored as `text/uri-list` **references only**, and their contents are never read.

Item details list each file's name and folder with an availability state, checked **only when the item is opened**:
- **Available.**
- **Moved or deleted:** a local path that no longer exists.
- **Not checked (network or removable drive):** paths under `/Volumes` or `/Network` on macOS, UNC shares or non-system drives on Windows, and `/mnt` or `/media` on Linux are never touched. Viewing history cannot wake a disk or reach a remote share.

Opening files or revealing them in the file manager, and optional managed copies (#47), remain open.

## Collections and palettes (#48, #45)

- **Storage:** collections live in the encrypted database (schema v6: `collections` and `collection_items`). Names are unique (case-insensitive) and at most 60 characters.
- **Adding items:** item details show a *Collections* group of checkboxes, and **New collection…** creates one and adds the item.
- **Viewing:** the header **Show** menu switches the workspace between *All history* and one collection, still laid out in category columns.
- **Deleting:** **Delete collection** removes the collection but keeps its items.
- **Retention:** items in any collection are **exempt from automatic retention**, like pinned and permanent items.
- **Palettes:** a collection of color items is a saved palette (#45), shown in the Colors column with HEX, RGB and HSL details.

## Bulk actions and undo (#58)

- **Select** (header, desktop history only) turns card clicks into selection. A bar then offers **Pin**, **Unpin** and **Delete** for up to 500 items at once.
- **Deleting** (single or bulk) hides items immediately: they leave lists, search and counts (schema v5, `deleted_at`). An **Undo** bar appears.
- **Undo window:** deleted items can be restored for **10 minutes**. After that the retention pass, which runs every minute, deletes them permanently, attachment files included.
- **A privacy purge bypasses undo** and removes deleted items at once, as `storage-security.md` requires.
- **Duplicates and retention** ignore deleted items, so re-copying deleted content creates a fresh item.

## Editing text (#41)

- **Editing:** **Edit** in item details replaces an item's plain text, in a single transaction that updates the text, the search index and the revision.
- **The original is kept:** the first edit keeps the original as `text/plain;original`. Later edits never replace that original.
- **Conflicts:** edits carry the revision the user opened. If the item changed meanwhile, the edit is refused (`Conflict`) and the UI says so, so nothing is silently overwritten.
- **Duplicates:** an edited item drops its content fingerprint, so copying text that matches an edit creates a new item rather than "refreshing" the edited one.
- **Limits:** texts stored as attachments (over 64 KiB) and items without plain text are not editable yet.

## Code and link details (#42, #43)

Both are computed locally and offline (`src/content.ts`):

- **Code:** a best-guess language label (JSON, Rust, TypeScript, JavaScript, Python, SQL, HTML, CSS, Shell, Go, Swift, Java, C/C++) on cards and in details, plus a line count. It's heuristic: two matching signals are required, otherwise the label is just "Code".
- **Links:** the site and path are shown, with a warning for links that don't use HTTPS. **Atriveo never opens or fetches links by itself.** Optional metadata (titles, icons) would need explicit consent and an address policy (#43), and is not implemented.

## Diagnostics (#62)

`storage/diagnostics.rs` keeps an in-memory log of at most 200 events. An event can only be one of a fixed list of codes (for example `storage.purge.completed` or `storage.error.wrong_key_or_damaged`), with an optional count and a timestamp. Errors are mapped to a code, and their details, such as an underlying SQLite message or I/O text, are discarded. Nothing is sent anywhere. Export is a user action that produces JSON with the app version, the OS and the events. By construction, diagnostics cannot contain clipboard content, URLs, file names, queries, paths or keys.

## Evidence

135 Rust tests, run on macOS locally and in CI on macOS and Windows. The storage tests cover:

- Inline and attachment round trips, plus a plaintext marker scan of every file during and after the session.
- Paging across 250 items with no duplicates, and category filtering.
- Hostile search queries.
- Invalid formats.
- Delete removing files.
- Purge plus a stale in-flight write being rejected.
- Crash orphans cleaned on reopen.
- Missing attachment reported.
- Wrong keys failing closed.
- Destroy removing everything.
- Schema migration atomicity and newer-version refusal.
- Diagnostics (#62):
  - Codes are unique.
  - A synthetic marker, path and URL inside errors never reach the export.
  - The log is bounded and clearable.
  - Destroy removes safety copies and recovery folders but keeps preferences.
- Backup and restore (#59):
  - Everything above round-trips into a new history with new keys, including an empty history.
  - Bytes changed in each part of the file, truncation and trailing data are refused, and so are well-formed files with hostile contents.
  - A failed backup leaves an earlier file alone, and a failed or interrupted restore leaves the current history in use.
  - Restore, switch back, second restore, delete, and a lost or damaged `active-history.json` across relaunches.
  - Argon2id matches the RFC 9106 vector and a value computed with OpenSSL.
  - Not covered: the native dialogs, and a backup moved between a real Mac and a real Windows PC (#78/#79).
- Recovery (#35):
  - Healthy history passes both checks.
  - A tampered page is detected and the file is left unchanged.
  - The encrypted safety copy contains no plaintext, opens only with the right key and is never overwritten.
  - Set-aside moves history without deleting it.
