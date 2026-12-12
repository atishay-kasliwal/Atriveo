# Website contribution and review policy

Tracking #117/#118. The root CONTRIBUTING.md remains authoritative. This document adds website-specific evidence without changing app approval gates.

- Search existing issues and use an issue-numbered branch. Keep website work in website/, tools/community/, docs/website/ and website workflows.
- Do not edit application code, root dependency manifests or desktop workflows in a website PR without separately agreed scope.
- The PR describes the concrete problem/result, approval context, checks and outcomes, diagram alignment, privacy/accessibility/platform effects and rollback.
- Use Refs for partial work and Closes only for a fully satisfied issue. An issue link or a green CLI result is not owner merge authorization.
- Maintain a respectful community. Critique work, not people. Harassment, threats, discriminatory abuse and disclosure of private information are not acceptable. Use GitHub's built-in Report abuse controls for harassment/privacy violations; do not post sensitive personal details publicly.
- Website analytics is opt-in. New event names/fields need a documented purpose, an allowlist, tests and an updated flowchart/privacy description. No clipboard data, arbitrary URLs, searches or free-form text.
- Use synthetic fixtures. Tests must not load the real Google tag or send events to the owner's stream.
- Maintainer-authored branch commits keep the recorded Gmail identity with no assistant signatures or attribution trailers. External human contributors keep their own truthful authorship rather than impersonating the owner.
- Maintainers review scope and evidence, request corrections, and explicitly authorize protected PR merges. No direct-main pushes or invented independent approvals.

## Required verification

Run the site checker, Node tests and production build. For visitor-facing changes, run the browser suite and inspect desktop, mobile and reduced-motion screenshots. Check keyboard navigation, focus, contrast, 404 behavior and local/external links. Record missing runtime access or failed checks rather than calling them passes.

Use the community CLI to validate the PR record. It checks required sections, a visible linked issue, matching branch number and explicit verification outcomes; it does not prove tests ran, that an issue exists, or that a reviewer approved the change. CI checks and maintainer review supply those additional evidence layers.

## Security reports

GitHub private vulnerability reporting was enabled and read back on 2026-12-11 under #64. Use https://github.com/atishay-kasliwal/Atriveo/security/advisories/new for a vulnerability. No response deadline, audit certification or stable supported release is invented. Ordinary non-sensitive bugs belong in the issue template with synthetic examples.
