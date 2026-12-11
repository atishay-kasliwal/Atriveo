# Atriveo: end-to-end UI and UX research

**Review draft 4 · Research collected 2026-12-10 · Tracking issue [#22](https://github.com/atishay-kasliwal/Atriveo/issues/22)**

**Purpose:** define how Atriveo can deliver the compact, categorized workspace feel the owner likes in Copy Haste, and explain the full experience before selecting a final design or writing production UI.

**Approval status:** the owner approved the product scope and authorized UI exploration in the project session. The approval is recorded in [#18](https://github.com/atishay-kasliwal/Atriveo/issues/18). This document, its dimensions, interaction choices and concept boards are proposals for review. No final design, stack, security architecture or application-development approval is implied.

## Current selection: Pearl light, Smoked dark and an integrated footer

The owner selected 01 Pearl Glass for light mode and 02 Smoked Glass for dark mode, with the bottom rail from experiments 04 and 06. Review the [current matched pair](selected/README.md). This is selection for refinement; final design, stack and development approvals remain pending.

## Earlier exploration: twelve visual directions

The owner requested a broader set before finalizing. Start with the [12-direction gallery](experiments/README.md) and [comparison sheet](experiments/overview.png). That earlier round had no selected leader. It has now led to the Pearl light/Smoked dark pair with the integrated rail from 04/06; the next step is refinement and validation.

## Revision 2: warmer tinted glass

The owner rejected the first studies as too flat and requested a premium, cozy Apple-like glass feel. The updated boards use warm/smoked tint, restrained glass controls, satin content surfaces and a floating dock. Review the [material direction and opaque comparison](material-direction.md) alongside this report. These are simulated static materials; native effects and the final design remain unapproved.

## Read this first

Start with the [12 visual experiments](experiments/README.md), then review the [everyday journeys](#9-end-to-end-user-journeys), [privacy states](#14-privacy-and-security-experience), and [decisions for owner review](#23-decisions-for-owner-review). The remaining sections provide the detailed specification and evidence behind those choices.

The starting theme pair is now selected: Pearl light and Smoked dark, both with the integrated footer from 04/06. Refine and validate this pair before final design approval.

## 1. Research scope, method and limits

The research used Copy Haste's current official product page, support instructions, privacy policy, changelog and five official promotional images. The images were opened and visually inspected. Paste, Maccy, CopyQ and PasteBar provide secondary comparison points. Apple, Microsoft and W3C guidance informs proposed platform/accessibility requirements.

Evidence is distinguished throughout:

| Label | Meaning |
|---|---|
| Observed | Directly visible in an official image or published interface description |
| Reported | A vendor's documented behavior; not independently tested here |
| Proposed | A choice for Atriveo that still needs review |
| Unverified | A behavior, measurement or compatibility claim not established by this research |

No competitor desktop binary was installed or run. No capture reliability, memory, startup, keyboard timing, permission flow or actual native accessibility behavior was benchmarked. Promotional images can show only selected states. Exact native spacing, fonts, material effects and hover timing cannot be measured reliably from them.

Interactive browser inspection was unavailable in this environment. Quick Look/Chrome rendering was blocked, but a local native image renderer successfully produced all four original concept previews. The rendered boards were visually inspected and truncation/caption problems corrected. SVG structure and the listed solid-color contrast pairs were checked. This is static illustration QA, not interactive usability or native-app validation.

No proprietary logo, font, screenshot or marketing artwork is copied into Atriveo's design assets. Official reference images are linked in the source register. The included SVG boards are original drawings with synthetic content.

## 2. What the Copy Haste reference establishes

### Current published behavior

The product page presents categorized clipboard content, prominent search, resizing, pins, alternate list/grid presentation and modifier-assisted previews. Its support page distinguishes copying an item from automatic pasting and documents a shortcut conflict with macOS input switching. The privacy policy describes optional pin/settings sync and website requests for link metadata. These are vendor statements, not verified security or performance guarantees. [Product](https://www.copyhaste.app/), [support](https://www.copyhaste.app/support), [privacy](https://www.copyhaste.app/privacy).

The current product and privacy pages differ from the earlier planning snapshot. In particular, the present policy describes opt-in sync rather than an unconditional no-sync position. Earlier research must not be used as an exact current feature inventory. Atriveo's free/offline/local-first commitments are its own approved requirements.

### Visual evidence ledger

| Evidence | Direct visual observation | Interpretation for Atriveo |
|---|---|---|
| [Panel-size image](https://www.copyhaste.app/covers/panel-size-cover.jpg) | A shallow search area sits above adjacent vertical content regions; dividers and headers are subdued | Give search priority and let category content define the workspace |
| [Code image](https://www.copyhaste.app/covers/code-detection-cover.jpg) | A compact floating utility appears over the working application; different content types have different preview treatment | Preserve quick retrieval and content-specific rendering |
| [List/grid image](https://www.copyhaste.app/images/cover-mention-list-grid-view.jpg) | Small media thumbnails and abbreviated names occupy little space | Offer compact presentation without making complete names inaccessible |
| [Preview image](https://www.copyhaste.app/images/cover-mention-item-preview.jpg) | The selected row remains visible while a larger image preview appears nearby | Separate scanning from full inspection; retain context when details open |
| [Paste example](https://www.copyhaste.app/covers/paste-anywhere-cover.jpg) | The target application is part of the usage demonstration | Treat return-to-work as an essential part of the journey |

The colorful surrounding textures in these images are promotional presentation, not a reason to add a gradient background to Atriveo. Precise window pin behavior and animation timing are not established by these still images.

### Lessons from published support and change history

The support instructions identify shortcut conflicts and permission-dependent direct paste as practical concerns. The changelog records changes to shortcut recording, pin navigation, preview sizing and content filtering. For Atriveo, these become research questions and regression scenarios, not invented defects in an unbuilt application. [Support](https://www.copyhaste.app/support), [changelog](https://www.copyhaste.app/changelog).

## 3. The visual feel to carry into Atriveo

The desired feel is a quiet desktop utility: compact chrome, readable content, adjacent category stacks, visible selection and fast return to the active task. The app should feel useful with one item and manageable with a large history.

Proposed design principles:

1. **Content first.** Text, code, images and color swatches provide visual variety; application chrome stays neutral.
2. **One horizontal workspace.** Each expanded category owns its vertical scroll. Category count never forces a second row.
3. **Fast scanning, deliberate actions.** Short previews lead to complete details; copy, paste, edit and delete remain distinguishable.
4. **Visible state.** Users can tell whether monitoring is on, paused or private, whether search is global, and whether an item is permanent.
5. **Predictable focus.** Opening, searching, previewing, editing and dismissing preserve a clear keyboard path.
6. **Native conventions with a shared product identity.** Window controls, menus and permissions adapt by OS; category behavior stays understandable.

Atriveo's distinct identity comes from its configurable columns/dock, explicit privacy states, original component geometry and equivalent attention to Windows. The launch UI does not need a large dashboard, a permanent navigation sidebar, chat controls, decorative AI elements or an account screen.

## 4. Comparison with adjacent products

| Product | Primary-source comparison point | Design lesson for Atriveo |
|---|---|---|
| Paste | Visual history, search, reusable pinboards and Apple-device positioning | Make saved/reusable material discoverable while preserving quick retrieval |
| Maccy | Keyboard-led retrieval and lightweight macOS positioning | Keep the summon/search/copy path short and distinguish necessary permission requests |
| CopyQ | Tabs, filtering, editing, commands and configurable shortcuts | Provide advanced capability through discoverable actions without filling the default workspace with controls |
| PasteBar | Searchable history and organized collections/boards on Mac and Windows | Free, local and cross-platform are already available; workspace quality must earn preference |

Sources: [Paste](https://pasteapp.io/), [Maccy official repository](https://github.com/p0deje/Maccy), [CopyQ](https://hluk.github.io/CopyQ/), [PasteBar](https://www.pastebar.app/). No feature-absence claim or comparative performance ranking is made.

## 5. Information architecture

| Surface | Purpose | Entry and exit |
|---|---|---|
| Workspace | Category columns, dock and quick reuse | Global shortcut, menu bar/tray or app activation; Escape returns to the prior task when safe |
| Global search | Find eligible items across history and collections | Search field or in-app shortcut; clear query restores the previous workspace state |
| Category search | Filter a chosen content type | Category action or scoped shortcut; scope is always visible |
| History view | Cross-category chronology, filters and retention management | Workspace view selector; return restores the column layout |
| Collections/snippets | Explicitly saved reusable material | Save action, Snippets column or collection selector |
| Item details | Complete content, metadata and deliberate actions | Preview command; close returns focus to the originating card |
| Settings | Appearance, shortcuts, layout, privacy, storage, backup and updates | Application menu or overflow; no compulsory account section |
| Future vault | Separately authorized credential experience | Roadmap-only until security review and implementation are complete |

**History is a view, not a ninth category.** The eight category concepts remain Text, Code, Links, Images, Colors, Files, Passwords and Snippets. Seven are functional launch categories. Audio/video support advertised by the reference does not silently expand Atriveo's launch Images scope.

## 6. Three original layout concepts

These are the earlier exploration round. Review the current [12-direction gallery](experiments/README.md) first.

The boards are static review illustrations, not app screenshots or a working implementation. Theme differences demonstrate coverage; compare concepts in matched themes during the next design pass before treating preference as a layout result.

### A. Balanced columns — recommended starting direction

![Original balanced-column study](concepts/a-balanced-columns.png)

Four expanded categories, warm pearl glass, comfortable satin previews, integrated global search and a floating bottom dock. A selected card has a clear outline and text state. Details appear on demand so the workspace stays compact.

Best suited to general use, students and mixed developer/designer tasks. Main tradeoff: users with many expanded categories will need horizontal navigation sooner than in a denser layout.

### B. Compact columns — density alternative

![Original compact-column study](concepts/b-compact-columns.png)

Six expanded categories with smoked glass, restrained light text, short previews and readable metadata. This explores how much simultaneous information a repeated keyboard workflow can support. The Windows study uses Windows-style title controls.

Main risks: truncated content, small targets and visual overload. Compact density is opt-in; text scaling and comfortable hit areas remain mandatory. It should not become the only way to see more categories.

### C. Columns with a detail inspector — inspection alternative

![Original detail-inspector study](concepts/c-detail-inspector.png)

Three expanded category columns plus a non-category inspector on a thicker readable surface. This is useful for editing snippets, reading long code or checking file metadata. The inspector must never be mistaken for an extra category.

Main tradeoff: it consumes workspace width. On narrow windows it becomes a dismissible overlay rather than squeezing columns below their agreed minimum or creating a second row.

### Concept decision matrix

These are qualitative design judgments awaiting user validation, not measured scores.

| Criterion | A: balanced | B: compact | C: inspector |
|---|---|---|---|
| Match to requested compact utility feel | Strong | Strong | Moderate while inspector is open |
| Readability for mixed content | Strong | Requires care | Strong for selected content |
| Many categories visible simultaneously | Moderate | Strong | Lower |
| Full-content editing/inspection | On-demand | On-demand | Strong |
| Narrow-window adaptation | Horizontal scroll/overlay | Horizontal scroll/comfortable-density fallback | Overlay required |
| Recommended role | Starting workspace | Optional density preset | Optional detail mode |

The earlier A/B/C combination was not selected. The current twelve-direction exploration supersedes that recommendation; its strongest material, density and inspection ideas can be combined after shortlisting.

## 7. Workspace geometry and responsive behavior

![One-through-eight category and narrow-window study](concepts/layout-states.png)

All values below are **Atriveo proposals in logical pixels**, not measurements of Copy Haste or promises about a selected toolkit. Native title bars, DPI and text scaling change usable space.

- Start at 240 logical pixels per standard category, or 200 in compact density, with 12-pixel column gaps and 12-pixel side insets.
- Expanded categories share remaining width proportionally according to saved user widths. Minimize redistributes space immediately; restore returns the category to its saved order.
- If minimum widths do not fit, preserve the single row and expose horizontal scrolling plus explicit previous/next-category controls. Never silently minimize categories to make a window fit.
- A single expanded category fills the available workspace; constrain long text's reading measure inside it rather than inventing extra columns.
- Resizing/reordering has keyboard and click-based alternatives. Preserve relative widths through window changes; restore safely when a saved monitor is unavailable.
- A zero-expanded-category state is not a normal preset. If the user minimizes the last one, show an intentional empty workspace with the complete dock and a clear Restore category action.

| Expanded categories | Standard content-width floor | Compact content-width floor |
|---:|---:|---:|
| 1 | 264 | 224 |
| 2 | 516 | 436 |
| 3 | 768 | 648 |
| 4 | 1,020 | 860 |
| 5 | 1,272 | 1,072 |
| 6 | 1,524 | 1,284 |
| 7 | 1,776 | 1,496 |
| 8, future-state study | 2,028 | 1,708 |

Formula: `24 + categoryCount × minimumWidth + (categoryCount − 1) × 12`. These content widths exclude OS window decorations and any separately reserved inspector space. The eighth slot is explicitly unavailable in v1.

Test small windows around 640×440, ordinary laptop windows around 1,000×680, and wide workspaces around 1,600–2,560 logical pixels. These are prototype test sizes, not finalized minimum supported window dimensions.

## 8. The minimized dock and saved layouts

Only minimized categories appear in the functional dock. Restore and minimize must be single deliberate actions and must not delete or stop capturing category content. Dock order follows saved category order. Show category names, optional counts and a clear focused state; do not make recognition depend on icons alone.

If the dock overflows, provide a labeled More control and a keyboard-accessible list containing every hidden category. The dock must remain visible while columns scroll. Scrolling a category must not move the whole window or hide the dock.

Save expanded/minimized state, order, widths, density, selected workspace preset and relevant scroll positions locally. Search is temporary; dismissing it restores the layout rather than overwriting the saved preset. Applying a preset must offer preservation of the current custom layout.

Proposed presets are starting configurations, not restrictions:

| Preset | Expanded categories | Remaining functional categories |
|---|---|---|
| Developer | Text, Code, Links, Snippets | Available in dock |
| Designer | Images, Colors, Files, Links | Available in dock |
| Student | Text, Links, Images, Snippets | Available in dock |
| General | Text, Links, Images, Files | Available in dock |

Every preset supports subsequent reorder/resize/minimize changes and can be saved as a custom configuration. No preset activates the future vault or optional network processing.

A future vault slot may be represented as Later/Unavailable in concept review. It must not accept credentials, imply working encryption, or inherit unlock state from layout visibility. Whether the roadmap slot appears in the shipping v1 dock is an owner decision.

## 9. End-to-end user journeys

### Journey A: first run and first successful reuse

1. Explain in one short screen that eligible copies can become local history and that unmarked secrets cannot always be detected.
2. Offer privacy exclusions and retention settings before enabling collection. No account, payment, cloud or model setup is required.
3. Let the user enable history and choose/review a global shortcut. Explain conflicts without changing system shortcuts automatically.
4. Ask for a harmless synthetic test copy. Show its category and a restrained confirmation.
5. Summon the workspace, select the item and copy it. Return to the prior task so the user can paste normally.
6. Offer direct-paste setup only when the user requests that feature. If permission is denied, ordinary copy remains usable.

### Journey B: copy → capture → retrieve → return to work

```mermaid
flowchart LR
    A[Copy] --> B{Eligible under privacy rules?}
    B -->|No| C[No app persistence]
    B -->|Yes| D[Classify and save locally]
    D --> E[Summon workspace]
    E --> F[Choose or search for an item]
    F --> G[Copy and return to prior task]
    F --> H[Explicit direct paste when permitted]
```

New content should not unexpectedly steal focus or reset a user's place while browsing older items. Offer a New items affordance if the selected/visible history has moved away from the latest capture. A self-generated copy must not start a capture loop.

### Journey C: search content in a hidden category

Search defaults to the visible All content scope and includes eligible hidden categories and saved collections. The dock indicates matching hidden categories. Selecting a result can show a temporary result/detail surface or explicitly restore its category. Never silently change a saved layout. The user can narrow to one category and sees the changed scope beside the query.

Empty results explain whether the search has no matches, a category is filtered, or content was never retained. Search never exposes future vault entries or excluded/private-session content through disk indexes.

### Journey D: save reusable content

From a card, choose Save to collection or Create snippet, provide a name and choose a collection. Preserve the original value until edits are saved. Confirm permanent retention explicitly. Do not silently turn every pinned/favorited item into a snippet.

| State | Proposed meaning | Retention decision |
|---|---|---|
| Pin | Keep near the top of its category | Proposed expiry exemption; owner confirmation required |
| Favorite | Mark for filtering and quick access | No automatic permanence proposed |
| Collection/snippet | Intentionally saved reusable content | Remains until explicitly deleted, within disclosed storage rules |

The pin exception, quotas and expiration defaults remain decisions under #39. The UI must show those consequences before release.

### Journey E: edit and transform an item

Open details, choose Edit, make changes and Save or Cancel. Category/language correction is reversible and never discards the original representation silently. Formatting removal, URL cleanup, JSON formatting and color conversion preview their result. Invalid input explains the problem without executing content or overwriting a valid source.

### Journey F: minimize, reorder, resize and restore

Use the category header's Minimize control; focus moves predictably to its dock entry. Restore returns it to the saved order. Provide Move left/right and width controls through a category menu, in addition to drag handles. Save the configuration locally and restore it after restart. Recovery from missing displays must keep the workspace reachable.

### Journey G: sequential paste

Add selected items to an explicit queue. Show count, order, next item and cancel/clear actions. The user advances deliberately; the target must remain clear. A changed/unavailable target pauses the queue. Do not silently inject a whole queue into whichever application is now active. Permission failures offer Copy next as an explicit alternative.

### Journey H: deletion, limits and recovery

Ordinary deletion supports a bounded undo policy with a visible result. Bulk deletion displays the affected count and makes scope clear. Privacy purge is a separate action that bypasses undo and explains that exported copies, OS backups and physical SSD erasure are outside its guarantee. When storage limits are reached, explain what expired or why capture was skipped without leaking rejected content into diagnostics.

### Journey I: import, backup, restore and update

Import shows scope, format/version compatibility and collision behavior before applying changes. Backup captures records, app-owned attachments and settings consistently; future vault data is separate. Restore validates content and reports recoverable failures. Updates show availability, verification/failure and restart implications without blocking offline core use. No sensitive payload appears in crash or update reports.

## 10. Category-by-category card specification

| Category | Scan-level content | Detail/actions | Required failure or privacy state |
|---|---|---|---|
| Text | Short text excerpt, format indicator, optional source/time | Full text, edit, copy/plain-text copy, save snippet | Rich content sanitized; unsupported representation explained |
| Code | Language badge and short monospace preview | Complete code, language correction, formatting and JSON validation | Invalid syntax/JSON remains viewable; nothing is executed |
| Links | Title if locally available, domain and path; fallback original URL | Original/cleaned URL, bookmark, metadata permission | Metadata off/error/offline states; no request implied by merely viewing a card |
| Images | Thumbnail, dimensions/format and OCR state | Full resolution, copy/save, extracted text | Decode failure, large image, OCR pending/no text/unavailable capability |
| Colors | Swatch plus exact value and format label | Conversion, alpha/precision info, save to palette | Unsupported/ambiguous input and out-of-gamut behavior |
| Files | Name, type, size when available, single/group indicator | Inspect reference, locate/relink, explicit managed-copy option if approved | Missing/moved/denied file; removing the reference never deletes the original |
| Snippets | Name, collection and short body preview | Edit/save, move collection, copy, duplicate | Unsaved edits and storage-limit state; future variables clearly unsupported |
| Passwords, future only | Unavailable or independently locked state | No functional credential entry in v1 | Never participates in ordinary capture, search, preview, export or paste queues |

Shared card states: idle, hover, keyboard focus, selected, multiselected, pinned, favorite, editing, loading, unavailable and error. Selection and focus are distinct. An icon-only hover action must also be available through keyboard/context menu access. Avoid putting a destructive close/delete action on the easiest primary hit target.

## 11. Search, selection and history behavior

Search updates should be cancellable and avoid visually replacing the focused result with an unrelated item. Match count and scope are visible. Category sorting, duplicate behavior and metadata filters remain explicit rather than inferred from changing positions.

Arrow keys move inside an active list; Tab moves among meaningful control groups. Shift selection and Select all operate within an indicated scope. A bulk toolbar replaces or augments local actions only while selection is active, showing the affected count. Escape first exits the innermost transient state rather than discarding edits or closing every surface at once.

History management separates expiration, manual deletion, saved collections and privacy purge. List virtualization must preserve stable item identity, focus and announcements as content loads. Infinite loading cannot be the only way to reach old results; search and filtered navigation remain available.

## 12. Keyboard and focus specification

All shortcuts below are proposed application-scoped behavior except the configurable global summon binding. Confirm conflicts and platform conventions before finalizing them.

| Action | Proposed interaction | Focus/feedback rule |
|---|---|---|
| Summon workspace | User-configurable global binding | Record prior target; show clear focus, usually search |
| Global search | Cmd/Ctrl+K | Focus query and show All content scope |
| Category search | Cmd/Ctrl+F in an active category | Scope label names the category |
| Navigate list | Up/Down | Keep focused item visible; stable selection identity |
| Move among category groups | Tab/Shift+Tab; explicit category navigation command | Do not steal Left/Right from text editing or code selection |
| Copy selected item | Enter outside editing controls | Proposed copy-and-return behavior; announce success |
| Direct paste | Explicit action; proposed Cmd/Ctrl+Enter where available | Check target/permission; report failure without pasting elsewhere |
| Preview | Space or explicit Preview action outside text fields | Preview dismisses before workspace; return to originating item |
| Context menu | OS menu key/shortcut and pointer menu | All card actions remain reachable |
| Dismiss | Escape, innermost surface first | Do not silently discard dirty edits |
| Reorder/resize | Category menu controls and keyboard equivalents | Announce new position/width; preserve scroll |

A single global shortcut is not promised to be conflict-free. Copy Haste's support documentation makes this an explicit research concern. Do not reuse a reference shortcut blindly. Windows keyboard guidance supports predictable tab groups, internal arrow navigation and visible focus. [Support](https://www.copyhaste.app/support), [Microsoft keyboard guidance](https://learn.microsoft.com/en-us/windows/apps/develop/input/keyboard-interactions).

## 13. Preview, editing and window lifecycle

Prefer a short scan preview on the card and a deliberate full detail view. Modifier-hover preview can be an optional convenience, but is never the sole path. Its size must respect screen edges and text scaling. Keyboard preview has equivalent content and controls.

The workspace's Keep open setting must be distinguishable from Pin item. Explain whether closing hides the window or quits monitoring. Menu bar/tray commands expose Open, Pause/Resume, Private session, Settings and Quit with clear state. Screen lock, sleep/wake and permissions changes must not silently broaden collection or unlock the future vault.

On macOS, evaluate a quick utility surface separately from a persistent management window. Apple's panel guidance is about supplementary windows, so it does not justify treating every Atriveo surface as a translucent HUD. [Apple panel guidance](https://developer.apple.com/design/human-interface-guidelines/panels.md).

## 14. Privacy and security experience

```mermaid
flowchart TD
    A[Clipboard event] --> B{Monitoring allowed?}
    B -->|Paused or excluded| C[Discard before app persistence]
    B -->|Allowed| D{Recognized secret signal or rule?}
    D -->|Yes| C
    D -->|No| E{Private session?}
    E -->|Yes| F[Transient session only]
    E -->|No| G[Eligible local history and derived data]
    G --> H{User opts into external metadata?}
    H -->|No| I[Local fallback preview]
    H -->|Yes| J[Explain destination and sent URL before request]
```

No UI should imply that heuristics can recognize every password. Private sessions must avoid app persistence in the database, attachments, OCR, indexes, caches and logs, while explaining OS swap/crash-dump limits. Monitoring pause and Private session are separate states; neither should be hidden inside an ambiguous icon.

| Situation | Proposed visible treatment |
|---|---|
| Monitoring on | Quiet text/icon state, accessible name; no constant animation |
| Paused | Persistent Paused label and Resume action |
| Private session | Persistent Private session label and explicit End session action |
| Excluded source | Settings explains the rule; no rejected payload preview or content log |
| Suspected secret suppressed | Optional generic count/state only; never show the secret in a toast |
| External metadata requested | Off by default; describe destination, URL exposure, scope and revocation |
| Screen sharing | Explore conceal-preview behavior; availability and detection remain unverified per OS |
| Future vault | Explicitly unavailable in v1; independent lock and access rules later |

Privacy controls are free core functionality. Pinning or moving an item to a collection must never bypass the initial privacy eligibility checks. Ordinary history encryption is a separate architecture decision; UI lock styling must not imply protection that has not been implemented and reviewed.

## 15. Appearance, density and motion

Revision 2 explores warm tinted glass rather than flat gray boxes. See [material-direction.md](material-direction.md) for the current hierarchy and glass/opaque comparison. Keep glass most visible in search/navigation/dock controls; use thicker satin content and inspector surfaces. Avoid stacked lenses, high-gloss decoration or transparent text panels over uncontrolled detail. [Apple materials](https://developer.apple.com/design/human-interface-guidelines/materials.md).

The light direction uses warm pearl/stone tint, primary text `#202124`, secondary text `#5D626A` and an explicit focus boundary `#526B95`. The dark direction uses smoke/graphite tint, primary text `#F3F4F6`, secondary text `#B0B4BD` and focus `#AFBFDF`. These are prototype colors, not approved native material resources. The previous solid-color contrast checks remain a baseline for opaque colors; every composited material/state and background must be tested separately.

Use system UI fonts and a suitable monospace family. The revised card titles are around 14 logical pixels, body/code around 12–13, and metadata around 12, with scaling support. Do not thin the typography just to look elegant. Corners, edge highlights, soft separation and consistent optical spacing supply polish. Gradients in the review illustration simulate material/context; they are not decorative product backgrounds or an animation requirement.

Use a restrained 4/8/12/16/24 spacing scale. The material studies explore a 16-pixel category gutter; the earlier width-floor table remains the 12-pixel baseline until final geometry is selected. A single row and user-controlled visibility remain mandatory. Green is not the primary brand color; native window controls and accessibility colors are platform semantics rather than brand choices.

Appearance preferences must honor reduced transparency/increased contrast and offer an opaque alternative with identical layout, actions and keyboard access. Do not request screen-recording access or capture other windows to simulate glass. Material support, inactive appearance and battery/GPU cost require separate macOS/Windows feasibility checks. Windows materials may differ from Apple materials; matching the design language does not imply identical APIs or effects.

Proposed motion remains brief feedback and modest redistribution, with reduced-motion support. No constantly animated blur, refraction, shimmer or pulsing monitor indicator is required. Performance targets and privacy controls take priority over effects.

![Tinted and opaque material comparison](concepts/material-fallbacks.png)

## 16. Accessibility and internationalization

Use WCAG 2.2 AA as an interface design/testing baseline where applicable, together with native platform accessibility APIs; this is not a claim of conformance for an unbuilt desktop application.

- Target at least 4.5:1 for ordinary text and 3:1 for qualifying large text. [W3C text contrast](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html).
- Essential control/state indicators need sufficient non-text contrast; subtle decorative separators must not be the only way to identify a control. [W3C non-text contrast](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html).
- Use at least 24×24 logical target areas as a prototype floor for custom controls, evaluating spacing/native exceptions and larger comfortable targets. Tiny artwork can sit inside a larger hit area. [W3C target size](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum).
- Dragging must have click-based as well as keyboard alternatives. These are separate needs. [W3C dragging guidance](https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements).
- Keep focus visible and unobscured by the dock, sticky headers, previews and dialogs. [W3C focus visibility](https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum).

Plan manual VoiceOver, NVDA and relevant Narrator validation; announce category, selected position, pin state and unavailable actions without reading every card's full payload automatically. Password-like content should never be announced through a supposedly private notification.

Test keyboard-only use, 200% text scaling, contrast preferences, reduced transparency/motion, long localized labels, IME composition, RTL layout and mixed-direction content. Save logical category order independently of presentation direction. Code and URLs retain an appropriate reading direction inside RTL interfaces. Do not intercept composition keys as navigation commands.

## 17. macOS and Windows differences

| Area | macOS design treatment | Windows design treatment | Verification needed |
|---|---|---|---|
| Window chrome | Familiar macOS controls and menu conventions | Windows title controls, resize/snap and DPI expectations | Real OS/window-manager testing |
| Background entry | Menu bar state and commands | Tray state and commands | Hidden icons, session/wake behavior |
| Shortcuts | Cmd/Option conventions; input-source conflicts | Ctrl/Alt conventions; OS/reserved shortcut conflicts | Remapping and conflict feedback |
| Direct paste | Explain permission only when needed | Explain target/integrity/permission limitations as found | Source focus and target app matrix |
| Accessibility | VoiceOver and keyboard-access expectations | UI Automation, NVDA/Narrator and keyboard expectations | Native semantics, not visual resemblance alone |
| File references | Platform-specific access/move behavior | Platform-specific paths, moved files and availability | No promise of identical relinking behavior |
| Materials | Opaque baseline; optional supported material | Opaque baseline; supported material only if readable | Reduced transparency and high contrast |

These are design obligations and research questions. They do not claim that every native behavior is already feasible through a chosen framework. [Apple panels](https://developer.apple.com/design/human-interface-guidelines/panels.md), [Microsoft keyboard](https://learn.microsoft.com/en-us/windows/apps/develop/input/keyboard-interactions), [Microsoft accessibility](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-overview).

## 18. Settings structure

| Section | Required content |
|---|---|
| General | Startup, closing/background behavior, menu bar/tray and workspace summon |
| Workspace | Visibility/order/widths, density, presets, reset and restore |
| Appearance | Light/dark/system, text scale, reduced-motion/transparency behavior |
| Shortcuts | Global/in-app bindings, recording state, clear/cancel, conflicts and reset |
| Privacy | Pause/private sessions, exclusions, sensitive-content limitations, optional metadata and purge |
| History and storage | Usage breakdown, retention/limits, pin/collection consequences and large-item policy |
| Import and backup | Formats, scope, consistent backup, restore validation and export warnings |
| Updates and about | Version, optional update behavior, changelog, license once selected and project links |

No functional vault/AI/sync settings are shipped as if available. Future capabilities belong in a clearly labeled roadmap, not in disabled controls that dominate everyday use.

## 19. State and failure matrix

| State | What users see | Recovery/action |
|---|---|---|
| First run, no content | Concise explanation and harmless sample-copy guidance | Enable history with privacy settings available |
| Empty category | Category-specific empty text | Copy supported content or restore another category |
| No search results | Query and scope retained | Clear/change scope; explain hidden matches when applicable |
| Capture paused/private | Persistent visible state | Resume or end session explicitly |
| Permission denied/revoked | Specific feature unavailable | Open guidance; keep supported copy path usable |
| File missing/moved | Unavailable reference, no endless spinner | Locate/relink/remove reference |
| Image/preview decode fails | Safe placeholder and original metadata where valid | Save/copy only if supported; no unsafe parser fallback |
| OCR processing/no text | Local progress/result state | Continue using the image; no forced network service |
| Storage limit reached | Usage and policy explanation without rejected content | Adjust limits or manage history |
| Corrupted local data | Clear recovery state and preserved recoverable data | Restore/repair path; no silent destructive reset |
| Interrupted import/restore | Outcome and recoverable state | Retry or restore previous consistent dataset |
| Direct-paste target changed | Queue/action paused | Reconfirm target or use explicit copy |
| Future vault | Unavailable in v1 | Roadmap information only |

## 20. Performance as part of the experience

Do not show an empty/loading window on every summon if a safe retained view can be presented. Keep OCR, metadata and thumbnail work off the immediate interaction path. Large histories need incremental/virtualized presentation that preserves focus and item identity.

Existing proposed benchmarks remain in #70/#75: warm summon and ordinary search around a 100 ms p95 target, capture responsiveness, idle CPU/memory, large histories and application size. They are unmeasured targets awaiting stack/hardware evaluation. A mockup cannot prove them. Test stale results, cancelled queries, rapid copying and large attachments as experience failures as well as performance metrics.

## 21. Traceability and design handoff

| Requirement area | Existing issue | Review output |
|---|---|---|
| Research and three concepts | #22 | This report, evidence register and concept boards |
| Card/details/management flows | #23 | Sections 9–14 and 19; interaction prototype follow-up |
| Themes/type/native adaptation | #24 | Sections 15 and 17; matched-theme refinement |
| Keyboard/accessibility/i18n | #25 | Sections 12 and 16; manual validation plan |
| Presets and future vault states | #26 | Sections 8 and 14; owner decision on roadmap slot |
| Final design approval | #27 | Review checklist and selected design revision |
| Platform feasibility | #65, #66 | Resolve native behavior questions after design approval |
| Performance/quality | #70, #75, #77–#79 | Measured and manual evidence in later authorized stages |

This document does not close every linked design issue. Schematic concepts and specifications are ready for review; interactive prototypes, final platform behavior and user testing remain open. Handoff requires agreed component/state definitions, layout rules, keyboard semantics and exact approval records. Architecture evaluation follows final design approval, and development follows its separate readiness gate.

## 22. Validation plan before final design approval

Use equivalent synthetic histories across all concepts. First compare A/B/C in matched themes, then test dark/light and density variants separately. Recruit a small formative group across developers, designers, students/general users, and keyboard/accessibility needs; six to eight participants is a proposed initial study, not statistical proof.

Test at least these tasks: find a recent text item; recover a link from a hidden category; inspect/copy an image; save/edit a snippet; resize/reorder/minimize/restore a category; distinguish pin/favorite/permanent saving; pause monitoring; start/end a private session; handle a missing file; recover from denied direct-paste permission; use the workspace entirely from the keyboard.

Record task completion, time/steps, wrong actions, focus loss, reading difficulty and privacy predictions. Specifically ask what is stored, what expires, what reaches a website and whether the future vault is functional. Use observation and interviews rather than preference scores alone. Any critical privacy misunderstanding or unrecoverable keyboard trap requires redesign before approval.

Remaining hands-on competitor questions: actual minimum widths; native keyboard order; text-size behavior; preview placement at screen edges; behavior on target/focus changes; current startup/idle costs; actual accessibility semantics; and whether published options match the tested binary/version. Do not fill these gaps with assumptions.

## 23. Decisions for owner review

| Decision | Recommendation | Status |
|---|---|---|
| Starting theme pair | 01 Pearl Glass light + 02 Smoked Glass dark; integrated footer from 04/06 | Selected for refinement |
| Compact density | Keep matched density across the selected light/dark pair; optional compact mode needs review | Pending |
| Full details | On-demand inspector/overlay borrowing C's structure | Pending |
| First-run visible categories | Propose Text, Code, Links and Images; all seven readily restorable | Pending |
| Default item activation | Copy and return to prior task; explicit direct paste | Pending |
| Future vault roadmap slot | Prefer unobtrusive roadmap treatment with no credential entry | Pending |
| Pin retention | Explicitly review exemption/quotas under #39 | Pending |
| Final design | Revise after owner feedback and formative validation | Not approved |

Use the [review checklist](review-checklist.md) to give feedback. Selecting a direction authorizes the next design refinement only; final design/stack/development gates stay distinct.

## 24. Deliverables and evidence register

- This end-to-end report and the current twelve-direction comparison gallery.
- Three revised layout SVGs, a one-through-eight/narrow-window structural study and a glass/opaque comparison, each with a rendered PNG preview.
- [Source register](research/sources.md), with retrieval methods and evidence limits.
- [Review checklist](review-checklist.md), with pending decisions and validation status.
- Updated existing design issues and the planning flowchart/inventory through an issue-linked PR.

The review package should be judged as sourced research and original design exploration. It is not a functioning desktop application, a copied proprietary interface, a completed security audit or a final stack decision.
