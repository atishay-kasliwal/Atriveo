# Website CI/CD and deployment runbook

Tracking #118. No website deployment is claimed by this runbook.

## Isolation and permissions

The website builds from website/ with its own lockfile. Website CI is triggered only by website/community paths. It receives read-only repository contents and no Cloudflare secrets. Browser tests use a mocked GA tag and a local static response fixture; no test events enter the real measurement stream.

Production is manual through Deploy website, from main, with an immutable reviewed SHA from main history. The website-production environment must have a required reviewer and admin bypass disabled. The runtime guard verifies the environment rule, event/ref/SHA, main ancestry and required secrets before source checkout/deployment. There is no pull_request_target workflow and no secret-bearing deployment from an untrusted PR.

## Setup before the first publication

1. Review and merge the website PR through the repository policy, and explicitly approve public publication.
2. Create a separate Cloudflare Pages project named atriveo-website. Do not reuse/delete the preserved old Pages/Worker resources.
3. Configure the website-production GitHub environment with the maintainer as required reviewer, admin bypass disabled and protected-branch deployment policy. Read back the actual server settings; a YAML environment name alone does not prove protection.
4. Add CLOUDFLARE_API_TOKEN and CLOUDFLARE_ACCOUNT_ID as environment secrets. Use an account token with the needed Pages deployment permissions; do not give the website pipeline DNS-edit, unrelated Worker or account-wide administrative permissions. Never commit tokens or reuse a personal short-lived OAuth token as a CI secret.
5. Confirm the public GA4 stream G-RX5HTCRR3X, intended production hostname and property settings. Disable incompatible enhanced measurement and ad features. No Google account settings are changed by this source code.
6. Attach atriveo.com only after owner approval. Preserve the personal site at atishaykasliwal.com and every unrelated subdomain. Inspect existing apex routing/DNS before cutover; do not introduce wildcard domain routes.

## Deploy

Dispatch the production workflow from main with a reviewed 40-character source SHA. Approve the environment job after successful CI and review. The job runs local validation again and deploys website/dist to the separate Pages project. It does not create a DNS route or replace other services.

Verify the actual deployment result and URL, status/404/security headers, canonical/sitemap, self-hosted assets, no requests before consent, opt-in/revocation and mobile navigation. Verify live GA4 DebugView using approved non-sensitive actions only; distinguish a configured tag from confirmed data arrival. Search Console ownership/ingestion remains separate from emitting a sitemap or verification hook.

## Rollback and failure handling

Keep the prior Cloudflare deployment ID and reviewed source SHA in the release record. If checks fail, do not publish. If the new deployment is unhealthy, use Cloudflare's deployment rollback to the previous verified deployment with explicit maintainer authorization, then verify the URL and consent boundaries again. Rebuilding an arbitrary unreviewed branch is not rollback.

If apex routing needs a rollback, restore only the exact previous apex bindings/routes from the recorded before-state. Do not delete services, alter the personal site or change unrelated subdomains. Credential rotation and incident response stay private; public reports must omit tokens, private logs and visitor data.

## Reusing existing portfolio credentials

The owner requested reuse of atishaykasliwal.com’s working deployment setup. GitHub cannot return saved secret values. Instead of extracting or moving a token, https://github.com/atishay-kasliwal/atishaykasliwal.com/pull/48 proposes an isolated manual entry point in that repository, tracked by its #47 and Atriveo #118. It uses the existing repository secrets only in the final separate-project deploy step.

After owner-authorized merge, dispatch Deploy Atriveo website from portfolio master with an explicitly reviewed Atriveo SHA. Its atriveo-website-production environment requires owner review, disallows admin bypass and accepts protected branches only. The guard verifies the exact source is in Atriveo main history and has successful latest website CI on main. The build runs without Cloudflare secrets. This does not alter the portfolio deployment, source, domain, schedules or storage bindings.

The separate atriveo-website Pages project exists and was read back successfully. The website is not yet publicly deployed. Apex DNS inspection with the local OAuth token returned HTTP 403; no apex or subdomain DNS was changed. Record actual deployment and domain checks after they occur. Use the same reviewed-source rollback and preserve all unrelated projects. The source repository’s direct deployment workflow remains unchanged and requires its own environment credentials.
