# Contribution policy: verified settings and review status

Tracking issue: [#100](https://github.com/atishay-kasliwal/Atriveo/issues/100). Related: #99 and #34. Policy PR: [#105](https://github.com/atishay-kasliwal/Atriveo/pull/105), branch `docs/100-contribution-workflow`. The policy documents are proposed in that PR; the pre-merge main baseline is recorded below. Owner authorization is recorded in the PR; merge eligibility requires final checks.

## Settings applied and read back

- Main requires pull requests, including for administrators.
- Review conversations must be resolved; stale approvals are dismissed after changes.
- Main uses linear history. Force pushes and branch deletion are blocked.
- Squash merging is enabled; merge-commit and rebase merging are disabled.
- Automatic merging is disabled; merged source branches are deleted automatically.
- Required independent approval count is currently **0** for the solo-maintainer phase. Explicit owner review and merge authorization are documented process requirements, not server-validated approval comments. Appoint an eligible reviewer before requiring an independent approval; authors cannot approve their own PR.
- Required status checks are currently empty. No CI workflow exists, and no automated CI pass is claimed. Real policy/platform checks are tracked in #34 and must exist and pass before being made mandatory.

## Verification

All three issue-form YAML files parsed successfully with the system Ruby YAML parser. Reviewed the contribution guide, PR template, instructions and five Mermaid sources for consistent gates and terminology. Verified the protected-branch/repository settings through fresh API reads and verified main still points to its original commit. This is repository-governance documentation; macOS/Windows application tests are not applicable and no production application code was written.

Commits on this branch explicitly use `Atishay Kasliwal <katishay@gmail.com>` as both author and committer. Final PR verification checks published file hashes, the linked tracking issues, branch identity and commit metadata. Main/PR status is rechecked before completion.

## Remaining review

Owner review and merge authorization were recorded in [PR #105](https://github.com/atishay-kasliwal/Atriveo/pull/105#issuecomment-7604549934). The owner subsequently permitted normal GitHub squash-merge committer metadata while preserving Gmail merge authorship, with no assistant signatures/attribution. The rule is updated in AGENTS.md and CONTRIBUTING.md; authored branch commits keep both Gmail identities. The broader #100 conduct/contact/roadmap work, #99 architecture/setup onboarding and #34 automated checks remain open; this PR uses Refs rather than Closes. Merging this policy does not approve a product design, final stack or application development.
