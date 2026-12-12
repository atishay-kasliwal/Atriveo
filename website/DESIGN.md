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
