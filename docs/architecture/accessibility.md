# Accessibility and localization checks

Status: automated checks in place for #77; the manual screen-reader and platform passes are still to do.

## Automated, on every pull request

| Area | Check |
|---|---|
| **Contrast** | `scripts/check-contrast.mjs` (part of `npm run build`) reads `src/tokens.css` and requires WCAG AA in light and dark: text, muted, faint and warning colors at least 4.5:1, and the focus ring at least 3:1. Each is checked against the window, dialog, hovered card and selected card backgrounds |
| **Right-to-left text** | Clipboard content (card title, card text, detail view, edit box) uses `dir="auto"`, so Arabic or Hebrew text reads right to left while English interface text stays left to right. Playwright: `right-to-left and very long clipboard text read correctly without breaking the layout` |
| **Long strings** | A 4,000-character word wraps inside its card, column and detail view (same test) |
| **Keyboard** | Playwright covers search with `/` and ⌘K, arrow keys between cards, Enter to open, ⌘C to copy, Escape to close, keyboard column moves and resizing, and the keyboard context menu |
| **Landmarks and names** | Category columns are named regions, cards are buttons named "Preview …", capture status is a live `status` element, and dialogs have headings. Playwright finds elements by role and name throughout, so a missing name fails tests |
| **Reduced motion** | `prefers-reduced-motion: reduce` turns off transitions and smooth scrolling (`styles.css`) |
| **Narrow windows** | Playwright checks that an 800-px-wide window keeps the columns in one row. Zoom is a manual check |

### Contrast change in #77

The faint label color (column counts, small labels) measured 3.1–3.7:1. It was darkened in light mode (`#85848c` → `#696870`) and lightened in dark mode (`#85818f` → `#a8a4b2`) to pass 4.5:1. Hue stays the same; faint labels are now closer to muted text.

## Manual passes still needed (#77, with #78/#79)

Use synthetic content only.

- **macOS VoiceOver:** move through the columns, open an item, edit, copy, delete and undo, change settings, and confirm every control is announced with its name and state.
- **Windows NVDA and Narrator:** the same steps.
- **Keyboard only, both OSes:** reach every control with Tab and Shift-Tab, check that the focus ring is always visible, and that nothing traps focus except open dialogs.
- **Display settings:** 200% zoom, macOS "Increase contrast", Windows contrast themes, and large text sizes.
- **Locales:** the interface is English only. Check that dates and relative times read correctly with non-English system locales, and that non-Latin clipboard text displays and searches correctly.

## Known gaps

- Interface strings aren't translatable yet; adding translations needs a string catalog (no library chosen).
- Windows contrast themes (`forced-colors`) aren't styled specifically yet.
