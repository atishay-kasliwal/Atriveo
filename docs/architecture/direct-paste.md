# Direct paste and the paste queue (#55, with #65/#66)

Status: implemented in `src-tauri/src/paste/` and `src/Paste.tsx`. Owner direction: "start with backup and restore, then pasting" (2026-12-14). Hands-on runs in common apps are still needed (#78/#79).

## Copy or paste

| Action | What it does |
|---|---|
| **Copy** | Puts the item's text on the clipboard. Atriveo stays open. Needs no extra permission |
| **Paste into *app*** (item menu, details, or ⌘/Ctrl+Enter on a card) | Copies the text, returns to the app you came from and presses ⌘V or Ctrl+V once |
| **Paste in order** (after *Select*) | Starts a queue in the order the items were picked. Nothing is pasted until **Paste next** |

Everything is pasted as **plain text**. Pasting an item with its original formatting, or pasting images, is not built yet.

## Which app gets the paste

The target is the last app in front that isn't Atriveo. Its name is on the button before anything happens. Atriveo keeps the process ID, the window handle (Windows) and the app's name in memory only. Window titles are never read, because they can hold content.

```mermaid
flowchart TD
    A[Choose Paste into the named app] --> B{Same target as shown, still open, allowed, no keys held?}
    B -->|No| C[Explain; clipboard and windows untouched]
    B -->|Yes| D[Put the text on the clipboard]
    D --> E[Hide Atriveo and bring the target forward]
    E --> F{Target in front and clipboard unchanged?}
    F -->|No| G[Come back and explain; nothing pasted]
    F -->|Yes| H[Press the paste shortcut once]
```

- **No second choice.** If the target isn't in front within 1.5 seconds, nothing is pasted anywhere and nothing is retried.
- **Held keys.** Atriveo waits for Return and the modifier keys to be released first. A held ⌘+Return would otherwise repeat in the target, where it often means "send".
- **The text stays on the clipboard** afterwards, replacing what was there. Atriveo can't restore the earlier contents, because it may not be allowed to read them.
- **"Sent to *app*"** means the keystroke was delivered. Whether the app accepted it can't be known.

## The queue

It shows the position, the remaining items in order and the next one, with **Paste next**, **Copy next**, **Skip** and **Cancel queue**. A refused paste stays at the front of the queue. After the first paste the queue belongs to that app. If you come back from a different one, it pauses and asks whether to continue there. The queue is kept in memory only and is cleared by quitting, by starting or ending a private session, and by restoring or switching history.

## macOS and Windows

| | macOS | Windows |
|---|---|---|
| Permission | Accessibility access, requested only from the panel that appears when you first choose to paste. Copying works without it | None |
| Target | An app | One window of an app |
| Delivery | The keystroke is posted to the target's process ID, so it can't reach another app | `SendInput` goes to the focused window, checked immediately before. A focus change in that instant can't be excluded |
| Refused targets | None known | Apps running with higher rights, such as "Run as administrator". Windows would drop the keys silently, so Atriveo says so instead. It never asks for elevation |
| Shortcut key | The key that types V with Command held in the current layout | The V virtual key |

Known limits:

- macOS ties the permission to the app's signature. Unsigned development builds may lose it when rebuilt.
- Apps that use another paste shortcut don't respond.
- Pasting text with line breaks into a terminal can run commands, exactly as a normal paste does. Atriveo never presses Return.

## Evidence

- Rust tests with a pretend desktop: one keystroke on success; none when permission is missing, the target changed or quit, another app came forward, keys stayed held, or the clipboard changed.
- A CI-only test pastes synthetic text into a scratch TextEdit or Notepad document, saves it and reads it back. It prints whether it ran or was skipped on that runner.
- Playwright: the named target, exact requests, permission only on request, every refusal message, and queue order, pause, skip and cancel.
- Not covered: other apps, non-US keyboard layouts, administrator windows, Store apps and screen readers.
