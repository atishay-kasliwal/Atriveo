# Atriveo repository instructions

## GitHub authorship

- Every authored branch commit must use author **Atishay Kasliwal <katishay@gmail.com>** and committer **Atishay Kasliwal <katishay@gmail.com>**.
- Owner-approved exception: GitHub-created squash merges may use the authorized owner's normal GitHub account identity for author and GitHub's normal committer metadata. Do not force an author email that GitHub rejects. Verify the merge is attributed to the owner's account. Authored branch commits retain the Gmail identities above. No assistant attribution, signatures or co-author trailers are permitted.
- Set both identities explicitly when creating commits through an API. For Git commands, use repository-local identity configuration when the workspace permits it; do not change global identity settings.
- Do not add assistant, model, vendor or tool attribution, co-author trailers, generated-by footers, or bot signatures to commits, pull requests, issues or published project documentation.
- Use the authorized GitHub account for repository operations. GitHub displays account identity for issues and pull requests; commit email does not change that display identity.
- Do not rewrite existing published history unless the owner explicitly requests it.

## Approval gates

- Product planning is published; subsequent stages still require the approvals specified in docs/planning/prd.md and roadmap.md.
- Discussion or a preliminary recommendation is not final design, technology-stack or development approval.
- No production UI before final design approval. Evaluate and approve the final stack after product/design approval, then complete architecture/security and backlog refinement before explicit development readiness authorization.
- The credential vault requires independent threat-model and encryption review before implementation; vault and advanced integrations must not block the initial clipboard release.

## Product and privacy constraints

- Core functionality remains free, open source and offline, with no compulsory account, subscription, AI service or cloud infrastructure.
- Treat macOS and Windows as first-class platforms and document differences.
- Never commit private clipboard content, real credentials, authentication files or raw local account snapshots. Use synthetic data in testing and public evidence.
- Preserve existing user work and unrelated Atriveo products and subdomains.

## Follow and maintain the flowchart

- Read docs/planning/flowchart.md before starting project work. Follow its current approved flows and approval gates.
- Whenever a plan changes behavior, storage, privacy/security boundaries, scope, milestones or dependencies, update the affected Mermaid chart and its explanation in the same documentation change. Update the related PRD, roadmap, ADR when applicable, existing issues, feature inventory and dependency manifest as part of that change.
- Clearly distinguish proposed choices from approved decisions. A chart edit never grants design, stack, security or development approval.
- If no chart change is needed, record that it was reviewed and explain why in the pull request or relevant issue.
- Resolve inconsistencies between chart, approved requirements and issues before dependent implementation. Obtain required owner approval and keep decisions out of chat-only history.

## Issue-first PR workflow

- Follow CONTRIBUTING.md for every change, including documentation, diagrams, research, repository settings, dependencies and releases.
- Find or create the tracking issue before work. Check scope, acceptance criteria, blockers, milestone, priority and required approval gates. Do not create duplicates.
- Use a branch named `<type>/<issue-number>-<short-description>` and a linked PR for every file change. Never commit or push directly to main; do not merge a PR without explicit owner merge authorization.
- Keep PRs focused, use the PR template, record exact verification evidence, review changes and resolve feedback through revisions and renewed review. Use Refs for partial progress and Closes only for fully completed issues.
- All plan changes must follow the chart-maintenance rule. Repository settings changes need issue/PR tracking and before/after evidence even when applied through the API.
- Solo-maintainer review is recorded explicitly; never invent self-approval. Require independent review when appointed or when the security gate requires it. Do not add nonexistent required CI checks.
- After an authorized merge, verify main, update the issue/Project, and close the issue only when its full definition of done is met. Do not bypass protections or rewrite published history.
