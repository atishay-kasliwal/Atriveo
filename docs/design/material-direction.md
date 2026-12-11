# Material direction, revision 2

Tracking: #22 and #24; accessibility #25; platform feasibility #65/#66. Proposed in PR #106. This is a static design revision, not production UI or final design approval.

## Current status

This is the earlier revision-2 material study. The owner requested a broader [twelve-direction experiment gallery](experiments/README.md) before finalizing anything. The owner then selected [Pearl light and Smoked dark with the integrated rail from 04/06](selected/README.md). Retain the earlier ideas below as context.

## Owner feedback and revised direction

The owner found the first studies insufficiently premium, cozy and polished, and requested an Apple-like tinted-glass feel. Revision 2 replaces the flat gray/white treatment with warm pearl glass in light mode and smoked glass in dark mode. The workspace remains a single horizontal row with independent category stacks and a persistent minimized dock.

![Warm tinted glass](concepts/a-balanced-columns.png)

The visual changes are concrete: a more compact floating window, warm neutral tint, a subtle edge highlight, softer standard-material cards, quieter dividers, original line icons, pill-shaped search/status controls, a floating category dock and more consistent spacing. The original synthetic thumbnails were refined. Metadata stays readable and code receives enough vertical space to avoid overlapping its footer.

![Smoked tinted glass](concepts/b-compact-columns.png)

The earlier A proposal is not selected as the default. B explores a denser dark workspace. C retains the separate inspector on a more opaque readable surface. The owner still needs to review the visual result and select/refine the final direction.

## Material hierarchy

| Layer | Proposed treatment | Reason |
|---|---|---|
| Window foundation | Subtle warm/cool tint and a restrained boundary | Establish the floating utility as one coherent surface |
| Search, compact navigation and minimized dock | Restrained glass treatment | Give functional controls a distinct layer |
| Text/code/link cards | Thicker satin surfaces with little visual noise | Keep content stable and readable |
| Item inspector/editor | More opaque surface | Protect long reading/editing tasks from background variation |
| Focus/selection | Explicit opaque outline plus state semantics | Do not rely on a faint glass edge or color alone |
| Opaque preference/fallback | Same geometry and typography, solid backgrounds | Preserve usability when effects are reduced or unavailable |

Apple distinguishes the functional navigation/control layer from content surfaces and recommends restrained use of Liquid Glass. That supports the hierarchy here; it is not a reason to apply a glass lens to every card. [Apple materials](https://developer.apple.com/design/human-interface-guidelines/materials.md).

## Reduced transparency and platform behavior

![Glass and opaque comparison](concepts/material-fallbacks.png)

Honor reduced transparency and increased contrast, and provide an opaque alternative with the same actions, order and keyboard behavior. Do not make blur a requirement for a premium appearance. Foreground text, control boundaries and focus must remain readable over light, dark and visually busy backgrounds. Static review-scene colors do not prove dynamic contrast.

Native material behavior must be evaluated after final design approval with the eventual stack. macOS and Windows can share the tint/depth/shape language while using different supported materials. Microsoft describes Acrylic as translucent and Mica as opaque; neither should be assumed equivalent to Apple's material. Battery Saver, high contrast, inactive windows and unsupported systems need a tested fallback. [Acrylic](https://learn.microsoft.com/en-us/windows/apps/design/style/acrylic), [Mica](https://learn.microsoft.com/en-us/windows/apps/design/style/mica).

Do not capture the desktop, clipboard previews or other windows merely to fake glass. A visual finish must not introduce screen-recording permission, screenshots of private content, extra telemetry or a cloud dependency. Evaluate supported compositor/window effects; use the opaque treatment when unavailable. The wallpaper-like colors in the review boards are original illustration context, not a shipped application background or a real desktop capture.

## What the pictures do and do not demonstrate

The SVGs simulate tint, layering, edge highlights and depth with original graphics. They are not a functioning native Liquid Glass implementation and do not measure real-time blur, refraction, accessibility integration, GPU cost or battery impact. Four material boards were rendered and inspected, with softer ambient tint and corrected code/footer spacing. The existing structural layout board remains a separate schematic.

Before final design approval, review rendered light/dark concepts, the opaque variant, selected/hover/focus/error states, narrow windows and text scaling. Before implementation selection, validate supported materials on both OSes, inactive/active appearance, mixed backgrounds, relevant accessibility settings, rendering cost and a fallback that does not require new data permissions.

## Decisions still pending

- Whether this warmer glass direction achieves the owner's premium/cozy goal.
- Tint strength, density, corner treatment and preferred starting concept.
- Final material/settings behavior and platform feasibility.
- Final design, stack/security architecture and development readiness approvals.

Research PR acceptance does not authorize production UI. Keep the flowchart, main research report, existing issues and inventories aligned with revisions.
