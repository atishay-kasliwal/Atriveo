# App and tray icons (#112)

Status: owner accepted the direction on 2026-12-11 and asked for a key and for light and dark versions; this revision adds both. The icons derive from the approved in-app brand mark (two stacked cards) and the approved Pearl (light) and Smoked (dark) palettes. The key on the front card stands for Atriveo's privacy focus: protected local history, and later the separately reviewed vault.

![Light (Pearl) and dark (Smoked) icons at 128, 64, 32 and 16 px, with the macOS menu bar and Windows tray icons](icon-preview.png)

| Asset | File | Notes |
|---|---|---|
| App icon, light | `src-tauri/icons/source/app-icon-light.svg` | Pearl tile, slate key. Source for all generated sets |
| App icon, dark | `src-tauri/icons/source/app-icon-dark.svg` | Smoked tile, lavender key. Ready for the macOS dark Dock icon (see below) |
| macOS app icon | `src-tauri/icons/icon.icns` | Generated from the light icon |
| Windows app icon | `src-tauri/icons/icon.ico` | 16–256 px, generated from the light icon |
| PNG sizes | `32x32.png`, `64x64.png`, `128x128.png`, `128x128@2x.png`, `icon.png` | Generated |
| macOS menu bar | `src-tauri/icons/tray-template.png` (source `tray-template.svg`) | 44 px (22 pt @2x) template image. macOS uses only its alpha channel and tints it automatically for light and dark menu bars |
| Windows tray | `tray-light.png` / `tray-dark.png` (sources `tray-light.svg` / `tray-dark.svg`) | 64 px. The app picks one from the system theme at launch and switches when the theme changes |

## Light and dark behavior

| Where | macOS | Windows |
|---|---|---|
| Menu bar / tray | Automatic (template image) | Switches with the theme Windows reports to apps |
| Dock / taskbar | Light icon for now. A dark Dock icon needs an asset catalog (`Assets.car`) built during packaging, which is tracked with installer work in #64. The dark source is ready | Windows uses one taskbar icon for both themes. The light tile reads on both |

Windows lets the taskbar ("Windows mode") and apps ("app mode") use different themes. The tray follows app mode, because that's what Tauri exposes without extra dependencies.

## Regenerating

1. Edit the SVG sources.
2. Render each SVG to a transparent PNG at its canvas size. The previews were made with Chrome through Playwright, but any SVG renderer works.
3. Run `npx tauri icon src-tauri/icons/source/app-icon-light.png -o src-tauri/icons`.
4. Delete the generated `android/`, `ios/`, `Square*Logo.png` and `StoreLogo.png` outputs, which Atriveo doesn't ship.
