# Application lifecycle and local data (#33)

Status: implemented in the foundation slice (#33), 2026-12-11. Scope is limited to the owner's scoped development authorization in [#32](https://github.com/atishay-kasliwal/Atriveo/issues/32#issuecomment-7611401784). There is no clipboard capture, clipboard history or payload storage.

## What the foundation stores

| Item | Location | Contents |
|---|---|---|
| Data directory | macOS: `~/Library/Application Support/com.atriveo.workspace`<br>Windows: `%LOCALAPPDATA%\com.atriveo.workspace` | Created at launch. Mode `0700` on macOS; Windows relies on the per-user `%LOCALAPPDATA%` ACL. |
| `settings.json` | Data directory | Versioned preferences only: appearance, expanded categories and order, and the keep-running-in-background choice. No clipboard content and no paths. Mode `0600` on macOS. |
| `settings.unreadable-<unix-time>.json` | Data directory | A settings file that could not be read, set aside unchanged rather than deleted. |
| `instance.lock` | Data directory | Empty file used for the single-instance lock. |

The local (non-roaming) directory is used on Windows so that preferences, and later encrypted history, never follow a roaming profile to another machine.

The webview never receives a filesystem path. The `read_settings` and `save_settings` commands check the calling window and protocol version on every call. They reject unknown fields and accept only the seven known category IDs, without duplicates.

## Column layout (#50)

- **Order:** **‹ / ›** in each column heading move it left or right. The order is the saved `expandedCategories` list.
- **Width:** drag a column's right edge to resize it (200–800 px). With the handle focused, use ← / → (20 px steps). **Double-click**, Enter or Delete resets it to automatic.
- **Storage:** custom widths are saved as `columnWidths` in `settings.json`. They are layout only, with no content and no exclusions. Unknown categories or out-of-range widths are rejected, and older files without widths still load.

## Layouts (#51)

*Settings → Layouts* saves the current columns, with their order and widths, under a name (up to 10 layouts, names unique and up to 40 characters). **Apply** restores a layout, and **×** deletes it. Layouts are stored as `layoutPresets` in `settings.json` and validated like the live layout. Narrow windows keep the single horizontal row with horizontal scrolling, as covered by the foundation tests.

## Settings states

| State | When | Behavior |
|---|---|---|
| `firstRun` | No settings file existed | Defaults are written. The workspace opens with the default four columns. |
| `saved` | File read or written successfully | Changes are written atomically: temp file, `fsync`, then rename. |
| `recovered` | File malformed, wrong version, invalid layout or over 64 KiB | The original is renamed aside and defaults are written. The settings dialog and a screen-reader status explain that the file was kept, not deleted. |
| `unavailable` | Directory missing or unwritable, file unreadable for permission or I/O reasons, or rename failed | Preferences live in memory until quit. An existing file is never overwritten. The dialog says changes last until Atriveo quits. |

## Launch, background and quit

| Behavior | macOS | Windows |
|---|---|---|
| Window at launch | Created hidden, then shown after the single-instance check | Same |
| Second launch | Exits with status 0 and the message "Atriveo is already running." Launching from Finder normally activates the existing app instead | Exits with status 0. It does **not** yet bring the existing window forward |
| Close window, keep-running on (default) | Window hides. The app stays in the menu bar and the Dock. Clicking the Dock icon or choosing "Show Atriveo" reopens it | Window hides to the system tray. Left-clicking the tray icon or choosing "Show Atriveo" reopens it |
| Close window, keep-running off | App quits | App quits |
| Explicit quit | "Quit Atriveo" in the menu bar menu, or ⌘Q | "Quit Atriveo" in the tray menu |
| Tray or menu bar unavailable | The Dock still provides a way back, so hiding stays enabled | Closing quits instead of hiding, so the app can never become unreachable |
| Crash | The OS releases the lock. Settings writes are atomic, so a crash leaves either the old or the new file | Same |
| First run offline | No network requests. The CSP blocks external connections | Same |

## Not in this slice

- Start at login (opt-in) and the global summon shortcut. Both need plugin dependencies that have not been reviewed yet.
- Bringing the first instance forward on Windows when a second copy launches.
- Screen-lock and sleep behavior, which matters once capture and keys exist (#35+).

## Verification evidence

- Rust unit tests (13), run on macOS and in CI on macOS and Windows: first run, restart persistence, five malformed-file cases kept aside, unwritable directory, missing directory, layout validation, request field rejection, no path in responses, single-instance lock, and `0700` directory mode (Unix only).
- Playwright tests (12) with a mocked native bridge: restoring saved layout and appearance, saving changes through the core, no save on first run until something changes, recovered and unavailable messages, and the browser preview.
- Manual run on macOS 27.2 arm64 with the release build, 2026-12-11: data directory created with `0700`, `settings.json` with `0600` and defaults, second launch exited 0 with the message, and a malformed file was set aside with defaults restored. Test data was removed afterwards.
- Not yet verified: close-to-tray and reopen on Windows, and the Windows second-launch behavior. Both need a manual run on Windows (#79). On macOS, hide on close and Dock reopen need a manual check with the final icon.
