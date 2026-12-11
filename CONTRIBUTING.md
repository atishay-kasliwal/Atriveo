# Contributing to Atriveo

Every repository change follows **issue → branch → pull request → verification → review → authorized merge → follow-up**. This includes documentation, diagrams, research, settings, dependencies, CI, packaging, releases and application code. Repository administration changes also need a tracking issue and documented before/after evidence; they are not always representable as Git diffs.

This project is still in planning. Contributing rules do not authorize production UI, a final technology choice, application development or the future credential vault.

## 1. Start with an issue

Search open and closed issues before creating one. Reuse an existing issue when the work fits; use an epic with child issues when there are independently reviewable outcomes. Never invent a bug or file duplicates just to create activity. Use the Planned work form for research, documentation, policy and configuration as well as implementation.

Before work starts, the issue must describe its objective, background, expected behavior, scope, out of scope, checkable acceptance criteria, dependencies, macOS/Windows considerations, privacy/security implications, verification requirements, milestone, priority, labels and definition of done. Explain genuine non-applicability. Use synthetic examples and keep secrets out of public issues. Handle undisclosed vulnerabilities through an authorized private security-reporting channel.

Confirm required product/design/stack/security/development approvals and unresolved blockers. An issue assignment, open PR or merged documentation change cannot waive an approval gate. Initial research or policy documentation may proceed within its authorized scope; implementation remains blocked until readiness approval.

## 2. Use a branch and a focused PR

Never push directly to main. Branch from current main using `<type>/<issue-number>-<short-description>`, for example `docs/100-contribution-workflow`. Types: feat, fix, docs, test, refactor, perf, ci and chore. Use fix only for a verified defect.

Keep one coherent purpose per PR. Split unrelated changes; do not split a small change merely to increase PR count. Include the primary issue number in the PR title or body. Use `Refs #N` for partial progress; use `Closes #N` only when the PR completes that issue's full acceptance criteria. Link all materially affected issues and record dependencies. No untracked scope expansion.

Open a draft PR early when useful. Use the repository PR template. Describe the concrete problem, resulting behavior, scope, verification evidence, platform effects, privacy/security/performance/accessibility effects and rollback/recovery considerations. Keep credentials, private clipboard examples and raw account snapshots out of commits and screenshots.

## 3. Preserve authorship and update the plan

For authored branch commits published on the owner's behalf, author and committer must be `Atishay Kasliwal <katishay@gmail.com>`. Set these explicitly for API-created commits and use repository-local Git configuration when permitted. Do not add assistant/model/tool attribution, generated-by footers, bot signatures or co-author trailers. Never misrepresent a contributor's work or rewrite previously published history without owner authorization; resolve any conflict with the owner before publication.

Owner-approved merge exception: GitHub-created squash merges may use the owner's normal authorized GitHub account identity as author and GitHub's normal committer metadata. Do not force an email GitHub rejects; verify the actual merge is attributed to the owner's account. Authored branch commits still use both Gmail identities. This exception never permits assistant attribution, signatures or co-author trailers.

Use focused commit messages such as `docs: establish contribution workflow (#100)`. Do not force-push or rewrite published branch history without explicit authorization; add correction commits as the PR evolves.

Read [the flowcharts](docs/planning/flowchart.md). Any change to behavior, storage, scope, privacy/security boundaries, dependencies or approval gates must update the affected diagrams and explanations along with the PRD, roadmap, applicable ADRs, issues, inventory and manifest. If diagrams do not need a change, state that they were reviewed and explain why. Resolve inconsistencies before dependent implementation.

## 4. Verify, then request review

A draft becomes ready for review when its scope is complete, acceptance evidence is attached, relevant checks pass, documents and diagrams agree, and the author has reviewed the diff. Give exact checks and results; distinguish automated, manual, not-run and not-applicable checks. Never claim a test ran when it did not.

For application changes, validate the affected behavior on macOS and Windows or document why a platform is unaffected. Run appropriate unit/integration/application/security/accessibility/performance checks when relevant. Documentation-only changes need source/link/diagram consistency review rather than fabricated app tests. Use synthetic fixtures only.

There is currently no configured CI workflow. Repository-policy automation and platform CI are tracked in [#34](https://github.com/atishay-kasliwal/Atriveo/issues/34). Add required check contexts only after real checks exist, run successfully and are documented. Manual review remains required. Do not install an arbitrary application stack merely to check a policy document.

## 5. Complete the review cycle

The author reviews the diff and records evidence; the maintainer reviews scope, acceptance criteria, approval gates and relevant risks. Address feedback on the same branch with focused commits, rerun affected verification and request another review. Do not mark another reviewer's concerns resolved without addressing them. Changes after approval require renewed review of affected scope.

During the solo-maintainer phase, GitHub requires the PR but has **zero required independent approvals**. The owner must explicitly record review and merge authorization in the PR discussion or review record before merging. GitHub does not allow authors to approve their own PR, so a self-approval is never invented. When an eligible independent reviewer is appointed, change the protection policy through a tracked PR to require at least one independent approval. Security-sensitive vault work still requires the separately mandated independent reviews.

## 6. Merge only when eligible

Main requires a PR, resolved review conversations and linear history. Protections apply to administrators. Force pushes and branch deletion are blocked. Automatic merging is disabled. Squash merging is the permitted repository integration method; merge commits and rebase merging are disabled.

Before merging, confirm owner authorization, relevant successful checks/manual evidence, resolved blockers, current approval gates, review of all new commits and synchronized planning artifacts. Verify that the resulting commit identity satisfies AGENTS.md; if the selected method cannot preserve it, leave the PR open and resolve the identity configuration rather than bypassing protection. Never merge your own pending work without the owner's explicit authorization.

The merge summary must retain the issue reference and describe the actual outcome. After merging, verify main contains the intended change, confirm relevant checks and update the issue/Project status. Close an issue only when all acceptance criteria are satisfied; otherwise record remaining work and keep it open. GitHub may delete the merged source branch automatically. Keep rollback work tracked in an issue and PR as well.

## 7. Repository settings and exceptions

Track settings changes in an issue before applying them. Record the exact settings, before/after verification and any permission limitation in the related PR. Review policy changes like code changes. Urgency can shorten a review cycle with a recorded reason; it does not authorize skipping issue tracking, PRs, privacy safeguards or product/security/development approval gates.

[AGENTS.md](AGENTS.md) contains the repository instructions. [#100](https://github.com/atishay-kasliwal/Atriveo/issues/100) tracks governance, [#99](https://github.com/atishay-kasliwal/Atriveo/issues/99) contributor onboarding, and [#34](https://github.com/atishay-kasliwal/Atriveo/issues/34) policy automation and CI. New contributors can start with the [contributor guide](docs/contributing/README.md). The wider code of conduct and verified enforcement contact remain planned work; this document does not claim they are complete.
