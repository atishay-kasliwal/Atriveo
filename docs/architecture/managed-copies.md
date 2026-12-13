# Managed copies of referenced files: evaluation

Status: **evaluation and proposed policy for #47.** Nothing here is implemented. Building managed copies needs the owner to approve this policy first. Until then Atriveo keeps file references only, as it does today (#46).

## What happens today

When you copy files, Atriveo stores their `file://` references and never reads their contents (`src-tauri/src/files.rs`). Opening the item shows each file's name, folder and whether it is still there. Network and removable locations aren't checked, so browsing history never wakes a remote share or a sleeping disk. If a file is moved or deleted, the item says so; Atriveo can't bring it back.

## The two options

| | Reference only (today) | Opt-in managed copy |
|---|---|---|
| What is stored | Path, name and folder | Path, plus an encrypted copy of the file's bytes inside Atriveo's data |
| After the original moves or is deleted | Item shows "missing" | Copy still available; you can save it somewhere |
| Disk use | Bytes per item | Size of every file kept, up to a quota |
| Privacy | Atriveo never reads file contents | Atriveo reads files you chose to keep. Contents are encrypted at rest like images (XChaCha20-Poly1305 STREAM) |
| Access rights | None needed beyond clipboard access | Read access to the file. macOS may ask about protected folders (Desktop, Documents, Downloads, removable and network volumes); a sandboxed release build needs security-scoped access. Windows reads under the user's own rights; files the user can't read are skipped |
| Risk | Low: no file I/O on content | Copying a large or slow file can stall; a hostile file is still only bytes and is never opened, previewed or run |
| Deletion | Nothing to clean up | Copies follow the item: deleting, retention and Delete all history remove them. The original file is never touched |

## Recommendation (proposed)

Keep **reference-only as the default and the only v1 behavior**. Add managed copies later as an explicit per-item action, not automatic capture:

1. **Consent per item, not global auto-copy.** An item's detail view offers **Keep a copy**, which copies its files now. Capture itself never reads file contents, so turning capture on can't start reading arbitrary files.
2. **Limits before any read:**
   - each file is at most 100 MB and a single item at most 500 MB
   - the default total quota is 2 GB, part of the existing history byte limit
   - only regular local files are copied: no folders, symlinks, packages, network or removable volumes
   - Atriveo checks the size before reading, then stops if the file grows past the limit while being read
3. **Same storage protocol as attachments:** encrypted staging, then rename, then commit. A crash leaves only an unreferenced blob, which startup cleans up. Copies count toward retention like other attachments. An item with copies is not protected from expiry unless you pin it or keep it as a snippet.
4. **Restoring** writes the copy to a location you choose in a save dialog. It never overwrites the original path silently and never opens or runs the file.
5. **No new trust:** copied bytes are never decoded, previewed or indexed for search. Only the existing name and folder are searchable.
6. **Visible state:** the item shows "Copy kept · 14 MB" and offers **Remove copy**, which deletes only Atriveo's copy.

## Platform notes

- **macOS:** reading files on Desktop, in Documents or Downloads, or on removable and network volumes can trigger a privacy prompt. If the request is denied, the copy fails for that file and the reference remains. A future App Sandbox build (#64) needs security-scoped bookmarks or a user-chosen file panel to read the original.
- **Windows:** copies run under the user's own rights. Files locked by another app or on offline OneDrive placeholders are skipped; reading a placeholder could start a download, so placeholders are not read. Atriveo never asks for elevation.

## States to cover when built

- **Normal:** a copy is kept and later restored with the same bytes (SHA-256 compared in tests).
- **Empty:** a zero-byte file is copied as empty.
- **Malformed:** a file that changes size during reading or exceeds a limit is skipped, with no partial copy.
- **Denied or unavailable:** missing, unreadable, locked, network, placeholder or protected-folder files are skipped. The item keeps the reference and says why in plain words.

## Decision needed

The owner approves or changes this policy (opt-in per item, limits, quota inside the history limit, no auto-copy). After approval, implementation gets its own issue under E05. Until then #46's reference-only behavior is final for v1.
