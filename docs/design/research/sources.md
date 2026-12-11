# UI research source register

Collected on 2026-12-10. Primary product sources and official platform/accessibility guidance were used. No third-party ranking is treated as product evidence. Dates on vendor pages are their own publication claims, not proof that a downloaded native build was tested.

## Copy Haste

| ID | Source | Method and usable evidence | Limits |
|---|---|---|---|
| CH-01 | [Official product page](https://www.copyhaste.app/) | Current HTML/text read directly; feature descriptions and links to product images | Marketing claims; no native-app test or performance validation |
| CH-02 | [Support](https://www.copyhaste.app/support) | Direct HTTPS retrieval, HTTP 200; parsed readable text on panel entry, copy/paste permissions and shortcut conflicts | Web search reader could not open this route; direct fetch succeeded |
| CH-03 | [Changelog](https://www.copyhaste.app/changelog) | Direct HTTPS retrieval, HTTP 200; historical examples about shortcut recording, pin navigation, preview sizing and sensitive-content filters | Historical fixes are not asserted to remain current defects |
| CH-04 | [Privacy](https://www.copyhaste.app/privacy) | Direct HTTPS retrieval, HTTP 200; reviewed current policy text, including optional sync and preview requests | Vendor statement, not independent verification; prior snapshot differs |
| CH-05 | [Terms](https://www.copyhaste.app/terms) | Direct HTTPS retrieval, HTTP 200; checked product/free-versus-paid context | No legal analysis or copying of terms; no price recommendation |
| CH-06 | [Panel-size promotional image](https://www.copyhaste.app/covers/panel-size-cover.jpg) | Downloaded to temporary research storage and visually inspected | Still image; native dimensions/timing not measurable |
| CH-07 | [Code promotional image](https://www.copyhaste.app/covers/code-detection-cover.jpg) | Downloaded and visually inspected for window/context and content treatment | Background editor is not Atriveo or the clipboard app itself |
| CH-08 | [List/grid promotional image](https://www.copyhaste.app/images/cover-mention-list-grid-view.jpg) | Downloaded and visually inspected | Selected media view only |
| CH-09 | [Item-preview promotional image](https://www.copyhaste.app/images/cover-mention-item-preview.jpg) | Downloaded and visually inspected for selection/preview relationship | Modifier and actual placement behavior not tested interactively |
| CH-10 | [Paste promotional example](https://www.copyhaste.app/covers/paste-anywhere-cover.jpg) | Downloaded and visually inspected | Target-application illustration does not establish clipboard focus reliability |

Temporary vendor images/HTML were not added to repository assets. The concept boards are original SVGs using fictional/synthetic content. No vendor logo, font, artwork or screenshot is redistributed in the review package.

## Comparison products

| ID | Source | Use in this report |
|---|---|---|
| CP-01 | [Paste official site](https://pasteapp.io/) | Visual history/search/pinboard comparison |
| CP-02 | [Maccy official repository](https://github.com/p0deje/Maccy) | Keyboard-first retrieval and official project identity |
| CP-03 | [CopyQ official site](https://hluk.github.io/CopyQ/) | Tabs, editing, commands and shortcut comparison |
| CP-04 | [PasteBar official site](https://www.pastebar.app/) | Cross-platform local history and collection/board comparison |

No comparative speed, privacy-security superiority, feature-absence or accessibility-conformance result was inferred from marketing pages.

## Platform and accessibility guidance

| ID | Source | Design implication |
|---|---|---|
| UX-01 | [Apple panels, official Markdown](https://developer.apple.com/design/human-interface-guidelines/panels.md) | Distinguish quick supplementary panels from persistent management windows; do not adopt a HUD indiscriminately |
| UX-02 | [Microsoft keyboard interactions](https://learn.microsoft.com/en-us/windows/apps/develop/input/keyboard-interactions) | Logical focus, tab groups, internal navigation and keyboard access |
| UX-03 | [Microsoft accessibility overview](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-overview) | Plan native accessibility semantics and Windows assistive-tool validation |
| AX-01 | [W3C text contrast](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html) | Proposed text contrast baseline |
| AX-02 | [W3C non-text contrast](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html) | Essential controls/states must not depend on faint separators |
| AX-03 | [W3C target size](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum) | Evaluate target dimensions/spacing and relevant exceptions |
| AX-04 | [W3C dragging movements](https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements) | Provide non-drag pointer alternatives as well as keyboard access |
| AX-05 | [W3C focus not obscured](https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum) | Keep focused content clear of dock, previews and sticky elements |

WCAG is used as a design/test baseline where applicable, alongside native platform requirements. No formal desktop conformance certification is asserted.

## Open evidence gaps

Native binary version and behavior; real keyboard/focus/permission flows; minimum window dimensions; exact font/material/motion values; OS source-attribution and paste restrictions; accessible semantics; memory/CPU/startup/search benchmarks; screen-sharing concealment; and real participant outcomes remain unverified.

The interactive browser tool was unavailable. Quick Look and headless Chrome rendering failed in the restricted environment. A native image renderer then successfully rendered all four original SVG boards, which were visually inspected and refined. This recovers static preview QA only; interactive/native application tests and participant validation remain outstanding. SVG sources and original rendered PNGs are included.

## Material follow-up for revision 2

- [Apple materials](https://developer.apple.com/design/human-interface-guidelines/materials.md): distinguish navigation/control glass from content surfaces; apply restrained layers.
- [Apple accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility.md): preserve legibility, adaptable settings and non-color cues.
- [Microsoft Acrylic](https://learn.microsoft.com/en-us/windows/apps/design/style/acrylic) and [Mica](https://learn.microsoft.com/en-us/windows/apps/design/style/mica): evaluate distinct Windows materials and accessibility/power fallbacks.

These guide a static material proposal. No native effect, desktop capture, framework choice or battery benchmark was implemented. Four revised material boards were rendered; the structural layout study is unchanged.
