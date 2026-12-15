# Atriveo website

Tracking [#117](https://github.com/atishay-kasliwal/Atriveo/issues/117) and [#118](https://github.com/atishay-kasliwal/Atriveo/issues/118). This package is separate from the desktop app and its root scripts/lockfiles.

The static Astro site explains the early-stage product and routes visitors toward useful GitHub issues and focused PRs. It uses the approved original design studies, locally hosted Manrope, compact headings and a quiet neutral palette. There are no installers or functional vault claims.

## Run locally

Use Node 26.10.0 and npm 11.19.1:

```sh
npm --prefix website ci --ignore-scripts
npm --prefix website run dev
```

## Verify

```sh
npm --prefix website run validate
npm --prefix website exec -- playwright install chromium-headless-shell
npm --prefix website run test:browser
```

For the full screenshot/accessibility matrix, run `node scripts/qa.mjs` from website/. Production output is website/dist/. The community CLI is dependency-free and can also be run from the repository root: `node tools/community/cli.mjs help`.

## Analytics and privacy

GA4 `G-RX5HTCRR3X` was found on the owner's atishaykasliwal.com site and its reuse was authorized. That portfolio is not changed. Analytics runs only on atriveo.com, only after opt-in, and uses an allowlist of routes/actions. No real Google tag or events are used in tests. Advertising consent remains denied; URL query/hash/referrer and free-form content are excluded from configured events.

The shared stream should be filtered by hostname in GA4. Disable enhanced-measurement collection that conflicts with the allowlist before launch. Google property settings and DebugView have not been verified by this source implementation. Search Console verification is optional via PUBLIC_GOOGLE_SITE_VERIFICATION; do not invent a token. See .env.example and the privacy page.

## Publication

The site is prepared for a separate Cloudflare Pages project named atriveo-website. It does not alter the existing Worker, Pages resources, personal portfolio or unrelated subdomains. Production publication needs explicit owner approval, a reviewed main-history revision, the website-production environment and scoped Cloudflare secrets. See [deployment runbook](../docs/website/deployment.md).

No deployment is claimed merely because build output or a workflow exists.

## Current product presentation

The homepage uses actual application browser-preview captures with bundled synthetic samples. See docs/website/interface-capture-provenance.json for hashes and limits, and docs/website/real-product-review.md for candidate validation. Generated hardware scenes are removed. Sample search is local to the page, reads no clipboard, persists no query and sends no query event. The app bundle is not shipped as part of this website.
