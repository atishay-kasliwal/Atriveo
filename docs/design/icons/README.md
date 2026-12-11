# App and tray icons (#112)

Status: proposed for owner review. The icons derive from the approved in-app brand mark, which is two stacked cards with the back one quieter. They use the approved Pearl palette and slate focus accent, and introduce no new visual direction.

![Icon at 128, 64, 32 and 16 px on light and dark backgrounds, with the macOS menu bar and Windows tray icons](icon-preview.png)

| Asset | File | Notes |
|---|---|---|
| App icon source | `src-tauri/icons/source/app-icon.svg` | 1024 px canvas, 824 px rounded tile on the macOS icon grid |
| macOS app icon | `src-tauri/icons/icon.icns` | Generated with `npx tauri icon` |
| Windows app icon | `src-tauri/icons/icon.ico` | 16–256 px, generated |
| PNG sizes | `src-tauri/icons/32x32.png`, `128x128.png`, `128x128@2x.png`, `64x64.png`, `icon.png` | Generated |
| macOS menu bar | `src-tauri/icons/tray-template.png` (source `tray-template.svg`) | 44 px (22 pt @2x). Template image: macOS uses only the alpha channel and tints it for light and dark menu bars. The two cards are simplified, with no content lines, so it stays crisp at 22 pt |
| Windows tray | `src-tauri/icons/tray-color.png` (source `tray-color.svg`) | 64 px colored icon on a Pearl tile, readable on light and dark taskbars |

## Regenerating

1. Edit the SVG sources.
2. Render each SVG to a transparent PNG at its canvas size. The previews were made with Chrome through Playwright, but any SVG renderer works.
3. Run `npx tauri icon src-tauri/icons/source/app-icon.png -o src-tauri/icons`.
4. Delete the generated `android/`, `ios/`, `Square*Logo.png` and `StoreLogo.png` outputs, which Atriveo doesn't ship.
