# Website verification and operation record

Tracking #117/#118. Application source, root app manifests/lockfiles and desktop workflow are outside this workstream.

## Verified locally

- Astro check: zero errors, warnings or hints.
- Node tests: 20 pass, covering opt-in/decline/revocation, no tag before consent, expiry, preview-host disabling, route/event sanitization, blocked storage, PR policy, truthful authorship and deployment guards.
- Production build: six static pages, social image, self-hosted font, sitemap, robots and generated CSP/security headers.
- Static CLI: all required routes/metadata and local links pass.
- Both website workflow YAML files parsed. Actions/dependency versions are pinned.

## Repository operations

Issues #117 and #118 created with descriptions, scope, criteria, labels, M15 milestone and testing requirements. Both attached to epic #16; #118 natively blocked by #117. Feature branch feat/117-community-website created from main at 88411489ba533842f8d43ac4de272df504edce93.

Private vulnerability reporting was disabled, then enabled and read back as enabled under related #64. No email address or response deadline was invented.

Project-board placement query failed with INSUFFICIENT_SCOPES: the current token lacks read:project/project. Issue hierarchy, labels and milestone updates succeeded. Board placement is not claimed.

A new website-production environment was created and read back with required maintainer review, admin bypass disabled and protected-branch deployment policy. No deployment credential or production deployment is implied.

## Browser and external verification

Local Chromium launch fails with a macOS bootstrap permission denial, and the local preview port cannot bind in this restricted environment. Linux website CI passed, including browser tests and full-page/mobile/reduced-motion accessibility capture: https://github.com/atishay-kasliwal/Atriveo/actions/runs/48864020980 . The artifact was recovered from the GitHub CLI download cache after the normal download command failed. All six pages report zero horizontal overflow, page errors, pre-consent external requests and automated accessibility violations across desktop, mobile and reduced-motion modes. The tests serve the production static build through a local response fixture and mock the GA script, never sending test events into the real stream.

GA4 measurement ID G-RX5HTCRR3X was read from the owner's public atishaykasliwal.com page and its reuse was authorized. That portfolio was not changed. Google property settings, enhanced-measurement configuration, real event arrival and Search Console verification have not been changed or verified.

No Cloudflare project, DNS route, custom domain or public website deployment is claimed by this source/build record. Production publication requires review/confirmation and scoped hosting credentials.

## Review submission

Draft PR: https://github.com/atishay-kasliwal/Atriveo/pull/119 . The verified diff contains 52 website, community-tooling, documentation and isolated-workflow files only. No application source or desktop workflow was changed. PR-triggered checks must also pass before review is complete.

## First visual review and refinement

An independent screenshot-only review examined all 26 images. Provisional visual scores: design 7, usability 7, creativity 6, content 8, weighted 6.9/10. Performance and complete interaction scores were withheld because the fixture does not establish live network performance. This is review feedback, not an award or external certification.

The refinement restores access to the full mobile study and dock through a keyboard-focusable horizontal viewport and matching full-size image link; moves study status above the image; strengthens focus outlines; and tightens roadmap spacing. A new browser regression covers keyboard scrolling and the theme-specific full-image link. The website flowchart was updated; app flows and approval gates were reviewed without change.

Local validation after refinement again passed all 20 Node tests, Astro diagnostics and static build checks. A second CI/browser capture and fresh visual review are required for the updated source.

## Hosting access check

The repository and website-production environment currently list no Actions secrets. A read-only Wrangler identity check could not resolve Cloudflare API hosts, so Cloudflare authentication or account access is unverified. No replacement CLI, resource migration or DNS change was attempted. Scoped deployment credentials and publication authorization remain necessary.

The first refinement CI failed in the new mobile test because it did not request the local-build fixture. The fixture is now automatic for every browser test; the mobile case also explicitly asserts zero analytics/external requests. The six existing browser tests passed in that failed run. The failed run remains part of the record: https://github.com/atishay-kasliwal/Atriveo/actions/runs/48865255588 .

## Revised-build review

The revised source passed website CI, all seven browser cases, 20 Node tests, static checks and the six-page desktop/mobile/reduced-motion capture: https://github.com/atishay-kasliwal/Atriveo/actions/runs/48865803564 . The mobile study now exposes the dock and can scroll to the Links/Images columns; status remains above the image when the consent banner is shown. Full-size study links follow the selected appearance. The artifact was downloaded and inspected locally.

A fresh independent second review could not execute because the review service reached its usage limit. The revised visual check was therefore a self-review, not a second independent approval. Provisional self-scores are design 7.5, usability 8, creativity 6, content 8, weighted 7.4/10. The quiet layout is consistent and readable; more product-specific editorial compositions could improve originality. Live performance, complete transition/FPS behavior and production analytics remain unscored. No award-readiness or all-scores-above-8 claim is made.

The static production HTML audit found unique titles/descriptions, one H1 and main landmark per page, ordered headings, canonical/OG/viewport metadata and no missing image alt attributes. The total generated site is approximately 197 KB before hosting compression; this does not establish live load performance. Keyboard-focus capture now switches to actual keyboard modality and asserts :focus-visible before taking the screenshot, avoiding a misleading programmatic-focus image.

Publication still requires owner authorization, reviewed merge, Cloudflare environment credentials, apex-routing inspection and live checks. The personal portfolio remains unchanged. The remaining rollout steps belong to #117/#118 and those issues remain open.
