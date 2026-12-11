# Contribution policy: verified settings and review status

Tracking issue: [#100](https://github.com/atishay-kasliwal/Atriveo/issues/100). Related: #99 and #34. Policy PR: [#105](https://github.com/atishay-kasliwal/Atriveo/pull/105), branch `docs/100-contribution-workflow`. The policy change is tracked in that PR; the pre-merge baseline and chronological verification are recorded below. Owner authorization is recorded in the PR; current merge status is verified separately.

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

## Authorized merge attempt

The owner clarified the normal GitHub squash-committer exception while prohibiting assistant attribution/signatures. Policy revision 2750e52c8fd1f427d671490289f2b8775426824f was published and checked. The authorized merge request with Gmail authorEmail was rejected by GitHub: “Invalid email address”. [Failure record](https://github.com/atishay-kasliwal/Atriveo/pull/105#issuecomment-7610978174). PR #105 remains open and main unchanged; no replacement author email or protection bypass was used. Account email verification could not be inspected with current credentials (email endpoint returned Not Found). Later stacked branches received the same policy clarification to prevent reverting it during eventual integration.

## Account identity clarification

The owner subsequently authorized using the existing GitHub account identity for pushes/merges without forcing the rejected Gmail merge-author email: “you cna push as me doibnt worry about that just dont leave your signanure”. Authored branch commits retain Atishay Kasliwal <katishay@gmail.com> as author and committer. GitHub-created squash merges may use the owner account's normal author identity and GitHub committer metadata. No assistant signature, attribution or co-author trailer is permitted. The prior Invalid email address failure is historical evidence, not a reason to substitute an unrelated identity or bypass branch protection.

## Verified merge and identity

PR #105 was squash-merged through the protected PR workflow at 8e2af9c9d5e8c9891134a4708977399774b93aeb after the owner permitted normal GitHub account merge identity. Read back the merged PR, commit and main ref: the merge author is Atishay Kasliwal / atishay-kasliwal, the commit has one parent, and no assistant attribution or co-author trailer appears. The earlier requested-email failure is resolved. Authored branch commits retain both Gmail identities. Other PRs remain open pending their own authorization; no application development was authorized by this policy merge.
