# Website design direction

Tracking #117/#118. The owner requested a minimalist Copy Haste-like feel and smaller headings. The app is a separate workstream.

## Brief

Introduce a private, free, open-source clipboard workspace for macOS and Windows and invite useful GitHub issues and focused PRs. Explain the early-development status. Make contributor policies easy to find. No fabricated installers, user counts, testimonials, performance claims or functional vault.

## Concept exploration

| Territory | Idea and signature | Subject-specific anchor | Originality / fit / feasibility / portability |
|---|---|---|---|
| Quiet workspace (selected) | A calm product page whose approved design study settles between Pearl and Smoked views | The single-row categorized workspace and persistent bottom dock | 4 / 5 / 5 / 2 |
| Open workbench | Contribution paths arranged as a developer workbench | Every change follows an issue and reviewed PR | 4 / 4 / 4 / 3 |
| Things worth keeping | Collected fragments become a visual archive | Seven planned clipboard content categories | 4 / 4 / 4 / 3 |

Select quiet workspace: it uses the actual approved artifact and gives issues/PRs equal clarity without looking like a developer dashboard.

## Concept card

Idea: A little more order for what you copy, built together in the open.
Metaphor: A considered desktop workspace with only the useful things in view.
Signature: One small Light/Dark control settles between the real approved design studies, clearly labeled as design previews.
Emotion: Quiet, useful, approachable.
Motion verb: Settle; small movements and a short crossfade, never a spectacle.
Screenshot: Compact type above a single horizontal workspace study, with clear GitHub and contribution actions.

## System

Ground #f8f8f6, ink #25262a, muted #62656c, line #deded9, accent #64748b, deep #24262b. No green brand color, bright gradients or glass everywhere. One locally hosted Manrope family with system fallbacks. Body 16px, UI 14px, H1 34–44px maximum, H2 25–30px. The owner's small-heading instruction takes priority over oversized display-type defaults.

Desktop: 1080px content width with 24–32px gutters. Hero uses an asymmetric text pair, then the actual product study. Product detail is a compact list; contribution paths are ruled rows; roadmap is a narrow timeline; footer is quiet. Phone: 20px gutters, 34px H1, a real menu, native-width content and an intentionally cropped design figure rather than illegible miniature cards.

One 12px surface radius, 7px control radius, 1px borders. Native scrolling. No loader, scroll-jacking, custom cursor, WebGL, background video or idle wobble. Still at rest is an intentional privacy/productivity choice. Hovers lift controls by 1px and tighten borders; press settles them. Reduced motion is instant and all content remains visible without JavaScript.

The project requires open-source core functionality. Use native CSS/Web Animations instead of a non-OSI motion dependency; this overrides a design skill's default animation stack. No third-party font requests at runtime. No-JS mode retains the light design study, all content, navigation and GitHub links.

## Composition

Home: compact navigation → text pair and two actions → approved design figure → quiet principle line → product explanation/list → contribution rows → actual stage roadmap → small closing invitation/footer.
Contributor page: short heading/intro → issue/branch/PR workflow → CLI commands → evidence/review rules.
Roadmap: current status → staged sequence with honest labels → GitHub milestones.
Privacy/security: readable single-column policy text with specific boundaries and reporting links.
404: same navigation, brief recovery message, home/issues links.

## Content and analytics

Reuse GA4 G-RX5HTCRR3X only after opt-in, on atriveo.com. Keep the portfolio at atishaykasliwal.com intact. Basic consent gating, no advertising consent, no clipboard data, no query/hash/referrer or free-form data in events. Website analytics is separate from app telemetry. The shared GA stream can be filtered by hostname; no GA property settings have been changed by this work.

## Verification limits

Local Chromium cannot start because the environment denies its macOS bootstrap service; local preview binding is also denied. Build, unit/static checks and remote Linux browser CI will be distinguished. No score or runtime pass will be invented. Public deployment requires confirmation under the awwwards skill's ship rule.

## Visual review refinement

The first independent review identified a cropped mobile study, obscured study caption and weak focus evidence. Keep the complete-height illustration and its dock inside a horizontally scrollable, keyboard-focusable mobile viewport, offer a full-size study link that follows the light/dark choice, place development status above the image, and use a stronger focus outline. Tighten the home roadmap spacing. The quiet, compact typography and still-at-rest direction remain intentional.

## Product presentation revision: 2026-12-12

The owner rejected the first site as too document-like, asked for a real product-launch presentation with laptop imagery, Apple-like polish and much less empty space at the sides. This supersedes the original 1080px homepage composition. The desktop application design is unchanged.

### New concept exploration

| Direction | Product anchor and signature | Originality / fit / feasibility / portability |
|---|---|---|
| Everyday, beautifully in place (selected) | A full-width laptop visualization introduces the actual horizontal workspace; seven category tabs turn the next section into a small, keyboard-accessible product tour | 4 / 5 / 5 / 2 |
| Desk to detail | A hardware-led editorial gallery zooms from a full workspace to individual dock details | 4 / 4 / 5 / 3 |
| A collection of useful things | A content-first gallery foregrounds snippets, colors and references before revealing the workspace | 4 / 4 / 4 / 2 |

Selected concept: Everyday, beautifully in place. It introduces what the product is visually, then lets visitors explore what belongs in it. Familiar hardware photography supports the actual product rather than becoming decorative wallpaper.

Idea: The things you copy deserve a considered place.
Metaphor: One calm desktop companion for the fragments of a working day.
Signature: A category control moves between seven illustrative content examples; the real approved workspace study retains its light/dark switch.
Emotion: Clear, tactile, inviting.
Motion verb: Settle. A short, optional animation on a deliberate category change, never hidden content on first load.
Screenshot: The silver laptop fills the viewport width, with the original horizontal workspace design visible on its screen.

### System and composition

White #ffffff, ink #1d1d1f, muted #616168, surface #f5f5f7, blue #2457a5, charcoal #232730. Native system typography; no new external font request. H1 remains at most 44px on desktop and 35px on phone, respecting the owner's compact-heading requirement. Body copy is 15–18px depending on context. Primary buttons use a compact pill shape. Rounded product surfaces are 18–24px; illustration shadows are restrained.

The product uses the full viewport for hardware imagery. Content spans up to 1440px with 36px desktop gutters and 18px phone gutters. Reading-only policy pages retain a readable text measure. No narrow 1080px homepage frame.

Composition: compact navigation and centered introduction → full-width original laptop visualization → short platform/principles strip → interactive category tour → asymmetric layout/privacy pair → wide appearance study → open-source contribution paths → concise closing invitation. Inner pages inherit the same type, controls, spacing and wider navigation.

The product visualization is original marketing artwork incorporating the approved workspace design study, not a released-app screenshot or a promise of finished native integration. Its caption says so. Hardware is unbranded; macOS and Windows are named equally. The dock crop comes directly from the original owned SVG. Illustration examples use synthetic text and example.org domains. No proprietary photography or product assets are copied.

Still at rest remains intentional. All initial content is visible without motion. Category changes use short native Web Animations and honor reduced motion; keyboard arrows/Home/End follow tab semantics. No loader, scroll-jacking, custom cursor, mandatory animation dependency or image-generation dependency is introduced at runtime. Analytics consent, allowlists and production-host restrictions are unchanged.

### Genericness and restraint review

Removed the repeated left-heading/right-paragraph homepage rhythm and the long homepage development timeline. Kept detailed contribution rules on the contribution page. The laptop screen, minimized dock and seven-category tour tie the composition to Atriveo. No fake installers, social proof, performance numbers or functional vault claims. The weakest decorative accessory was removed: category panels do not animate on first load. Only deliberate changes receive optional feedback.

## Grounded product revision

The owner rejected the published version and the three generated concepts as artificial. Those concepts are superseded. Continue in the actual website, grounded in real product behavior and code, with no generated hardware/lifestyle scenes.

Idea: Show the clipboard workspace clearly and let a visitor try finding a sample item.
Signature: A real application browser-preview capture is followed by a small local sample search. The explanatory interaction is a real website feature, not a fabricated application screenshot.
System: native system type, a 44px desktop / 35px phone headline, white background, graphite text, restrained slate accents, fine rules and compact rectangular controls. Keep broad 32px desktop / 18px phone gutters with a 1560px maximum. Remove the centered hardware hero, rotated content cards, marketing tile grid and decorative material effects.
Composition: short split introduction → actual workspace capture with light/dark control → content-type inventory → copy/find/reuse explanation and actual search capture → local synthetic sample search → actual dock detail and privacy principles → direct community links.

All product screenshots come from the existing application browser-preview bundle, activated using its own Try sample content button. Dark mode is selected through the actual app settings. Captures retain sample/development/clipboard-off indicators. Source-bundle hashes and exact capture limitations are recorded in interface-capture-provenance.json; no root app source was edited or embedded into the shipped website. Crop and WebP encoding are deterministic image processing, not generated imagery. The still-at-rest, reduced-motion, no external font request and no extra runtime dependency decisions remain.

The sample search uses fixed examples adapted from the app’s bundled samples. It has no form submission, clipboard access, query persistence or query analytics. Clear, Escape and suggested searches work with keyboard navigation. No-JavaScript mode shows every example and clearly disables the search field.

## Current website revision for #117

Lead with the actual workspace and a short invitation to try the bundled search. Keep the development status above the heading. Follow the examples with the workflow, dock detail, privacy principles and contribution links. Use locally hosted Manrope, graphite text and a deep green action color on white. Pale backgrounds separate the interactive example and layout detail. Keep mobile search text at 16px and suggestion targets at least 44px tall. Use compact headings across all six routes and a narrower reading column for policy pages. Earlier design studies are historical references.

### Brighter homepage styling

Give the browser preview a dark teal frame and bring it closer to both edges of the page. Use deep teal for actions, a peach masthead, a pale mint background for sample search, and a warm background for the dock section. Keep legal and policy text in a narrower reading column. Retain real screenshots and compact heading sizes.
