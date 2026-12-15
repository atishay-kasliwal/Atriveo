# Atriveo brand kit

Status: proposed brand assets for the website, README, documentation, release notes and store listings. Tracked in #222. The mark, colors, radii and shadows come from the owner-approved Pearl and Smoked design and app icon. The typefaces, wordmark, voice and extra icons are proposals. Nothing here changes the app or grants design, stack or development approval.

Inside the app, `src/tokens.css` and `src-tauri/icons/` stay the source of truth.

## Contents

| Path | What it is |
| --- | --- |
| `logos/` | 20 outlined SVG logo files: 5 layouts in 4 colorways |
| `icons/svg/` | 43 line icons using `currentColor` |
| `icons/ink/`, `icons/lavender/` | The same icons in brand ink (#29292C) and lavender (#AAA0C4) |
| `icons/atriveo-icons-sprite.svg` | All icons as `<symbol id="atv-<name>">` for `<use href>` |
| `icons/icons.json` | Icon names, groups and path data |
| `fonts/` | Manrope, Inter and JetBrains Mono variable woff2 files with their licenses |
| `tokens.json` | Brand colors (both themes), type scale, spacing, radius and shadows |

## Who it is for

People who copy all day: developers, designers, writers, researchers and students who juggle snippets, links and screenshots and want them back later, without sending them to a server.

## Voice

Atriveo sounds like a tidy desk: quiet, exact and on your side.

- **Calm, not clever.** Short plain sentences. "Everything you copy, in one place." not "Supercharge your clipboard!"
- **Local and honest.** Say what stays on the device and what doesn't. "Clipboard content never leaves this device." Never imply sync or cloud features that don't exist.
- **Helpful in the moment.** Empty states and errors say what to do next: "Copy something to start your workspace."
- **No hype.** No exclamation marks, no "AI-powered", no emoji in product copy.

Taglines: "A calm, local home for everything you copy." / "Keep the useful things close." / "Your clipboard, organized. Offline."

## Logo

The mark is the approved app icon's two stacked rounded cards, with a key on the front card for privacy and a short bar for a pasted line. The wordmark is "Atriveo" in Manrope at a semibold weight, tightened slightly and drawn as outlines, so it needs no font to show.

| File | Use |
| --- | --- |
| `atriveo-lockup-horizontal-*` | Default lockup: website header, README, docs |
| `atriveo-lockup-stacked-*` | Square spaces: social avatars, posters, store art |
| `atriveo-mark-*` | The mark alone at 32px and up |
| `atriveo-mark-small-*` | The mark at 16 to 31px (favicons, tabs). It drops the key and bar, which blur below 32px |
| `atriveo-wordmark-*` | The name alone, where the mark already shows nearby |

Colorways: `light` for light grounds (ink #29292C front card, #85848C back card, slate #687E9F key), `dark` for dark grounds (#EEEAF0, #85818F, lavender #AAA0C4 key), `mono-ink` and `mono-white`.

- **Clear space:** at least the height of the wordmark's capital A (a third of the mark's height for the mark alone).
- **Minimum size:** horizontal lockup 96px wide, mark 32px, small mark 16px.
- **Don't:** recolor outside the four colorways, add shadows, gradients or outlines, stretch, rotate, or use the light colorway on a dark ground.

The app and tray icons are the existing files in `src-tauri/icons/source/` and are not duplicated here.

## Color

Neutral first: warm off-white and graphite carry almost everything, and one cool accent per theme marks focus, selection and meaning. Clay is a warm supporting tone for illustration and marketing only.

| Token | Pearl (light) | Smoked (dark) | Use |
| --- | --- | --- | --- |
| desktop | #E7E2DB | #17171D | Page background behind the window |
| surface | #F4F1ED | #27272E | Main surface |
| card | #FBF9F6 | #302F37 | Cards and raised panels |
| ink | #29292C | #EEEAF0 | Primary text, the wordmark |
| ink-muted | #62636E | #B0ACB8 | Secondary text, icons at rest |
| ink-faint | #85848C | #85818F | Placeholder and disabled text only |
| accent | #687E9F | #AAA0C4 | Icons with meaning, focus rings, the key |
| accent-text | #4F6384 | #AAA0C4 | Links and text buttons |
| warning | #8B623D | #D0AD86 | Warnings |
| brand-clay | #B29A8B | #B29A8B | Illustration and marketing fills |

Contrast (WCAG 2.x), measured on `surface`:

- ink 12.9:1 (Pearl) and 12.5:1 (Smoked); ink-muted 5.3:1 and 6.7:1; lavender 6.0:1 on Smoked; warning 4.8:1 and 7.1:1.
- **Below 4.5:1, flagged:** slate #687E9F is 3.7:1 on Pearl, so use `accent-text` #4F6384 (5.4:1) for text there. `ink-faint` is 3.3:1 and 3.9:1, kept from the app for placeholders, disabled text and text 18px or larger. Clay is 2.4:1 on Pearl, so use it as a fill only (ink text on clay is 5.5:1).

## Typography

- **Manrope** (`display`) for the wordmark, headlines and social graphics, weights 600 to 650 with tight tracking.
- **Inter** (`sans`) for website and documentation text.
- **JetBrains Mono** (`mono`) for code, commands and keyboard shortcuts.
- **In the app**, the platform font stays (SF on macOS, Segoe UI on Windows), as the approved design specifies. `tokens.json` records the in-app sizes for reference.

All three faces are under the SIL Open Font License 1.1; the license texts are next to the font files.

## Iconography

43 line icons for content types, workspace actions, privacy and capture controls, and settings, drawn to sit beside the lucide icons the app already uses.

- 24px grid, 2px inner padding; 1.5px stroke; round caps and joins; no fills.
- Rounded rectangles echo the stacked cards of the mark (copy, paste, collection, paste queue and history).
- `ink-muted` at rest, `ink` on hover, `accent` when the icon carries meaning, such as local-only or an active capture state.
- 16px in dense UI, 20px in toolbars, 24px for website features.

Groups: content types (text, code, link, image, color, file, snippet, vault), workspace (search, copy, paste, paste-plain, paste-queue, pin, favorite, collection, edit, delete, history, scan-text, drag, minimize, restore, columns, add, close, check, more, open-link), privacy and capture (local-only, pause-capture, resume-capture, private-session, exclude-app, warning) and app (settings, shortcut, export, import, appearance-light, appearance-dark, appearance-system, menu-bar). The vault icon is for the planned future vault only.

## Shape and space

Soft rounded rectangles: 7px buttons, 10px cards, 14px dialogs, 19px for the window. Spacing runs on a 4px base. Surfaces are glass in the app (`surface` is the solid fallback) with a long, soft window shadow and almost no card shadow.
