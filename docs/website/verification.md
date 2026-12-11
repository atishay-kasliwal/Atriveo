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

Local Chromium launch fails with a macOS bootstrap permission denial, and the local preview port cannot bind in this restricted environment. Linux website CI passed, including browser tests and full-page/mobile/reduced-motion accessibility capture: https://github.com/atishay-kasliwal/Atriveo/actions/runs/48863625547 . Review artifact download was blocked by local network restrictions, so human screenshot review and independent visual critique remain outstanding. The tests serve the production static build through a local response fixture and mock the GA script, never sending test events into the real stream.

GA4 measurement ID G-RX5HTCRR3X was read from the owner's public atishaykasliwal.com page and its reuse was authorized. That portfolio was not changed. Google property settings, enhanced-measurement configuration, real event arrival and Search Console verification have not been changed or verified.

No Cloudflare project, DNS route, custom domain or public website deployment is claimed by this source/build record. Production publication requires review/confirmation and scoped hosting credentials.

## Review submission

Draft PR: https://github.com/atishay-kasliwal/Atriveo/pull/119 . The verified diff contains 52 website, community-tooling, documentation and isolated-workflow files only. No application source or desktop workflow was changed. PR-triggered checks must also pass before review is complete.
