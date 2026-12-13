# Atriveo issue specifications

Published issue specifications. Stable planning IDs are traceability identifiers; actual GitHub numbers and links are listed below. Changes to behavior, storage or gates must also update flowchart.md.

## E00: [[Epic] M00: Product research and planning (#1)](https://github.com/atishay-kasliwal/Atriveo/issues/1)

<!-- atriveo-planning-id: E00 -->

Planning ID: **[E00 · #1](https://github.com/atishay-kasliwal/Atriveo/issues/1)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Coordinate product research and planning and review the linked child outcomes.

### Background and motivation
Supports the Atriveo PRD and M00 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Coordinate product research and planning and review the linked child outcomes.

### Scope
Deliver the outcome above and document limitations. Parent: none (epic).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] All required M00 children are verified or explicitly deferred with approval.
- [ ] Dependencies and gate evidence are recorded; no scope is silently promoted into v1.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: [M00-01 · #17](https://github.com/atishay-kasliwal/Atriveo/issues/17), [M00-02 · #18](https://github.com/atishay-kasliwal/Atriveo/issues/18), [M00-03 · #19](https://github.com/atishay-kasliwal/Atriveo/issues/19), [M00-04 · #20](https://github.com/atishay-kasliwal/Atriveo/issues/20), [M00-05 · #21](https://github.com/atishay-kasliwal/Atriveo/issues/21).

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M00: Product research and planning; priority: high; labels: epic, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M00-01: [Validate personas, workflows and competitive hypotheses (#17)](https://github.com/atishay-kasliwal/Atriveo/issues/17)

<!-- atriveo-planning-id: M00-01 -->

Planning ID: **[M00-01 · #17](https://github.com/atishay-kasliwal/Atriveo/issues/17)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Interview developers, designers, students and general users; compare retrieval speed, layout control and privacy comprehension using a documented protocol.

### Background and motivation
Supports the Atriveo PRD and M00 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Interview developers, designers, students and general users; compare retrieval speed, layout control and privacy comprehension using a documented protocol.

### Scope
Deliver the outcome above and document limitations. Parent: [E00 · #1](https://github.com/atishay-kasliwal/Atriveo/issues/1).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Interview developers, designers, students and general users; compare retrieval speed, layout control and privacy comprehension using a documented protocol.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M00: Product research and planning; priority: high; labels: research, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M00-02: [Approve PRD, feature inventory and release boundaries (#18)](https://github.com/atishay-kasliwal/Atriveo/issues/18)

<!-- atriveo-planning-id: M00-02 -->

Planning ID: **[M00-02 · #18](https://github.com/atishay-kasliwal/Atriveo/issues/18)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Review every requirement, resolve launch scope and record explicit product approval; keep the vault and advanced integrations outside v1.

### Background and motivation
Supports the Atriveo PRD and M00 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Review every requirement, resolve launch scope and record explicit product approval; keep the vault and advanced integrations outside v1.

### Scope
Deliver the outcome above and document limitations. Parent: [E00 · #1](https://github.com/atishay-kasliwal/Atriveo/issues/1).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Review every requirement, resolve launch scope and record explicit product approval; keep the vault and advanced integrations outside v1.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M00: Product research and planning; priority: critical; labels: documentation, priority: critical.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Storage and visual-plan refinement

Proposed details for evaluation; existing approval gates remain in force. Follow the [flowcharts and change rule](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/flowchart.md).

- [ ] Review the everyday workflow, storage boundaries and approval sequence in flowchart.md as part of product approval.
- [ ] Confirm seven functional launch categories and the separate future vault; diagrams must not imply stack or development approval.


### Owner approval

Approved in the project session on 2026-12-10: seven-category v1 scope, privacy principles and UI exploration. See the approval comment in this issue. Final design, technology stack, security/readiness and production application development remain unapproved.


## M00-03: [Evaluate open source licenses and dependency compatibility (#19)](https://github.com/atishay-kasliwal/Atriveo/issues/19)

<!-- atriveo-planning-id: M00-03 -->

Planning ID: **[M00-03 · #19](https://github.com/atishay-kasliwal/Atriveo/issues/19)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Compare MIT, Apache-2.0 and GPL-3.0 using authoritative texts; document patent, attribution and redistribution tradeoffs before owner selection.

### Background and motivation
Supports the Atriveo PRD and M00 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Compare MIT, Apache-2.0 and GPL-3.0 using authoritative texts; document patent, attribution and redistribution tradeoffs before owner selection.

### Scope
Deliver the outcome above and document limitations. Parent: [E00 · #1](https://github.com/atishay-kasliwal/Atriveo/issues/1).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Compare MIT, Apache-2.0 and GPL-3.0 using authoritative texts; document patent, attribution and redistribution tradeoffs before owner selection.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M00: Product research and planning; priority: high; labels: research, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Readiness refinement

[Readiness report](https://github.com/atishay-kasliwal/Atriveo/blob/docs/32-development-readiness/docs/planning/readiness-review.md). Architecture direction and Apache-2.0 are owner accepted; development and PR merge approvals remain separate.

- [ ] Record owner-selected Apache-2.0 and official LICENSE; actual resolved dependency/license notices audit remains under #34.

Existing native dependencies remain unchanged. No native/application benchmark or independent audit is claimed. Keep this issue open until its complete acceptance evidence is satisfied.

License selection: https://github.com/atishay-kasliwal/Atriveo/issues/19#issuecomment-7610887487


## M00-04: [Confirm Atriveo repository identity and retire the main website (#20)](https://github.com/atishay-kasliwal/Atriveo/issues/20)

<!-- atriveo-planning-id: M00-04 -->

Planning ID: **[M00-04 · #20](https://github.com/atishay-kasliwal/Atriveo/issues/20)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Establish Atriveo as the clipboard repository; preserve the legacy Tracker repository as atriveo-tracker and validate its links/integrations. Retire only atriveo.com and its www alias; preserve all other subdomains and rollback evidence.

### Background and motivation
Supports the Atriveo PRD and M00 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Establish Atriveo as the clipboard repository; preserve the legacy Tracker repository as atriveo-tracker and validate its links/integrations. Retire only atriveo.com and its www alias; preserve all other subdomains and rollback evidence.

### Scope
Deliver the outcome above and document limitations. Parent: [E00 · #1](https://github.com/atishay-kasliwal/Atriveo/issues/1).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Establish Atriveo as the clipboard repository; preserve the legacy Tracker repository as atriveo-tracker and validate its links/integrations. Retire only atriveo.com and its www alias; preserve all other subdomains and rollback evidence.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M00: Product research and planning; priority: high; labels: infrastructure, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M00-05: [Audit existing GitHub resources and publish the planning backlog (#21)](https://github.com/atishay-kasliwal/Atriveo/issues/21)

<!-- atriveo-planning-id: M00-05 -->

Planning ID: **[M00-05 · #21](https://github.com/atishay-kasliwal/Atriveo/issues/21)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Inspect all existing issues including closed items, labels, milestones, templates and docs; reconcile matches before creation; verify every returned issue URL.

### Background and motivation
Supports the Atriveo PRD and M00 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Inspect all existing issues including closed items, labels, milestones, templates and docs; reconcile matches before creation; verify every returned issue URL.

### Scope
Deliver the outcome above and document limitations. Parent: [E00 · #1](https://github.com/atishay-kasliwal/Atriveo/issues/1).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Inspect all existing issues including closed items, labels, milestones, templates and docs; reconcile matches before creation; verify every returned issue URL.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M00: Product research and planning; priority: high; labels: documentation, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## E01: [[Epic] M01: UI and UX design (#2)](https://github.com/atishay-kasliwal/Atriveo/issues/2)

<!-- atriveo-planning-id: E01 -->

Planning ID: **[E01 · #2](https://github.com/atishay-kasliwal/Atriveo/issues/2)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Coordinate ui and ux design and review the linked child outcomes.

### Background and motivation
Supports the Atriveo PRD and M01 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Coordinate ui and ux design and review the linked child outcomes.

### Scope
Deliver the outcome above and document limitations. Parent: none (epic).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] All required M01 children are verified or explicitly deferred with approval.
- [ ] Dependencies and gate evidence are recorded; no scope is silently promoted into v1.

### Dependencies
[M00-02 · #18](https://github.com/atishay-kasliwal/Atriveo/issues/18). See roadmap for milestone-level gates. Epic children: [M01-01 · #22](https://github.com/atishay-kasliwal/Atriveo/issues/22), [M01-02 · #23](https://github.com/atishay-kasliwal/Atriveo/issues/23), [M01-03 · #24](https://github.com/atishay-kasliwal/Atriveo/issues/24), [M01-04 · #25](https://github.com/atishay-kasliwal/Atriveo/issues/25), [M01-05 · #26](https://github.com/atishay-kasliwal/Atriveo/issues/26), [M01-06 · #27](https://github.com/atishay-kasliwal/Atriveo/issues/27).

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M01: UI and UX design; priority: high; labels: epic, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


The owner approved product scope and UI exploration in #18. Remaining M00 follow-ups stay tracked; they do not override this explicit research authorization. Final design and development gates remain open.


## M01-01: [Explore multiple horizontal workspace concepts (#22)](https://github.com/atishay-kasliwal/Atriveo/issues/22)

<!-- atriveo-planning-id: M01-01 -->

Planning ID: **[M01-01 · #22](https://github.com/atishay-kasliwal/Atriveo/issues/22)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Produce at least three original concepts with one through eight column states, persistent bottom dock, independent vertical scrolling and narrow-window horizontal navigation.

### Background and motivation
Supports the Atriveo PRD and M01 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Produce at least three original concepts with one through eight column states, persistent bottom dock, independent vertical scrolling and narrow-window horizontal navigation.

### Scope
Deliver the outcome above and document limitations. Parent: [E01 · #2](https://github.com/atishay-kasliwal/Atriveo/issues/2).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Produce at least three original concepts with one through eight column states, persistent bottom dock, independent vertical scrolling and narrow-window horizontal navigation.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M00-02 · #18](https://github.com/atishay-kasliwal/Atriveo/issues/18) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M01: UI and UX design; priority: high; labels: design, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.

### End-to-end UI research refinement

Owner authorized UI research and requested the Copy Haste feel. [Review document](https://github.com/atishay-kasliwal/Atriveo/blob/docs/22-copy-haste-ui-research/docs/design/ui-ux-research.md).

- [ ] Review the sourced end-to-end UI/UX report, three original concepts and one-through-eight/narrow-window study against the owner’s Copy Haste feel preference.
- [ ] Distinguish observed images, vendor claims, original proposals and unverified native behavior; validate static render quality without claiming interactive tests.
- [ ] Record owner feedback before final design selection; leave this issue open for review.

Product approval is recorded in #18. Final design, stack and application-development approval remain outstanding.

### Tinted-glass material revision

Owner requested a warmer premium/cozy Apple-like finish. [Material direction](https://github.com/atishay-kasliwal/Atriveo/blob/docs/22-copy-haste-ui-research/docs/design/material-direction.md), in existing PR #106.

- [ ] Review revision 2 of the existing concepts for the owner’s premium/cozy tinted-glass direction, including light, dark and opaque variants.
- [ ] Keep all visuals static proposals and obtain owner feedback before final design approval.

No final design, stack, native material implementation or application development is approved.

### Twelve-direction visual exploration

Owner requested 10–15 experiments before finalization. [Current twelve-direction gallery](https://github.com/atishay-kasliwal/Atriveo/blob/docs/22-copy-haste-ui-research/docs/design/experiments/README.md), in existing PR #106.

- [ ] Review twelve distinct original visual directions and their numbered comparison sheet before selecting a final style.
- [ ] Record the owner-selected Pearl light/Smoked dark pair and refine it in matched layouts/window sizes; do not treat starting-direction selection as final design approval.

No final visual direction, native material or production UI is approved.

### Owner-selected theme pair and footer

[Owner selection record](https://github.com/atishay-kasliwal/Atriveo/issues/22#issuecomment-7610232122). [Current pair](https://github.com/atishay-kasliwal/Atriveo/blob/docs/22-copy-haste-ui-research/docs/design/selected/README.md), in PR #106.

- [ ] Refine the owner-selected starting pair: 01 Pearl Glass for light and 02 Smoked Glass for dark.
- [ ] Use the integrated full-width bottom rail from 04/06 with a thin separator and left-aligned minimized categories, preserving horizontal workspace behavior.

This is selection for refinement, not final design approval under #27 or application-development approval.


## M01-02: [Design content cards, details and management flows (#23)](https://github.com/atishay-kasliwal/Atriveo/issues/23)

<!-- atriveo-planning-id: M01-02 -->

Planning ID: **[M01-02 · #23](https://github.com/atishay-kasliwal/Atriveo/issues/23)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Cover seven launch categories, empty/loading/error states, editing, context menus, bulk actions, search, settings and history management.

### Background and motivation
Supports the Atriveo PRD and M01 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Cover seven launch categories, empty/loading/error states, editing, context menus, bulk actions, search, settings and history management.

### Scope
Deliver the outcome above and document limitations. Parent: [E01 · #2](https://github.com/atishay-kasliwal/Atriveo/issues/2).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Cover seven launch categories, empty/loading/error states, editing, context menus, bulk actions, search, settings and history management.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M00-02 · #18](https://github.com/atishay-kasliwal/Atriveo/issues/18) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M01: UI and UX design; priority: high; labels: design, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.

### End-to-end UI research refinement

Owner authorized UI research and requested the Copy Haste feel. [Review document](https://github.com/atishay-kasliwal/Atriveo/blob/docs/22-copy-haste-ui-research/docs/design/ui-ux-research.md).

- [ ] Use the report’s category-card matrix, journeys, search/selection/detail behavior and failure states as the first design specification.
- [ ] Refine and validate interactive card, editing, bulk/queue, permission and recovery flows before treating the design as final.

Product approval is recorded in #18. Final design, stack and application-development approval remain outstanding.


## M01-03: [Design themes, typography and native platform adaptations (#24)](https://github.com/atishay-kasliwal/Atriveo/issues/24)

<!-- atriveo-planning-id: M01-03 -->

Planning ID: **[M01-03 · #24](https://github.com/atishay-kasliwal/Atriveo/issues/24)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Use neutral colors, compact readable density and original assets; include light/dark/system, small windows and large monitors on both platforms.

### Background and motivation
Supports the Atriveo PRD and M01 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Use neutral colors, compact readable density and original assets; include light/dark/system, small windows and large monitors on both platforms.

### Scope
Deliver the outcome above and document limitations. Parent: [E01 · #2](https://github.com/atishay-kasliwal/Atriveo/issues/2).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Use neutral colors, compact readable density and original assets; include light/dark/system, small windows and large monitors on both platforms.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M00-02 · #18](https://github.com/atishay-kasliwal/Atriveo/issues/18) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M01: UI and UX design; priority: high; labels: design, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.

### End-to-end UI research refinement

Owner authorized UI research and requested the Copy Haste feel. [Review document](https://github.com/atishay-kasliwal/Atriveo/blob/docs/22-copy-haste-ui-research/docs/design/ui-ux-research.md).

- [ ] Review the original light/dark concept boards, native chrome differences and proposed typography/spacing/density tokens; they are Atriveo proposals, not extracted proprietary tokens.
- [ ] Use the checked solid-color contrast pairs as a starting point and validate all rendered states, scaling and transparency in the next design pass.

Product approval is recorded in #18. Final design, stack and application-development approval remain outstanding.

### Tinted-glass material revision

Owner requested a warmer premium/cozy Apple-like finish. [Material direction](https://github.com/atishay-kasliwal/Atriveo/blob/docs/22-copy-haste-ui-research/docs/design/material-direction.md), in existing PR #106.

- [ ] Use restrained tinted glass in navigation/controls, thicker satin content, soft depth, original line icons and a floating minimized dock; avoid glass lenses on every content card.
- [ ] Validate light/dark/opaque appearance, legibility, focus, inactive state and visual hierarchy; the native effect is not selected by the mockups.

No final design, stack, native material implementation or application development is approved.

### Twelve-direction visual exploration

Owner requested 10–15 experiments before finalization. [Current twelve-direction gallery](https://github.com/atishay-kasliwal/Atriveo/blob/docs/22-copy-haste-ui-research/docs/design/experiments/README.md), in existing PR #106.

- [ ] Compare material, tint, geometry, typography, card treatment and density as separate design variables across the twelve studies.
- [ ] Use the same synthetic content and preserve the horizontal category row/dock; allow combining the strongest aspects after owner feedback.

No final visual direction, native material or production UI is approved.

### Owner-selected theme pair and footer

[Owner selection record](https://github.com/atishay-kasliwal/Atriveo/issues/22#issuecomment-7610232122). [Current pair](https://github.com/atishay-kasliwal/Atriveo/blob/docs/22-copy-haste-ui-research/docs/design/selected/README.md), in PR #106.

- [ ] Use the same layout, content, category/dock order and semantics in Pearl light and Smoked dark; theme does not determine platform chrome.
- [ ] Preserve Light/Dark/System appearance, reduced-transparency fallback, narrow-window overflow and pending accessibility/platform validation.

This is selection for refinement, not final design approval under #27 or application-development approval.


## M01-04: [Design keyboard, screen-reader and internationalized flows (#25)](https://github.com/atishay-kasliwal/Atriveo/issues/25)

<!-- atriveo-planning-id: M01-04 -->

Planning ID: **[M01-04 · #25](https://github.com/atishay-kasliwal/Atriveo/issues/25)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Document focus order, shortcuts, visible focus, zoom, contrast, reduced motion, localization and RTL behavior; no drag-only controls.

### Background and motivation
Supports the Atriveo PRD and M01 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Document focus order, shortcuts, visible focus, zoom, contrast, reduced motion, localization and RTL behavior; no drag-only controls.

### Scope
Deliver the outcome above and document limitations. Parent: [E01 · #2](https://github.com/atishay-kasliwal/Atriveo/issues/2).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Document focus order, shortcuts, visible focus, zoom, contrast, reduced motion, localization and RTL behavior; no drag-only controls.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M00-02 · #18](https://github.com/atishay-kasliwal/Atriveo/issues/18) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M01: UI and UX design; priority: high; labels: accessibility, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.

### End-to-end UI research refinement

Owner authorized UI research and requested the Copy Haste feel. [Review document](https://github.com/atishay-kasliwal/Atriveo/blob/docs/22-copy-haste-ui-research/docs/design/ui-ux-research.md).

- [ ] Review keyboard/focus semantics, non-drag controls, global-shortcut conflicts, accessibility announcements, text scaling, IME and RTL behavior in the report.
- [ ] Keep VoiceOver/NVDA/Narrator/native tests and formative study outcomes marked unverified until actually performed.

Product approval is recorded in #18. Final design, stack and application-development approval remain outstanding.

### Tinted-glass material revision

Owner requested a warmer premium/cozy Apple-like finish. [Material direction](https://github.com/atishay-kasliwal/Atriveo/blob/docs/22-copy-haste-ui-research/docs/design/material-direction.md), in existing PR #106.

- [ ] Honor reduced transparency/increased contrast with an opaque alternative that preserves all layout, actions and keyboard semantics.
- [ ] Validate composited material contrast over light/dark/busy backgrounds; previous solid-color checks do not prove dynamic material conformance.

No final design, stack, native material implementation or application development is approved.

### Twelve-direction visual exploration

Owner requested 10–15 experiments before finalization. [Current twelve-direction gallery](https://github.com/atishay-kasliwal/Atriveo/blob/docs/22-copy-haste-ui-research/docs/design/experiments/README.md), in existing PR #106.

- [ ] Validate the shortlisted visual recipes for reading comfort, target size, focus, scaling, keyboard use and reduced transparency/increased contrast.
- [ ] Do not treat a small contact sheet, static render or preference statement as native accessibility/usability evidence.

No final visual direction, native material or production UI is approved.


## M01-05: [Explore workspace presets and locked vault roadmap states (#26)](https://github.com/atishay-kasliwal/Atriveo/issues/26)

<!-- atriveo-planning-id: M01-05 -->

Planning ID: **[M01-05 · #26](https://github.com/atishay-kasliwal/Atriveo/issues/26)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Explore developer/designer/student/general presets; clearly label vault as unavailable in v1 with no credential entry; layout never implies unlocked access.

### Background and motivation
Supports the Atriveo PRD and M01 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Explore developer/designer/student/general presets; clearly label vault as unavailable in v1 with no credential entry; layout never implies unlocked access.

### Scope
Deliver the outcome above and document limitations. Parent: [E01 · #2](https://github.com/atishay-kasliwal/Atriveo/issues/2).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Explore developer/designer/student/general presets; clearly label vault as unavailable in v1 with no credential entry; layout never implies unlocked access.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M00-02 · #18](https://github.com/atishay-kasliwal/Atriveo/issues/18) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M01: UI and UX design; priority: medium; labels: design, priority: medium.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.

### End-to-end UI research refinement

Owner authorized UI research and requested the Copy Haste feel. [Review document](https://github.com/atishay-kasliwal/Atriveo/blob/docs/22-copy-haste-ui-research/docs/design/ui-ux-research.md).

- [ ] Review the developer/designer/student/general preset table and a clear unavailable future-vault state.
- [ ] Decide whether the future vault roadmap slot appears in v1; it must not accept credentials or imply functional encryption.

Product approval is recorded in #18. Final design, stack and application-development approval remain outstanding.


## M01-06: [Record final design approval (#27)](https://github.com/atishay-kasliwal/Atriveo/issues/27)

<!-- atriveo-planning-id: M01-06 -->

Planning ID: **[M01-06 · #27](https://github.com/atishay-kasliwal/Atriveo/issues/27)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Review concepts and complete interaction specifications; obtain explicit owner approval before any production UI.

### Background and motivation
Supports the Atriveo PRD and M01 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Review concepts and complete interaction specifications; obtain explicit owner approval before any production UI.

### Scope
Deliver the outcome above and document limitations. Parent: [E01 · #2](https://github.com/atishay-kasliwal/Atriveo/issues/2).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Review concepts and complete interaction specifications; obtain explicit owner approval before any production UI.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M00-02 · #18](https://github.com/atishay-kasliwal/Atriveo/issues/18), [M01-01 · #22](https://github.com/atishay-kasliwal/Atriveo/issues/22), [M01-02 · #23](https://github.com/atishay-kasliwal/Atriveo/issues/23), [M01-03 · #24](https://github.com/atishay-kasliwal/Atriveo/issues/24), [M01-04 · #25](https://github.com/atishay-kasliwal/Atriveo/issues/25), [M01-05 · #26](https://github.com/atishay-kasliwal/Atriveo/issues/26). See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M01: UI and UX design; priority: critical; labels: design, priority: critical.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.

### End-to-end UI research refinement

Owner authorized UI research and requested the Copy Haste feel. [Review document](https://github.com/atishay-kasliwal/Atriveo/blob/docs/22-copy-haste-ui-research/docs/design/ui-ux-research.md).

- [ ] Treat research acceptance, selected design direction and final design approval as separate records.
- [ ] Before closing this approval gate, resolve the review checklist, inspect the selected prototype, validate critical keyboard/privacy/responsive states and record explicit owner approval.

Product approval is recorded in #18. Final design, stack and application-development approval remain outstanding.


## E02: [[Epic] M02: Technical architecture and security (#3)](https://github.com/atishay-kasliwal/Atriveo/issues/3)

<!-- atriveo-planning-id: E02 -->

Planning ID: **[E02 · #3](https://github.com/atishay-kasliwal/Atriveo/issues/3)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Coordinate technical architecture and security and review the linked child outcomes.

### Background and motivation
Supports the Atriveo PRD and M02 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Coordinate technical architecture and security and review the linked child outcomes.

### Scope
Deliver the outcome above and document limitations. Parent: none (epic).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] All required M02 children are verified or explicitly deferred with approval.
- [ ] Dependencies and gate evidence are recorded; no scope is silently promoted into v1.

### Dependencies
[E00 · #1](https://github.com/atishay-kasliwal/Atriveo/issues/1), [E01 · #2](https://github.com/atishay-kasliwal/Atriveo/issues/2) See roadmap for milestone-level gates. Epic children: [M02-01 · #28](https://github.com/atishay-kasliwal/Atriveo/issues/28), [M02-02 · #29](https://github.com/atishay-kasliwal/Atriveo/issues/29), [M02-03 · #30](https://github.com/atishay-kasliwal/Atriveo/issues/30), [M02-04 · #31](https://github.com/atishay-kasliwal/Atriveo/issues/31), [M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32).

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M02: Technical architecture and security; priority: high; labels: epic, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M02-01: [Compare desktop technology candidates after product and design approval (#28)](https://github.com/atishay-kasliwal/Atriveo/issues/28)

<!-- atriveo-planning-id: M02-01 -->

Planning ID: **[M02-01 · #28](https://github.com/atishay-kasliwal/Atriveo/issues/28)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Compare Tauri/Rust/React/TypeScript, Electron, Qt and native options across size, memory, clipboard, accessibility, packaging, maintenance, security, licensing and extensibility; request stack approval.

### Background and motivation
Supports the Atriveo PRD and M02 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Compare Tauri/Rust/React/TypeScript, Electron, Qt and native options across size, memory, clipboard, accessibility, packaging, maintenance, security, licensing and extensibility; request stack approval.

### Scope
Deliver the outcome above and document limitations. Parent: [E02 · #3](https://github.com/atishay-kasliwal/Atriveo/issues/3).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Compare Tauri/Rust/React/TypeScript, Electron, Qt and native options across size, memory, clipboard, accessibility, packaging, maintenance, security, licensing and extensibility; request stack approval.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M00-02 · #18](https://github.com/atishay-kasliwal/Atriveo/issues/18), [M01-06 · #27](https://github.com/atishay-kasliwal/Atriveo/issues/27), [M09-01 · #65](https://github.com/atishay-kasliwal/Atriveo/issues/65), [M09-02 · #66](https://github.com/atishay-kasliwal/Atriveo/issues/66). See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M02: Technical architecture and security; priority: critical; labels: architecture, priority: critical.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


- [ ] Record explicit owner approval of the selected stack and the comparison evidence before architecture is finalized.


### Storage and visual-plan refinement

Proposed details for evaluation; existing approval gates remain in force. Follow the [flowcharts and change rule](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/flowchart.md).

- [ ] Evaluate Rust plus TypeScript/Tauri alongside the existing alternatives after product/design approval; record the tradeoffs and explicit stack approval.
- [ ] Evaluate SQLite/FTS5, attachment storage and encryption options for footprint, search quality, backup consistency, licenses and platform integration; these remain candidates.


## M02-02: [Plan architecture and record approved decisions (#29)](https://github.com/atishay-kasliwal/Atriveo/issues/29)

<!-- atriveo-planning-id: M02-02 -->

Planning ID: **[M02-02 · #29](https://github.com/atishay-kasliwal/Atriveo/issues/29)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Define platform boundaries, content lifecycle, background work, persistence contracts, migrations, parser isolation and ADRs using the owner-approved stack in ADR 0001; detailed architecture remains proposed.

### Background and motivation
Supports the Atriveo PRD and M02 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Define platform boundaries, content lifecycle, background work, persistence contracts, migrations, parser isolation and ADRs using the owner-approved stack in ADR 0001; detailed architecture remains proposed.

### Scope
Deliver the outcome above and document limitations. Parent: [E02 · #3](https://github.com/atishay-kasliwal/Atriveo/issues/3).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Define platform boundaries, content lifecycle, background work, persistence contracts, migrations, parser isolation and ADRs using the owner-approved stack in ADR 0001; detailed architecture remains proposed.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-01 · #28](https://github.com/atishay-kasliwal/Atriveo/issues/28), [M02-03 · #30](https://github.com/atishay-kasliwal/Atriveo/issues/30), [M02-04 · #31](https://github.com/atishay-kasliwal/Atriveo/issues/31). See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M02: Technical architecture and security; priority: high; labels: architecture, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Storage and visual-plan refinement

Proposed details for evaluation; existing approval gates remain in force. Follow the [flowcharts and change rule](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/flowchart.md).

- [ ] Maintain flowchart.md as the visual guide to approved behavior, data ownership and stage gates.
- [ ] Every plan change updates affected diagrams/explanations and the related PRD, roadmap, applicable ADRs, issues, inventory and manifest; record a reviewed-no-change reason when diagrams are unaffected.
- [ ] Resolve chart/document/backlog conflicts before dependent implementation; chart edits do not grant approval.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/system-design.md).

- [ ] Review Rust-owned privacy/storage/actions, narrow validated UI commands and restricted decoder boundary; record acceptance or revisions in ADR 0002.
- [ ] Define bounded multi-format snapshot, generation/revision checks, writer barriers, backpressure and no stale-job resurrection; no native behavior is claimed tested.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


### Readiness refinement

[Readiness report](https://github.com/atishay-kasliwal/Atriveo/blob/docs/32-development-readiness/docs/planning/readiness-review.md). Architecture direction and Apache-2.0 are owner accepted; development and PR merge approvals remain separate.

- [ ] Record owner acceptance of ADR 0002 service boundaries; retain native/platform evidence and complete issue definition of done before closure.

Existing native dependencies remain unchanged. No native/application benchmark or independent audit is claimed. Keep this issue open until its complete acceptance evidence is satisfied.

Architecture approval: https://github.com/atishay-kasliwal/Atriveo/issues/29#issuecomment-7610887253


## M02-03: [Threat-model clipboard capture, previews and local storage (#30)](https://github.com/atishay-kasliwal/Atriveo/issues/30)

<!-- atriveo-planning-id: M02-03 -->

Planning ID: **[M02-03 · #30](https://github.com/atishay-kasliwal/Atriveo/issues/30)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Map assets, trust boundaries and attackers; address hostile HTML/images, oversized payloads, local account access, OS clipboard exposure, optional network requests and update supply chain.

### Background and motivation
Supports the Atriveo PRD and M02 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Map assets, trust boundaries and attackers; address hostile HTML/images, oversized payloads, local account access, OS clipboard exposure, optional network requests and update supply chain.

### Scope
Deliver the outcome above and document limitations. Parent: [E02 · #3](https://github.com/atishay-kasliwal/Atriveo/issues/3).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Map assets, trust boundaries and attackers; address hostile HTML/images, oversized payloads, local account access, OS clipboard exposure, optional network requests and update supply chain.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M00-02 · #18](https://github.com/atishay-kasliwal/Atriveo/issues/18), [M01-06 · #27](https://github.com/atishay-kasliwal/Atriveo/issues/27) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M02: Technical architecture and security; priority: critical; labels: security, privacy, priority: critical.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/threat-model.md).

- [ ] Review threats T01–T15, trust boundaries, controls, test mappings and residual risks with an accountable maintainer.
- [ ] Explicitly retain limits for unmarked secrets, source attribution, active-account compromise, OS swap/clipboard and valid-backup rollback; vault independent review remains separate.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


### Readiness refinement

[Readiness report](https://github.com/atishay-kasliwal/Atriveo/blob/docs/32-development-readiness/docs/planning/readiness-review.md). Architecture direction and Apache-2.0 are owner accepted; development and PR merge approvals remain separate.

- [ ] Record owner acceptance of the initial threat-model direction; no implementation validation, independent audit or blanket residual-risk acceptance claimed.

Existing native dependencies remain unchanged. No native/application benchmark or independent audit is claimed. Keep this issue open until its complete acceptance evidence is satisfied.

Architecture approval: https://github.com/atishay-kasliwal/Atriveo/issues/29#issuecomment-7610887253


## M02-04: [Evaluate secure storage and OS key management (#31)](https://github.com/atishay-kasliwal/Atriveo/issues/31)

<!-- atriveo-planning-id: M02-04 -->

Planning ID: **[M02-04 · #31](https://github.com/atishay-kasliwal/Atriveo/issues/31)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Compare ordinary history encryption choices, OS credential stores and biometric constraints separately on macOS/Windows; state backup and deletion limitations.

### Background and motivation
Supports the Atriveo PRD and M02 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Compare ordinary history encryption choices, OS credential stores and biometric constraints separately on macOS/Windows; state backup and deletion limitations.

### Scope
Deliver the outcome above and document limitations. Parent: [E02 · #3](https://github.com/atishay-kasliwal/Atriveo/issues/3).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Compare ordinary history encryption choices, OS credential stores and biometric constraints separately on macOS/Windows; state backup and deletion limitations.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-03 · #30](https://github.com/atishay-kasliwal/Atriveo/issues/30). See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M02: Technical architecture and security; priority: high; labels: security, privacy, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Storage and visual-plan refinement

Proposed details for evaluation; existing approval gates remain in force. Follow the [flowcharts and change rule](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/flowchart.md).

- [ ] Evaluate encryption for database, external attachments, thumbnails, OCR, indexes, journals, temporary files and backups together; database encryption alone is insufficient for separate files.
- [ ] Compare SQLCipher Community and established attachment-encryption libraries; document key storage, OS unlock behavior, recovery, performance and licensing without custom cryptography; ADR 0003 remains a recommendation pending review.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/storage-security.md).

- [ ] Review ADR 0003: SQLCipher Community plus authenticated attachment encryption and OS-protected key bundle; approve or revise before implementation.
- [ ] Verify provider/binding maintenance and licenses, temp/WAL/FTS/thumbnail coverage, lock/key-loss behavior, rotation and portable backup KDF/envelope before adopting dependencies.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


### Readiness refinement

[Readiness report](https://github.com/atishay-kasliwal/Atriveo/blob/docs/32-development-readiness/docs/planning/readiness-review.md). Architecture direction and Apache-2.0 are owner accepted; development and PR merge approvals remain separate.

- [ ] Record owner acceptance of ADR 0003 encryption direction; review candidate binding/provider source and licenses, then verify actual builds/temp/key/backup behavior before persistent payloads.

Existing native dependencies remain unchanged. No native/application benchmark or independent audit is claimed. Keep this issue open until its complete acceptance evidence is satisfied.

Architecture approval: https://github.com/atishay-kasliwal/Atriveo/issues/29#issuecomment-7610887253


## M02-05: [Refine backlog and obtain development readiness approval (#32)](https://github.com/atishay-kasliwal/Atriveo/issues/32)

<!-- atriveo-planning-id: M02-05 -->

Planning ID: **[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Split approved implementation scope, reconcile dependencies and estimates, attach approved design/stack/security ADRs and test plans; obtain explicit development authorization.

### Background and motivation
Supports the Atriveo PRD and M02 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Split approved implementation scope, reconcile dependencies and estimates, attach approved design/stack/security ADRs and test plans; obtain explicit development authorization.

### Scope
Deliver the outcome above and document limitations. Parent: [E02 · #3](https://github.com/atishay-kasliwal/Atriveo/issues/3).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Split approved implementation scope, reconcile dependencies and estimates, attach approved design/stack/security ADRs and test plans; obtain explicit development authorization.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-01 · #28](https://github.com/atishay-kasliwal/Atriveo/issues/28), [M02-02 · #29](https://github.com/atishay-kasliwal/Atriveo/issues/29), [M02-03 · #30](https://github.com/atishay-kasliwal/Atriveo/issues/30), [M02-04 · #31](https://github.com/atishay-kasliwal/Atriveo/issues/31), [M10-01 · #70](https://github.com/atishay-kasliwal/Atriveo/issues/70). See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M02: Technical architecture and security; priority: critical; labels: architecture, priority: critical.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


- [ ] Attach approved product/design/stack decisions, architecture and security reviews, performance/test plans and refined backlog; record explicit owner authorization before any production application code.


### Storage and visual-plan refinement

Proposed details for evaluation; existing approval gates remain in force. Follow the [flowcharts and change rule](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/flowchart.md).

- [ ] Read back the flowcharts against approved product/design/stack/security decisions and native GitHub dependencies before requesting readiness approval.
- [ ] Require the chart-maintenance check in change review; record explicit owner authorization before application development.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/verification-readiness.md).

- [ ] Review documented delivery slices, decisions, risk owners and remaining readiness checklist; assign estimates with confidence after platform/binding evidence.
- [ ] Do not mark development ready until architecture/security decisions, platform matrix, dependency/license review, outstanding design checks and explicit owner readiness authorization are recorded.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


### Readiness refinement

[Readiness report](https://github.com/atishay-kasliwal/Atriveo/blob/docs/32-development-readiness/docs/planning/readiness-review.md). Architecture direction and Apache-2.0 are owner accepted; development and PR merge approvals remain separate.

- [ ] Review readiness-review.md and implementation-backlog.md, including relative sizes, verified 104-issue/148-edge graph and proposed foundation scope #33/#34.
- [ ] Require an explicit scoped owner development authorization; report GitHub author-email merge failure and preserve all existing native blockers.

Existing native dependencies remain unchanged. No native/application benchmark or independent audit is claimed. Keep this issue open until its complete acceptance evidence is satisfied.


## E03: [[Epic] M03: Application foundation (#4)](https://github.com/atishay-kasliwal/Atriveo/issues/4)

<!-- atriveo-planning-id: E03 -->

Planning ID: **[E03 · #4](https://github.com/atishay-kasliwal/Atriveo/issues/4)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Coordinate application foundation and review the linked child outcomes.

### Background and motivation
Supports the Atriveo PRD and M03 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Coordinate application foundation and review the linked child outcomes.

### Scope
Deliver the outcome above and document limitations. Parent: none (epic).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] All required M03 children are verified or explicitly deferred with approval.
- [ ] Dependencies and gate evidence are recorded; no scope is silently promoted into v1.

### Dependencies
[E02 · #3](https://github.com/atishay-kasliwal/Atriveo/issues/3) See roadmap for milestone-level gates. Epic children: [M03-01 · #33](https://github.com/atishay-kasliwal/Atriveo/issues/33), [M03-02 · #34](https://github.com/atishay-kasliwal/Atriveo/issues/34), [M03-03 · #35](https://github.com/atishay-kasliwal/Atriveo/issues/35).

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M03: Application foundation; priority: high; labels: epic, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M03-01: [Create approved application foundation and lifecycle (#33)](https://github.com/atishay-kasliwal/Atriveo/issues/33)

<!-- atriveo-planning-id: M03-01 -->

Planning ID: **[M03-01 · #33](https://github.com/atishay-kasliwal/Atriveo/issues/33)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Only after readiness approval, establish application lifecycle, configuration, local data directories, background/foreground behavior and offline first run.

### Background and motivation
Supports the Atriveo PRD and M03 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Only after readiness approval, establish application lifecycle, configuration, local data directories, background/foreground behavior and offline first run.

### Scope
Deliver the outcome above and document limitations. Parent: [E03 · #4](https://github.com/atishay-kasliwal/Atriveo/issues/4).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Only after readiness approval, establish application lifecycle, configuration, local data directories, background/foreground behavior and offline first run.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M03: Application foundation; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Readiness refinement

[Readiness report](https://github.com/atishay-kasliwal/Atriveo/blob/docs/32-development-readiness/docs/planning/readiness-review.md). Architecture direction and Apache-2.0 are owner accepted; development and PR merge approvals remain separate.

- [ ] After explicit #32 scoped approval, implement only synthetic foundation/lifecycle and narrow validated command boundary; no clipboard read, persistent payload, decoder, vault, external fetch or update download in first slice.
- [ ] Document both-platform build/launch/offline behavior and clear failed/unavailable states without marking native clipboard behavior validated.

Existing native dependencies remain unchanged. No native/application benchmark or independent audit is claimed. Keep this issue open until its complete acceptance evidence is satisfied.


## M03-02: [Establish CI, dependency policy and reproducible builds (#34)](https://github.com/atishay-kasliwal/Atriveo/issues/34)

<!-- atriveo-planning-id: M03-02 -->

Planning ID: **[M03-02 · #34](https://github.com/atishay-kasliwal/Atriveo/issues/34)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Use approved stack and both OS runners; define dependency review, license audit, build provenance and protected release secrets.

### Background and motivation
Supports the Atriveo PRD and M03 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Use approved stack and both OS runners; define dependency review, license audit, build provenance and protected release secrets.

### Scope
Deliver the outcome above and document limitations. Parent: [E03 · #4](https://github.com/atishay-kasliwal/Atriveo/issues/4).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Use approved stack and both OS runners; define dependency review, license audit, build provenance and protected release secrets.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M03: Application foundation; priority: high; labels: infrastructure, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.

### Issue-first contribution governance

Tracked policy work for the required issue → branch → PR → review → merge cycle.

- [ ] Plan automated checks for linked issues, issue/PR completeness, branch naming, approved commit identity, forbidden attribution trailers, chart alignment and appropriate platform tests.
- [ ] Add required status-check contexts only after real checks exist and have passed. No CI check is currently configured; manual evidence is required and must not be described as an automated pass.
- [ ] Repository policy automation may be planned before app development; application build/test pipelines remain subject to the existing readiness gate.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/verification-readiness.md).

- [ ] Plan pinned dependencies, actual CI checks, signed release-secret handling and license notices; do not invent green CI or require nonexistent check contexts.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


### Readiness refinement

[Readiness report](https://github.com/atishay-kasliwal/Atriveo/blob/docs/32-development-readiness/docs/planning/readiness-review.md). Architecture direction and Apache-2.0 are owner accepted; development and PR merge approvals remain separate.

- [ ] After explicit #32 approval, pin published stable tooling/dependencies and both lockfiles, inspect build-script source downloads and record resolved notices/SBOM/advisories.
- [ ] Run actual macOS/Windows build checks; require only observed existing CI contexts. Rust toolchain readiness is currently unverified; no compile success is claimed.

Existing native dependencies remain unchanged. No native/application benchmark or independent audit is claimed. Keep this issue open until its complete acceptance evidence is satisfied.


## M03-03: [Implement crash recovery and safe migrations (#35)](https://github.com/atishay-kasliwal/Atriveo/issues/35)

<!-- atriveo-planning-id: M03-03 -->

Planning ID: **[M03-03 · #35](https://github.com/atishay-kasliwal/Atriveo/issues/35)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Recover interrupted writes and configuration; detect corrupted stores, preserve recoverable data and prevent silent destructive resets.

### Background and motivation
Supports the Atriveo PRD and M03 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Recover interrupted writes and configuration; detect corrupted stores, preserve recoverable data and prevent silent destructive resets.

### Scope
Deliver the outcome above and document limitations. Parent: [E03 · #4](https://github.com/atishay-kasliwal/Atriveo/issues/4).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Recover interrupted writes and configuration; detect corrupted stores, preserve recoverable data and prevent silent destructive resets.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M03: Application foundation; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Storage and visual-plan refinement

Proposed details for evaluation; existing approval gates remain in force. Follow the [flowcharts and change rule](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/flowchart.md).

- [ ] Define and validate recovery for interrupted database/attachment writes, missing payloads and orphaned files without silently discarding recoverable user data.
- [ ] Use synthetic fixtures to interrupt capture and backup and verify that recovery respects exclusions and privacy purge.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/storage-security.md).

- [ ] Test interruption at encrypted blob staging/rename/SQL commit, purge, migration and restore activation boundaries; preserve the active or last valid dataset without plaintext recovery copies.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## E04: [[Epic] M04: Clipboard monitoring and storage (#5)](https://github.com/atishay-kasliwal/Atriveo/issues/5)

<!-- atriveo-planning-id: E04 -->

Planning ID: **[E04 · #5](https://github.com/atishay-kasliwal/Atriveo/issues/5)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Coordinate clipboard monitoring and storage and review the linked child outcomes.

### Background and motivation
Supports the Atriveo PRD and M04 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Coordinate clipboard monitoring and storage and review the linked child outcomes.

### Scope
Deliver the outcome above and document limitations. Parent: none (epic).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] All required M04 children are verified or explicitly deferred with approval.
- [ ] Dependencies and gate evidence are recorded; no scope is silently promoted into v1.

### Dependencies
[E03 · #4](https://github.com/atishay-kasliwal/Atriveo/issues/4), [E08 · #9](https://github.com/atishay-kasliwal/Atriveo/issues/9), [E09 · #10](https://github.com/atishay-kasliwal/Atriveo/issues/10) See roadmap for milestone-level gates. Epic children: [M04-01 · #36](https://github.com/atishay-kasliwal/Atriveo/issues/36), [M04-02 · #37](https://github.com/atishay-kasliwal/Atriveo/issues/37), [M04-03 · #38](https://github.com/atishay-kasliwal/Atriveo/issues/38), [M04-04 · #39](https://github.com/atishay-kasliwal/Atriveo/issues/39).

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M04: Clipboard monitoring and storage; priority: high; labels: epic, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M04-01: [Implement global clipboard monitoring and capture queue (#36)](https://github.com/atishay-kasliwal/Atriveo/issues/36)

<!-- atriveo-planning-id: M04-01 -->

Planning ID: **[M04-01 · #36](https://github.com/atishay-kasliwal/Atriveo/issues/36)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Capture supported clipboard representations with bounded queues, ordering, rapid-copy handling, retries and protection against self-copy feedback; exclusions run before persistence.

### Background and motivation
Supports the Atriveo PRD and M04 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Capture supported clipboard representations with bounded queues, ordering, rapid-copy handling, retries and protection against self-copy feedback; exclusions run before persistence.

### Scope
Deliver the outcome above and document limitations. Parent: [E04 · #5](https://github.com/atishay-kasliwal/Atriveo/issues/5).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Capture supported clipboard representations with bounded queues, ordering, rapid-copy handling, retries and protection against self-copy feedback; exclusions run before persistence.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32), [M02-03 · #30](https://github.com/atishay-kasliwal/Atriveo/issues/30), [M03-01 · #33](https://github.com/atishay-kasliwal/Atriveo/issues/33), [M08-01 · #60](https://github.com/atishay-kasliwal/Atriveo/issues/60), [M09-01 · #65](https://github.com/atishay-kasliwal/Atriveo/issues/65), [M09-02 · #66](https://github.com/atishay-kasliwal/Atriveo/issues/66) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M04: Clipboard monitoring and storage; priority: critical; labels: feature, priority: critical.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/system-design.md).

- [ ] Capture one stable supported multi-format snapshot, recheck sequence tokens, suppress only matching self-writes, bound retries/queues and report skips without payload logs.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## M04-02: [Implement local history persistence and retrieval (#37)](https://github.com/atishay-kasliwal/Atriveo/issues/37)

<!-- atriveo-planning-id: M04-02 -->

Planning ID: **[M04-02 · #37](https://github.com/atishay-kasliwal/Atriveo/issues/37)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Persist payloads and metadata offline with atomic updates, attachment lifecycle, schema versioning and bounded resource use.

### Background and motivation
Supports the Atriveo PRD and M04 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Persist payloads and metadata offline with atomic updates, attachment lifecycle, schema versioning and bounded resource use.

### Scope
Deliver the outcome above and document limitations. Parent: [E04 · #5](https://github.com/atishay-kasliwal/Atriveo/issues/5).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Persist payloads and metadata offline with atomic updates, attachment lifecycle, schema versioning and bounded resource use.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32), [M02-04 · #31](https://github.com/atishay-kasliwal/Atriveo/issues/31), [M03-03 · #35](https://github.com/atishay-kasliwal/Atriveo/issues/35) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M04: Clipboard monitoring and storage; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Storage and visual-plan refinement

Proposed details for evaluation; existing approval gates remain in force. Follow the [flowcharts and change rule](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/flowchart.md).

- [ ] Treat database records and app-owned attachments as one logical dataset; define a recoverable commit/cleanup protocol so crashes cannot silently leave valid cards pointing at incomplete payloads.
- [ ] Evaluate SQLite for records/settings and app-managed files for large images/payloads after stack approval; preserve original clipboard representations.
- [ ] Test interrupted writes, quota failures, missing attachments, restart and recovery on both operating systems.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/storage-security.md).

- [ ] Publish immutable encrypted blobs before committing references; reconcile unreferenced/missing blobs, recheck privacy generation before commit and never expose phantom items on disk-full/denied writes.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## M04-03: [Implement duplicate detection policies (#38)](https://github.com/atishay-kasliwal/Atriveo/issues/38)

<!-- atriveo-planning-id: M04-03 -->

Planning ID: **[M04-03 · #38](https://github.com/atishay-kasliwal/Atriveo/issues/38)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Define exact versus normalized duplicates, category precedence, rich representations, timestamps and pin preservation; never silently collapse distinct meaningful payloads.

### Background and motivation
Supports the Atriveo PRD and M04 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Define exact versus normalized duplicates, category precedence, rich representations, timestamps and pin preservation; never silently collapse distinct meaningful payloads.

### Scope
Deliver the outcome above and document limitations. Parent: [E04 · #5](https://github.com/atishay-kasliwal/Atriveo/issues/5).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Define exact versus normalized duplicates, category precedence, rich representations, timestamps and pin preservation; never silently collapse distinct meaningful payloads.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32), [M04-02 · #37](https://github.com/atishay-kasliwal/Atriveo/issues/37) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M04: Clipboard monitoring and storage; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M04-04: [Implement retention, expiration and configurable limits (#39)](https://github.com/atishay-kasliwal/Atriveo/issues/39)

<!-- atriveo-planning-id: M04-04 -->

Planning ID: **[M04-04 · #39](https://github.com/atishay-kasliwal/Atriveo/issues/39)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Expose time/item/byte limits and oversized-item rules; define pin/collection exceptions, storage accounting and deletion of derived artifacts.

### Background and motivation
Supports the Atriveo PRD and M04 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Expose time/item/byte limits and oversized-item rules; define pin/collection exceptions, storage accounting and deletion of derived artifacts.

### Scope
Deliver the outcome above and document limitations. Parent: [E04 · #5](https://github.com/atishay-kasliwal/Atriveo/issues/5).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Expose time/item/byte limits and oversized-item rules; define pin/collection exceptions, storage accounting and deletion of derived artifacts.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32), [M04-02 · #37](https://github.com/atishay-kasliwal/Atriveo/issues/37) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M04: Clipboard monitoring and storage; priority: high; labels: privacy, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Storage and visual-plan refinement

Proposed details for evaluation; existing approval gates remain in force. Follow the [flowcharts and change rule](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/flowchart.md).

- [ ] Account for records, attachments and derived caches when enforcing storage budgets; state whether permanent collections and pins have separate quotas.
- [ ] Expiration removes owned attachments, thumbnails, OCR and search entries without deleting external originals or accidentally removing permanent saved content.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/storage-security.md).

- [ ] Review age/item/byte defaults and explicit pin/permanent versus favorite semantics; when protected data fills quota pause new persistence rather than silently delete it.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


### Readiness refinement

[Readiness report](https://github.com/atishay-kasliwal/Atriveo/blob/docs/32-development-readiness/docs/planning/readiness-review.md). Architecture direction and Apache-2.0 are owner accepted; development and PR merge approvals remain separate.

- [ ] Review proposed 30-day/10,000 ordinary-item/1-GiB dataset defaults before persistence; protected permanent content at quota pauses new persistence, favorites alone do not exempt expiry.

Existing native dependencies remain unchanged. No native/application benchmark or independent audit is claimed. Keep this issue open until its complete acceptance evidence is satisfied.


## E05: [[Epic] M05: Content classification and categories (#6)](https://github.com/atishay-kasliwal/Atriveo/issues/6)

<!-- atriveo-planning-id: E05 -->

Planning ID: **[E05 · #6](https://github.com/atishay-kasliwal/Atriveo/issues/6)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Coordinate content classification and categories and review the linked child outcomes.

### Background and motivation
Supports the Atriveo PRD and M05 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Coordinate content classification and categories and review the linked child outcomes.

### Scope
Deliver the outcome above and document limitations. Parent: none (epic).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] All required M05 children are verified or explicitly deferred with approval.
- [ ] Dependencies and gate evidence are recorded; no scope is silently promoted into v1.

### Dependencies
[E04 · #5](https://github.com/atishay-kasliwal/Atriveo/issues/5) See roadmap for milestone-level gates. Epic children: [M05-01 · #40](https://github.com/atishay-kasliwal/Atriveo/issues/40), [M05-02 · #41](https://github.com/atishay-kasliwal/Atriveo/issues/41), [M05-03 · #42](https://github.com/atishay-kasliwal/Atriveo/issues/42), [M05-04 · #43](https://github.com/atishay-kasliwal/Atriveo/issues/43), [M05-05 · #44](https://github.com/atishay-kasliwal/Atriveo/issues/44), [M05-06 · #45](https://github.com/atishay-kasliwal/Atriveo/issues/45), [M05-07 · #46](https://github.com/atishay-kasliwal/Atriveo/issues/46), [M05-08 · #47](https://github.com/atishay-kasliwal/Atriveo/issues/47), [M05-09 · #48](https://github.com/atishay-kasliwal/Atriveo/issues/48).

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M05: Content classification and categories; priority: high; labels: epic, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M05-01: [Implement classification and manual correction (#40)](https://github.com/atishay-kasliwal/Atriveo/issues/40)

<!-- atriveo-planning-id: M05-01 -->

Planning ID: **[M05-01 · #40](https://github.com/atishay-kasliwal/Atriveo/issues/40)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Classify text/code/links/images/colors/files deterministically where possible; preserve original representations, confidence and correction without destructive conversion.

### Background and motivation
Supports the Atriveo PRD and M05 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Classify text/code/links/images/colors/files deterministically where possible; preserve original representations, confidence and correction without destructive conversion.

### Scope
Deliver the outcome above and document limitations. Parent: [E05 · #6](https://github.com/atishay-kasliwal/Atriveo/issues/6).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Classify text/code/links/images/colors/files deterministically where possible; preserve original representations, confidence and correction without destructive conversion.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32), [M04-01 · #36](https://github.com/atishay-kasliwal/Atriveo/issues/36), [M04-02 · #37](https://github.com/atishay-kasliwal/Atriveo/issues/37) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M05: Content classification and categories; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M05-02: [Implement text capture and reusable editing (#41)](https://github.com/atishay-kasliwal/Atriveo/issues/41)

<!-- atriveo-planning-id: M05-02 -->

Planning ID: **[M05-02 · #41](https://github.com/atishay-kasliwal/Atriveo/issues/41)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Support plain/rich text previews, editing, formatting removal and recopy; sanitize rich rendering without executing active content.

### Background and motivation
Supports the Atriveo PRD and M05 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Support plain/rich text previews, editing, formatting removal and recopy; sanitize rich rendering without executing active content.

### Scope
Deliver the outcome above and document limitations. Parent: [E05 · #6](https://github.com/atishay-kasliwal/Atriveo/issues/6).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Support plain/rich text previews, editing, formatting removal and recopy; sanitize rich rendering without executing active content.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M05: Content classification and categories; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M05-03: [Implement code detection and developer content tools (#42)](https://github.com/atishay-kasliwal/Atriveo/issues/42)

<!-- atriveo-planning-id: M05-03 -->

Planning ID: **[M05-03 · #42](https://github.com/atishay-kasliwal/Atriveo/issues/42)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Provide language detection, syntax highlighting, previews, formatting and JSON validation with errors; never execute copied code; route suspected secrets through privacy policy.

### Background and motivation
Supports the Atriveo PRD and M05 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Provide language detection, syntax highlighting, previews, formatting and JSON validation with errors; never execute copied code; route suspected secrets through privacy policy.

### Scope
Deliver the outcome above and document limitations. Parent: [E05 · #6](https://github.com/atishay-kasliwal/Atriveo/issues/6).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Provide language detection, syntax highlighting, previews, formatting and JSON validation with errors; never execute copied code; route suspected secrets through privacy policy.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M05: Content classification and categories; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M05-04: [Implement links, bookmarks and optional metadata (#43)](https://github.com/atishay-kasliwal/Atriveo/issues/43)

<!-- atriveo-planning-id: M05-04 -->

Planning ID: **[M05-04 · #43](https://github.com/atishay-kasliwal/Atriveo/issues/43)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Recognize URLs, titles, domains, grouping, bookmarks and duplicate handling; optional metadata defaults off; tracking cleanup preserves original and previews changes.

### Background and motivation
Supports the Atriveo PRD and M05 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Recognize URLs, titles, domains, grouping, bookmarks and duplicate handling; optional metadata defaults off; tracking cleanup preserves original and previews changes.

### Scope
Deliver the outcome above and document limitations. Parent: [E05 · #6](https://github.com/atishay-kasliwal/Atriveo/issues/6).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Recognize URLs, titles, domains, grouping, bookmarks and duplicate handling; optional metadata defaults off; tracking cleanup preserves original and previews changes.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M05: Content classification and categories; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M05-05: [Implement images, screenshots and local OCR (#44)](https://github.com/atishay-kasliwal/Atriveo/issues/44)

<!-- atriveo-planning-id: M05-05 -->

Planning ID: **[M05-05 · #44](https://github.com/atishay-kasliwal/Atriveo/issues/44)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Preserve original bytes, provide thumbnails/full-resolution/copy/save; OCR runs locally and extracted text follows parent retention and exclusions.

### Background and motivation
Supports the Atriveo PRD and M05 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Preserve original bytes, provide thumbnails/full-resolution/copy/save; OCR runs locally and extracted text follows parent retention and exclusions.

### Scope
Deliver the outcome above and document limitations. Parent: [E05 · #6](https://github.com/atishay-kasliwal/Atriveo/issues/6).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Preserve original bytes, provide thumbnails/full-resolution/copy/save; OCR runs locally and extracted text follows parent retention and exclusions.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M05: Content classification and categories; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M05-06: [Implement colors, conversions and saved palettes (#45)](https://github.com/atishay-kasliwal/Atriveo/issues/45)

<!-- atriveo-planning-id: M05-06 -->

Planning ID: **[M05-06 · #45](https://github.com/atishay-kasliwal/Atriveo/issues/45)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Recognize HEX/RGB/HSL, preview/convert/save palettes; evaluate other formats, gamut handling and precision without implying identical color spaces.

### Background and motivation
Supports the Atriveo PRD and M05 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Recognize HEX/RGB/HSL, preview/convert/save palettes; evaluate other formats, gamut handling and precision without implying identical color spaces.

### Scope
Deliver the outcome above and document limitations. Parent: [E05 · #6](https://github.com/atishay-kasliwal/Atriveo/issues/6).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Recognize HEX/RGB/HSL, preview/convert/save palettes; evaluate other formats, gamut handling and precision without implying identical color spaces.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M05: Content classification and categories; priority: medium; labels: feature, priority: medium.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M05-07: [Implement file references and unavailable-file states (#46)](https://github.com/atishay-kasliwal/Atriveo/issues/46)

<!-- atriveo-planning-id: M05-07 -->

Planning ID: **[M05-07 · #46](https://github.com/atishay-kasliwal/Atriveo/issues/46)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Display names/types/sizes/previews for single and grouped references; handle moved/deleted/inaccessible files; no execution or implicit file copying.

### Background and motivation
Supports the Atriveo PRD and M05 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Display names/types/sizes/previews for single and grouped references; handle moved/deleted/inaccessible files; no execution or implicit file copying.

### Scope
Deliver the outcome above and document limitations. Parent: [E05 · #6](https://github.com/atishay-kasliwal/Atriveo/issues/6).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Display names/types/sizes/previews for single and grouped references; handle moved/deleted/inaccessible files; no execution or implicit file copying.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M05: Content classification and categories; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M05-08: [Evaluate optional managed copies of referenced files (#47)](https://github.com/atishay-kasliwal/Atriveo/issues/47)

<!-- atriveo-planning-id: M05-08 -->

Planning ID: **[M05-08 · #47](https://github.com/atishay-kasliwal/Atriveo/issues/47)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Compare reference-only versus opt-in preserved copies, quotas, consent, access rights and cleanup; approve policy before implementation.

### Background and motivation
Supports the Atriveo PRD and M05 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Compare reference-only versus opt-in preserved copies, quotas, consent, access rights and cleanup; approve policy before implementation.

### Scope
Deliver the outcome above and document limitations. Parent: [E05 · #6](https://github.com/atishay-kasliwal/Atriveo/issues/6).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Compare reference-only versus opt-in preserved copies, quotas, consent, access rights and cleanup; approve policy before implementation.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M05: Content classification and categories; priority: medium; labels: research, priority: medium.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M05-09: [Implement permanent snippets and collections (#48)](https://github.com/atishay-kasliwal/Atriveo/issues/48)

<!-- atriveo-planning-id: M05-09 -->

Planning ID: **[M05-09 · #48](https://github.com/atishay-kasliwal/Atriveo/issues/48)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Save templates, commands, prompts, addresses and responses; support named collections and explicit permanence separate from expiring history.

### Background and motivation
Supports the Atriveo PRD and M05 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Save templates, commands, prompts, addresses and responses; support named collections and explicit permanence separate from expiring history.

### Scope
Deliver the outcome above and document limitations. Parent: [E05 · #6](https://github.com/atishay-kasliwal/Atriveo/issues/6).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Save templates, commands, prompts, addresses and responses; support named collections and explicit permanence separate from expiring history.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M05: Content classification and categories; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## E06: [[Epic] M06: Customizable workspace (#7)](https://github.com/atishay-kasliwal/Atriveo/issues/7)

<!-- atriveo-planning-id: E06 -->

Planning ID: **[E06 · #7](https://github.com/atishay-kasliwal/Atriveo/issues/7)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Coordinate customizable workspace and review the linked child outcomes.

### Background and motivation
Supports the Atriveo PRD and M06 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Coordinate customizable workspace and review the linked child outcomes.

### Scope
Deliver the outcome above and document limitations. Parent: none (epic).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] All required M06 children are verified or explicitly deferred with approval.
- [ ] Dependencies and gate evidence are recorded; no scope is silently promoted into v1.

### Dependencies
[E05 · #6](https://github.com/atishay-kasliwal/Atriveo/issues/6) See roadmap for milestone-level gates. Epic children: [M06-01 · #49](https://github.com/atishay-kasliwal/Atriveo/issues/49), [M06-02 · #50](https://github.com/atishay-kasliwal/Atriveo/issues/50), [M06-03 · #51](https://github.com/atishay-kasliwal/Atriveo/issues/51), [M06-04 · #52](https://github.com/atishay-kasliwal/Atriveo/issues/52).

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M06: Customizable workspace; priority: high; labels: epic, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M06-01: [Implement single-row workspace and minimized dock (#49)](https://github.com/atishay-kasliwal/Atriveo/issues/49)

<!-- atriveo-planning-id: M06-01 -->

Planning ID: **[M06-01 · #49](https://github.com/atishay-kasliwal/Atriveo/issues/49)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
One through seven functional v1 columns share one horizontal row; future eighth vault slot remains unavailable; every hidden category appears in persistent dock; restore/minimize instantly redistributes space.

### Background and motivation
Supports the Atriveo PRD and M06 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
One through seven functional v1 columns share one horizontal row; future eighth vault slot remains unavailable; every hidden category appears in persistent dock; restore/minimize instantly redistributes space.

### Scope
Deliver the outcome above and document limitations. Parent: [E06 · #7](https://github.com/atishay-kasliwal/Atriveo/issues/7).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] One through seven functional v1 columns share one horizontal row; future eighth vault slot remains unavailable; every hidden category appears in persistent dock; restore/minimize instantly redistributes space.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32), [M05-01 · #40](https://github.com/atishay-kasliwal/Atriveo/issues/40) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M06: Customizable workspace; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M06-02: [Implement column order, resizing and layout restoration (#50)](https://github.com/atishay-kasliwal/Atriveo/issues/50)

<!-- atriveo-planning-id: M06-02 -->

Planning ID: **[M06-02 · #50](https://github.com/atishay-kasliwal/Atriveo/issues/50)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Support reorder and accessible resize controls, per-column vertical scroll, persisted widths/order/visibility and safe restore after monitor or window changes.

### Background and motivation
Supports the Atriveo PRD and M06 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Support reorder and accessible resize controls, per-column vertical scroll, persisted widths/order/visibility and safe restore after monitor or window changes.

### Scope
Deliver the outcome above and document limitations. Parent: [E06 · #7](https://github.com/atishay-kasliwal/Atriveo/issues/7).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Support reorder and accessible resize controls, per-column vertical scroll, persisted widths/order/visibility and safe restore after monitor or window changes.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32), [M06-01 · #49](https://github.com/atishay-kasliwal/Atriveo/issues/49) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M06: Customizable workspace; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M06-03: [Implement narrow-window behavior and workspace presets (#51)](https://github.com/atishay-kasliwal/Atriveo/issues/51)

<!-- atriveo-planning-id: M06-03 -->

Planning ID: **[M06-03 · #51](https://github.com/atishay-kasliwal/Atriveo/issues/51)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Use approved horizontal scrolling/compact design without second row; save user configurations and presets without losing category access.

### Background and motivation
Supports the Atriveo PRD and M06 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Use approved horizontal scrolling/compact design without second row; save user configurations and presets without losing category access.

### Scope
Deliver the outcome above and document limitations. Parent: [E06 · #7](https://github.com/atishay-kasliwal/Atriveo/issues/7).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Use approved horizontal scrolling/compact design without second row; save user configurations and presets without losing category access.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32), [M06-02 · #50](https://github.com/atishay-kasliwal/Atriveo/issues/50) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M06: Customizable workspace; priority: medium; labels: feature, priority: medium.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M06-04: [Implement approved themes and content details (#52)](https://github.com/atishay-kasliwal/Atriveo/issues/52)

<!-- atriveo-planning-id: M06-04 -->

Planning ID: **[M06-04 · #52](https://github.com/atishay-kasliwal/Atriveo/issues/52)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Deliver light/dark/system appearance, settings/history surfaces and full previews consistent with approved designs.

### Background and motivation
Supports the Atriveo PRD and M06 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Deliver light/dark/system appearance, settings/history surfaces and full previews consistent with approved designs.

### Scope
Deliver the outcome above and document limitations. Parent: [E06 · #7](https://github.com/atishay-kasliwal/Atriveo/issues/7).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Deliver light/dark/system appearance, settings/history surfaces and full previews consistent with approved designs.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M06: Customizable workspace; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## E07: [[Epic] M07: Search and productivity tools (#8)](https://github.com/atishay-kasliwal/Atriveo/issues/8)

<!-- atriveo-planning-id: E07 -->

Planning ID: **[E07 · #8](https://github.com/atishay-kasliwal/Atriveo/issues/8)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Coordinate search and productivity tools and review the linked child outcomes.

### Background and motivation
Supports the Atriveo PRD and M07 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Coordinate search and productivity tools and review the linked child outcomes.

### Scope
Deliver the outcome above and document limitations. Parent: none (epic).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] All required M07 children are verified or explicitly deferred with approval.
- [ ] Dependencies and gate evidence are recorded; no scope is silently promoted into v1.

### Dependencies
[E04 · #5](https://github.com/atishay-kasliwal/Atriveo/issues/5), [E06 · #7](https://github.com/atishay-kasliwal/Atriveo/issues/7), [E09 · #10](https://github.com/atishay-kasliwal/Atriveo/issues/10) See roadmap for milestone-level gates. Epic children: [M07-01 · #53](https://github.com/atishay-kasliwal/Atriveo/issues/53), [M07-02 · #54](https://github.com/atishay-kasliwal/Atriveo/issues/54), [M07-03 · #55](https://github.com/atishay-kasliwal/Atriveo/issues/55), [M07-04 · #56](https://github.com/atishay-kasliwal/Atriveo/issues/56), [M07-05 · #57](https://github.com/atishay-kasliwal/Atriveo/issues/57), [M07-06 · #58](https://github.com/atishay-kasliwal/Atriveo/issues/58), [M07-07 · #59](https://github.com/atishay-kasliwal/Atriveo/issues/59).

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M07: Search and productivity tools; priority: high; labels: epic, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M07-01: [Implement universal and category search (#53)](https://github.com/atishay-kasliwal/Atriveo/issues/53)

<!-- atriveo-planning-id: M07-01 -->

Planning ID: **[M07-01 · #53](https://github.com/atishay-kasliwal/Atriveo/issues/53)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Search history, collections, category metadata and OCR with scope/filter controls; exclude vault content and return bounded, cancellable results.

### Background and motivation
Supports the Atriveo PRD and M07 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Search history, collections, category metadata and OCR with scope/filter controls; exclude vault content and return bounded, cancellable results.

### Scope
Deliver the outcome above and document limitations. Parent: [E07 · #8](https://github.com/atishay-kasliwal/Atriveo/issues/8).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Search history, collections, category metadata and OCR with scope/filter controls; exclude vault content and return bounded, cancellable results.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32), [M04-02 · #37](https://github.com/atishay-kasliwal/Atriveo/issues/37), [M05-01 · #40](https://github.com/atishay-kasliwal/Atriveo/issues/40) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M07: Search and productivity tools; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Storage and visual-plan refinement

Proposed details for evaluation; existing approval gates remain in force. Follow the [flowcharts and change rule](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/flowchart.md).

- [ ] Evaluate SQLite FTS5 for eligible local text and OCR; validate code/URL tokenization, multilingual matching, ranking and substring expectations before adopting it.
- [ ] Search indexes follow source exclusions/deletion and never index private-session content on disk or future vault content.


## M07-02: [Implement pinning, favorites and collection organization (#54)](https://github.com/atishay-kasliwal/Atriveo/issues/54)

<!-- atriveo-planning-id: M07-02 -->

Planning ID: **[M07-02 · #54](https://github.com/atishay-kasliwal/Atriveo/issues/54)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Define independent pin/favorite/permanent states; support moves and persistence with clear retention effects.

### Background and motivation
Supports the Atriveo PRD and M07 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Define independent pin/favorite/permanent states; support moves and persistence with clear retention effects.

### Scope
Deliver the outcome above and document limitations. Parent: [E07 · #8](https://github.com/atishay-kasliwal/Atriveo/issues/8).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Define independent pin/favorite/permanent states; support moves and persistence with clear retention effects.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M07: Search and productivity tools; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M07-03: [Implement copy, paste and sequential pasting (#55)](https://github.com/atishay-kasliwal/Atriveo/issues/55)

<!-- atriveo-planning-id: M07-03 -->

Planning ID: **[M07-03 · #55](https://github.com/atishay-kasliwal/Atriveo/issues/55)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Distinguish copy from direct paste, preserve focus, offer plain-text paste and queue order/cancel/advance; never silently paste into a different target.

### Background and motivation
Supports the Atriveo PRD and M07 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Distinguish copy from direct paste, preserve focus, offer plain-text paste and queue order/cancel/advance; never silently paste into a different target.

### Scope
Deliver the outcome above and document limitations. Parent: [E07 · #8](https://github.com/atishay-kasliwal/Atriveo/issues/8).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Distinguish copy from direct paste, preserve focus, offer plain-text paste and queue order/cancel/advance; never silently paste into a different target.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32), [M09-01 · #65](https://github.com/atishay-kasliwal/Atriveo/issues/65), [M09-02 · #66](https://github.com/atishay-kasliwal/Atriveo/issues/66) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M07: Search and productivity tools; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M07-04: [Implement global shortcuts and keyboard navigation (#56)](https://github.com/atishay-kasliwal/Atriveo/issues/56)

<!-- atriveo-planning-id: M07-04 -->

Planning ID: **[M07-04 · #56](https://github.com/atishay-kasliwal/Atriveo/issues/56)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Provide remappable summon/search/paste/pause and category/item navigation; detect conflicts and preserve accessibility without mandatory elevated rights.

### Background and motivation
Supports the Atriveo PRD and M07 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Provide remappable summon/search/paste/pause and category/item navigation; detect conflicts and preserve accessibility without mandatory elevated rights.

### Scope
Deliver the outcome above and document limitations. Parent: [E07 · #8](https://github.com/atishay-kasliwal/Atriveo/issues/8).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Provide remappable summon/search/paste/pause and category/item navigation; detect conflicts and preserve accessibility without mandatory elevated rights.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M07: Search and productivity tools; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M07-05: [Implement drag and drop and context menus (#57)](https://github.com/atishay-kasliwal/Atriveo/issues/57)

<!-- atriveo-planning-id: M07-05 -->

Planning ID: **[M07-05 · #57](https://github.com/atishay-kasliwal/Atriveo/issues/57)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Support safe import/export gestures and category-appropriate actions with equivalent keyboard commands; reject unsupported payloads cleanly.

### Background and motivation
Supports the Atriveo PRD and M07 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Support safe import/export gestures and category-appropriate actions with equivalent keyboard commands; reject unsupported payloads cleanly.

### Scope
Deliver the outcome above and document limitations. Parent: [E07 · #8](https://github.com/atishay-kasliwal/Atriveo/issues/8).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Support safe import/export gestures and category-appropriate actions with equivalent keyboard commands; reject unsupported payloads cleanly.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M07: Search and productivity tools; priority: medium; labels: feature, priority: medium.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M07-06: [Implement bulk selection, deletion, undo and recovery (#58)](https://github.com/atishay-kasliwal/Atriveo/issues/58)

<!-- atriveo-planning-id: M07-06 -->

Planning ID: **[M07-06 · #58](https://github.com/atishay-kasliwal/Atriveo/issues/58)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Provide selection, count-aware deletion and bounded recovery; permanent privacy erasure bypasses undo and states consequences clearly.

### Background and motivation
Supports the Atriveo PRD and M07 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Provide selection, count-aware deletion and bounded recovery; permanent privacy erasure bypasses undo and states consequences clearly.

### Scope
Deliver the outcome above and document limitations. Parent: [E07 · #8](https://github.com/atishay-kasliwal/Atriveo/issues/8).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Provide selection, count-aware deletion and bounded recovery; permanent privacy erasure bypasses undo and states consequences clearly.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M07: Search and productivity tools; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M07-07: [Implement import/export, backup and restoration (#59)](https://github.com/atishay-kasliwal/Atriveo/issues/59)

<!-- atriveo-planning-id: M07-07 -->

Planning ID: **[M07-07 · #59](https://github.com/atishay-kasliwal/Atriveo/issues/59)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Provide versioned validated formats, collision policy and selective scopes; warn about sensitive plaintext exports and reject malicious archives; vault excluded.

### Background and motivation
Supports the Atriveo PRD and M07 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Provide versioned validated formats, collision policy and selective scopes; warn about sensitive plaintext exports and reject malicious archives; vault excluded.

### Scope
Deliver the outcome above and document limitations. Parent: [E07 · #8](https://github.com/atishay-kasliwal/Atriveo/issues/8).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Provide versioned validated formats, collision policy and selective scopes; warn about sensitive plaintext exports and reject malicious archives; vault excluded.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M07: Search and productivity tools; priority: high; labels: feature, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Storage and visual-plan refinement

Proposed details for evaluation; existing approval gates remain in force. Follow the [flowcharts and change rule](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/flowchart.md).

- [ ] Back up and restore a consistent set of database records, referenced app-owned attachments and settings; a database-only snapshot is not a complete backup.
- [ ] Validate version, checksums, interrupted backup/restore, missing attachments and restored quotas using synthetic fixtures; keep future vault backups separate.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/storage-security.md).

- [ ] Capture a supported encrypted database snapshot plus a leased immutable blob manifest; never copy a live .db alone.
- [ ] Review independently passphrase-protected portable backups, authenticated bounded imports and crash-safe staged restore; exclude private session and future vault; confirm destructive replacement.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## E08: [[Epic] M08: Privacy and security controls (#9)](https://github.com/atishay-kasliwal/Atriveo/issues/9)

<!-- atriveo-planning-id: E08 -->

Planning ID: **[E08 · #9](https://github.com/atishay-kasliwal/Atriveo/issues/9)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Coordinate privacy and security controls and review the linked child outcomes.

### Background and motivation
Supports the Atriveo PRD and M08 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Coordinate privacy and security controls and review the linked child outcomes.

### Scope
Deliver the outcome above and document limitations. Parent: none (epic).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] All required M08 children are verified or explicitly deferred with approval.
- [ ] Dependencies and gate evidence are recorded; no scope is silently promoted into v1.

### Dependencies
[E02 · #3](https://github.com/atishay-kasliwal/Atriveo/issues/3), [E03 · #4](https://github.com/atishay-kasliwal/Atriveo/issues/4) See roadmap for milestone-level gates. Epic children: [M08-01 · #60](https://github.com/atishay-kasliwal/Atriveo/issues/60), [M08-02 · #61](https://github.com/atishay-kasliwal/Atriveo/issues/61), [M08-03 · #62](https://github.com/atishay-kasliwal/Atriveo/issues/62), [M08-04 · #63](https://github.com/atishay-kasliwal/Atriveo/issues/63), [M08-05 · #64](https://github.com/atishay-kasliwal/Atriveo/issues/64).

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M08: Privacy and security controls; priority: high; labels: epic, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M08-01: [Implement pre-storage secret signals and sensitive-content safeguards (#60)](https://github.com/atishay-kasliwal/Atriveo/issues/60)

<!-- atriveo-planning-id: M08-01 -->

Planning ID: **[M08-01 · #60](https://github.com/atishay-kasliwal/Atriveo/issues/60)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Honor OS concealed/transient signals where available, password-manager exclusions and configurable heuristics; discard recognized secrets before DB, OCR, indexes, logs or thumbnails; document unavoidable false negatives.

### Background and motivation
Supports the Atriveo PRD and M08 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Honor OS concealed/transient signals where available, password-manager exclusions and configurable heuristics; discard recognized secrets before DB, OCR, indexes, logs or thumbnails; document unavoidable false negatives.

### Scope
Deliver the outcome above and document limitations. Parent: [E08 · #9](https://github.com/atishay-kasliwal/Atriveo/issues/9).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Honor OS concealed/transient signals where available, password-manager exclusions and configurable heuristics; discard recognized secrets before DB, OCR, indexes, logs or thumbnails; document unavoidable false negatives.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M08: Privacy and security controls; priority: critical; labels: security, privacy, priority: critical.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/threat-model.md).

- [ ] Apply supported secret markers and heuristic screening before every persistence/derived path; scan all generated artifacts using synthetic markers and document unavoidable false negatives.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## M08-02: [Implement application exclusions, pause and private sessions (#61)](https://github.com/atishay-kasliwal/Atriveo/issues/61)

<!-- atriveo-planning-id: M08-02 -->

Planning ID: **[M08-02 · #61](https://github.com/atishay-kasliwal/Atriveo/issues/61)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Expose persistent exclusion controls and visible pause/private states; private-session content remains transient and is cleared on exit/crash policy; document source-attribution races.

### Background and motivation
Supports the Atriveo PRD and M08 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Expose persistent exclusion controls and visible pause/private states; private-session content remains transient and is cleared on exit/crash policy; document source-attribution races.

### Scope
Deliver the outcome above and document limitations. Parent: [E08 · #9](https://github.com/atishay-kasliwal/Atriveo/issues/9).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Expose persistent exclusion controls and visible pause/private states; private-session content remains transient and is cleared on exit/crash policy; document source-attribution races.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M08: Privacy and security controls; priority: high; labels: privacy, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Storage and visual-plan refinement

Proposed details for evaluation; existing approval gates remain in force. Follow the [flowcharts and change rule](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/flowchart.md).

- [ ] Private-session payloads remain transient and must not be written to application databases, attachments, indexes, thumbnails, caches, diagnostic logs or recovery queues.
- [ ] Specify session-end/crash cleanup, exclusions and observable state; document OS swap/crash-dump exposure and avoid claims of guaranteed physical memory erasure.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/system-design.md).

- [ ] Use privacy generations and writer barriers for pause/private/lock transitions; memory-only private content never joins disk dedup, undo, OCR cache, backup or export.
- [ ] Review restrictive unknown-source behavior when exclusions are active; foreground application is not authoritative clipboard producer identity.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## M08-03: [Implement local data deletion and privacy-safe diagnostics (#62)](https://github.com/atishay-kasliwal/Atriveo/issues/62)

<!-- atriveo-planning-id: M08-03 -->

Planning ID: **[M08-03 · #62](https://github.com/atishay-kasliwal/Atriveo/issues/62)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Delete history, attachments, OCR, indexes, caches and recovery data; describe SSD/backup limits; diagnostics exclude payloads, URLs, filenames, queries and secrets.

### Background and motivation
Supports the Atriveo PRD and M08 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Delete history, attachments, OCR, indexes, caches and recovery data; describe SSD/backup limits; diagnostics exclude payloads, URLs, filenames, queries and secrets.

### Scope
Deliver the outcome above and document limitations. Parent: [E08 · #9](https://github.com/atishay-kasliwal/Atriveo/issues/9).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Delete history, attachments, OCR, indexes, caches and recovery data; describe SSD/backup limits; diagnostics exclude payloads, URLs, filenames, queries and secrets.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M08: Privacy and security controls; priority: high; labels: privacy, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Storage and visual-plan refinement

Proposed details for evaluation; existing approval gates remain in force. Follow the [flowcharts and change rule](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/flowchart.md).

- [ ] Privacy purge removes selected records and related app-owned attachments, OCR, thumbnails, indexes, recovery entries and caches; it bypasses ordinary undo.
- [ ] Deleting a reference never deletes the user-owned original file. Explain residual exported copies, OS backups and SSD erasure limits; validate with synthetic content.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/storage-security.md).

- [ ] Privacy purge bypasses undo, cancels stale jobs/exports and removes records plus derivatives/owned blobs; resume interrupted purge before capture.
- [ ] Full deletion targets only the selected app dataset and key material; state OS backup/clipboard/export and SSD erasure limits, and never delete original referenced files.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## M08-04: [Enforce offline operation and external-processing consent (#63)](https://github.com/atishay-kasliwal/Atriveo/issues/63)

<!-- atriveo-planning-id: M08-04 -->

Planning ID: **[M08-04 · #63](https://github.com/atishay-kasliwal/Atriveo/issues/63)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Core works disconnected; no accounts/cloud/AI requirement; metadata off by default; consent describes recipients and selected content; network allowlists and revocation are testable.

### Background and motivation
Supports the Atriveo PRD and M08 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Core works disconnected; no accounts/cloud/AI requirement; metadata off by default; consent describes recipients and selected content; network allowlists and revocation are testable.

### Scope
Deliver the outcome above and document limitations. Parent: [E08 · #9](https://github.com/atishay-kasliwal/Atriveo/issues/9).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Core works disconnected; no accounts/cloud/AI requirement; metadata off by default; consent describes recipients and selected content; network allowlists and revocation are testable.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M08: Privacy and security controls; priority: critical; labels: privacy, priority: critical.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/threat-model.md).

- [ ] Keep core UI/assets/OCR offline and optional metadata off; explicitly consent to requests, bound redirects/responses and enforce destination/address policy with DNS-rebinding consideration.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## M08-05: [Prepare responsible vulnerability disclosure process (#64)](https://github.com/atishay-kasliwal/Atriveo/issues/64)

<!-- atriveo-planning-id: M08-05 -->

Planning ID: **[M08-05 · #64](https://github.com/atishay-kasliwal/Atriveo/issues/64)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Publish SECURITY.md with supported versions, private contact/reporting route, triage ownership and response targets; verify contact before publication.

### Background and motivation
Supports the Atriveo PRD and M08 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Publish SECURITY.md with supported versions, private contact/reporting route, triage ownership and response targets; verify contact before publication.

### Scope
Deliver the outcome above and document limitations. Parent: [E08 · #9](https://github.com/atishay-kasliwal/Atriveo/issues/9).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Publish SECURITY.md with supported versions, private contact/reporting route, triage ownership and response targets; verify contact before publication.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M08: Privacy and security controls; priority: high; labels: security, privacy, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## E09: [[Epic] M09: Platform integration (#10)](https://github.com/atishay-kasliwal/Atriveo/issues/10)

<!-- atriveo-planning-id: E09 -->

Planning ID: **[E09 · #10](https://github.com/atishay-kasliwal/Atriveo/issues/10)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Coordinate platform integration and review the linked child outcomes.

### Background and motivation
Supports the Atriveo PRD and M09 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Coordinate platform integration and review the linked child outcomes.

### Scope
Deliver the outcome above and document limitations. Parent: none (epic).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] All required M09 children are verified or explicitly deferred with approval.
- [ ] Dependencies and gate evidence are recorded; no scope is silently promoted into v1.

### Dependencies
[E02 · #3](https://github.com/atishay-kasliwal/Atriveo/issues/3), [E03 · #4](https://github.com/atishay-kasliwal/Atriveo/issues/4) See roadmap for milestone-level gates. Epic children: [M09-01 · #65](https://github.com/atishay-kasliwal/Atriveo/issues/65), [M09-02 · #66](https://github.com/atishay-kasliwal/Atriveo/issues/66), [M09-03 · #67](https://github.com/atishay-kasliwal/Atriveo/issues/67), [M09-04 · #68](https://github.com/atishay-kasliwal/Atriveo/issues/68), [M09-05 · #69](https://github.com/atishay-kasliwal/Atriveo/issues/69).

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M09: Platform integration; priority: high; labels: epic, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M09-01: [Validate macOS clipboard and integration compatibility (#65)](https://github.com/atishay-kasliwal/Atriveo/issues/65)

<!-- atriveo-planning-id: M09-01 -->

Planning ID: **[M09-01 · #65](https://github.com/atishay-kasliwal/Atriveo/issues/65)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Independently investigate pasteboard types, change observation, file references/bookmarks, permissions, Accessibility direct paste, shortcuts, startup, notifications, menu bar and secure storage.

### Background and motivation
Supports the Atriveo PRD and M09 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Independently investigate pasteboard types, change observation, file references/bookmarks, permissions, Accessibility direct paste, shortcuts, startup, notifications, menu bar and secure storage.

### Scope
Deliver the outcome above and document limitations. Parent: [E09 · #10](https://github.com/atishay-kasliwal/Atriveo/issues/10).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Independently investigate pasteboard types, change observation, file references/bookmarks, permissions, Accessibility direct paste, shortcuts, startup, notifications, menu bar and secure storage.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M00-02 · #18](https://github.com/atishay-kasliwal/Atriveo/issues/18), [M01-06 · #27](https://github.com/atishay-kasliwal/Atriveo/issues/27). See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M09: Platform integration; priority: high; labels: macOS, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


**Research exception:** This is technology-neutral platform feasibility research in M02, before stack selection and development readiness. Its M09 milestone groups platform delivery; it does not defer necessary research until implementation.

### Tinted-glass material revision

Owner requested a warmer premium/cozy Apple-like finish. [Material direction](https://github.com/atishay-kasliwal/Atriveo/blob/docs/22-copy-haste-ui-research/docs/design/material-direction.md), in existing PR #106.

- [ ] Evaluate macOS materials through the approved stack after final design approval, including accessibility settings, active/inactive appearance and rendering cost.
- [ ] Do not add desktop capture or screen-recording permission to fake glass; retain an opaque fallback.

Selected visual design, stack and architecture directions are owner approved; native material implementation and application development remain behind readiness.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/platform-compatibility.md).

- [ ] Record macOS build/SDK/CPU evidence for pasteboard accessBehavior availability/denial, stable rich/image/file snapshots, source limitations, Accessibility paste and Keychain lock/update identity.
- [ ] Prove native decoder restrictions, polling/power behavior, VoiceOver/opaque fallback and offline clean-machine installation before claiming supported versions/architectures.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


### Readiness refinement

[Readiness report](https://github.com/atishay-kasliwal/Atriveo/blob/docs/32-development-readiness/docs/planning/readiness-review.md). Architecture direction and Apache-2.0 are owner accepted; development and PR merge approvals remain separate.

- [ ] Record successful local compile-only API signature check and SDK macOS 15.4 availability guard; this does not satisfy runtime format/permission/power/Keychain evidence.

Existing native dependencies remain unchanged. No native/application benchmark or independent audit is claimed. Keep this issue open until its complete acceptance evidence is satisfied.


## M09-02: [Validate Windows clipboard and integration compatibility (#66)](https://github.com/atishay-kasliwal/Atriveo/issues/66)

<!-- atriveo-planning-id: M09-02 -->

Planning ID: **[M09-02 · #66](https://github.com/atishay-kasliwal/Atriveo/issues/66)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Independently investigate formats, delayed rendering, clipboard locks/events, file lists, integrity boundaries, global hotkeys, startup, notifications, tray and secure storage.

### Background and motivation
Supports the Atriveo PRD and M09 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Independently investigate formats, delayed rendering, clipboard locks/events, file lists, integrity boundaries, global hotkeys, startup, notifications, tray and secure storage.

### Scope
Deliver the outcome above and document limitations. Parent: [E09 · #10](https://github.com/atishay-kasliwal/Atriveo/issues/10).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Independently investigate formats, delayed rendering, clipboard locks/events, file lists, integrity boundaries, global hotkeys, startup, notifications, tray and secure storage.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M00-02 · #18](https://github.com/atishay-kasliwal/Atriveo/issues/18), [M01-06 · #27](https://github.com/atishay-kasliwal/Atriveo/issues/27). See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M09: Platform integration; priority: high; labels: Windows, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


**Research exception:** This is technology-neutral platform feasibility research in M02, before stack selection and development readiness. Its M09 milestone groups platform delivery; it does not defer necessary research until implementation.

### Tinted-glass material revision

Owner requested a warmer premium/cozy Apple-like finish. [Material direction](https://github.com/atishay-kasliwal/Atriveo/blob/docs/22-copy-haste-ui-research/docs/design/material-direction.md), in existing PR #106.

- [ ] Evaluate supported Windows materials separately, including system transparency/high-contrast/power behavior and an opaque fallback.
- [ ] Do not promise identical Apple material behavior or use app desktop capture to emulate it; keep performance/privacy requirements intact.

Selected visual design, stack and architecture directions are owner approved; native material implementation and application development remain behind readiness.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/platform-compatibility.md).

- [ ] Record Windows build/CPU evidence for WM_CLIPBOARDUPDATE, stable sequence/format reads, secret/history/cloud markers, contention, file lists and SendInput integrity restrictions.
- [ ] Prove current-user DPAPI/ACL behavior, decoder restrictions, Narrator/high contrast and WebView2 offline installer strategy before claiming supported versions/architectures.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


### Readiness refinement

[Readiness report](https://github.com/atishay-kasliwal/Atriveo/blob/docs/32-development-readiness/docs/planning/readiness-review.md). Architecture direction and Apache-2.0 are owner accepted; development and PR merge approvals remain separate.

- [ ] Record no Windows execution evidence in this session; candidate Windows 11 x64 target and ARM64 path require native verification before public support promises.

Existing native dependencies remain unchanged. No native/application benchmark or independent audit is claimed. Keep this issue open until its complete acceptance evidence is satisfied.


## M09-03: [Implement macOS menu bar, startup and permission guidance (#67)](https://github.com/atishay-kasliwal/Atriveo/issues/67)

<!-- atriveo-planning-id: M09-03 -->

Planning ID: **[M09-03 · #67](https://github.com/atishay-kasliwal/Atriveo/issues/67)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Use approved platform findings; handle denied/revoked permissions and wake/sleep; startup opt-in is reversible.

### Background and motivation
Supports the Atriveo PRD and M09 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Use approved platform findings; handle denied/revoked permissions and wake/sleep; startup opt-in is reversible.

### Scope
Deliver the outcome above and document limitations. Parent: [E09 · #10](https://github.com/atishay-kasliwal/Atriveo/issues/10).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Use approved platform findings; handle denied/revoked permissions and wake/sleep; startup opt-in is reversible.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M09: Platform integration; priority: high; labels: macOS, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M09-04: [Implement Windows tray, startup and permission guidance (#68)](https://github.com/atishay-kasliwal/Atriveo/issues/68)

<!-- atriveo-planning-id: M09-04 -->

Planning ID: **[M09-04 · #68](https://github.com/atishay-kasliwal/Atriveo/issues/68)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Use approved findings; handle multiple monitors, DPI, elevation differences and session lock/wake; startup is reversible.

### Background and motivation
Supports the Atriveo PRD and M09 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Use approved findings; handle multiple monitors, DPI, elevation differences and session lock/wake; startup is reversible.

### Scope
Deliver the outcome above and document limitations. Parent: [E09 · #10](https://github.com/atishay-kasliwal/Atriveo/issues/10).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Use approved findings; handle multiple monitors, DPI, elevation differences and session lock/wake; startup is reversible.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M09: Platform integration; priority: high; labels: Windows, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M09-05: [Implement secure application update workflow (#69)](https://github.com/atishay-kasliwal/Atriveo/issues/69)

<!-- atriveo-planning-id: M09-05 -->

Planning ID: **[M09-05 · #69](https://github.com/atishay-kasliwal/Atriveo/issues/69)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Define signed update verification, explicit check policy, offline failure, rollback and data compatibility; never execute unverified updates.

### Background and motivation
Supports the Atriveo PRD and M09 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Define signed update verification, explicit check policy, offline failure, rollback and data compatibility; never execute unverified updates.

### Scope
Deliver the outcome above and document limitations. Parent: [E09 · #10](https://github.com/atishay-kasliwal/Atriveo/issues/10).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Define signed update verification, explicit check policy, offline failure, rollback and data compatibility; never execute unverified updates.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M09: Platform integration; priority: high; labels: distribution, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## E10: [[Epic] M10: Testing and performance (#11)](https://github.com/atishay-kasliwal/Atriveo/issues/11)

<!-- atriveo-planning-id: E10 -->

Planning ID: **[E10 · #11](https://github.com/atishay-kasliwal/Atriveo/issues/11)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Coordinate testing and performance and review the linked child outcomes.

### Background and motivation
Supports the Atriveo PRD and M10 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Coordinate testing and performance and review the linked child outcomes.

### Scope
Deliver the outcome above and document limitations. Parent: none (epic).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] All required M10 children are verified or explicitly deferred with approval.
- [ ] Dependencies and gate evidence are recorded; no scope is silently promoted into v1.

### Dependencies
[E04 · #5](https://github.com/atishay-kasliwal/Atriveo/issues/5), [E05 · #6](https://github.com/atishay-kasliwal/Atriveo/issues/6), [E06 · #7](https://github.com/atishay-kasliwal/Atriveo/issues/7), [E07 · #8](https://github.com/atishay-kasliwal/Atriveo/issues/8), [E08 · #9](https://github.com/atishay-kasliwal/Atriveo/issues/9), [E09 · #10](https://github.com/atishay-kasliwal/Atriveo/issues/10) See roadmap for milestone-level gates. Epic children: [M10-01 · #70](https://github.com/atishay-kasliwal/Atriveo/issues/70), [M10-02 · #71](https://github.com/atishay-kasliwal/Atriveo/issues/71), [M10-03 · #72](https://github.com/atishay-kasliwal/Atriveo/issues/72), [M10-04 · #73](https://github.com/atishay-kasliwal/Atriveo/issues/73), [M10-05 · #74](https://github.com/atishay-kasliwal/Atriveo/issues/74), [M10-06 · #75](https://github.com/atishay-kasliwal/Atriveo/issues/75), [M10-07 · #76](https://github.com/atishay-kasliwal/Atriveo/issues/76), [M10-08 · #77](https://github.com/atishay-kasliwal/Atriveo/issues/77), [M10-09 · #78](https://github.com/atishay-kasliwal/Atriveo/issues/78), [M10-10 · #79](https://github.com/atishay-kasliwal/Atriveo/issues/79).

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M10: Testing and performance; priority: high; labels: epic, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M10-01: [Define benchmark protocol and ratify performance budgets (#70)](https://github.com/atishay-kasliwal/Atriveo/issues/70)

<!-- atriveo-planning-id: M10-01 -->

Planning ID: **[M10-01 · #70](https://github.com/atishay-kasliwal/Atriveo/issues/70)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Propose cold start p95 <=1.5s, warm summon <=100ms, text capture <=100ms, search <=100ms at 100k items, idle CPU <=0.5% of one core, memory <=150MiB and installer <=60MiB; measure on named hardware per OS and approve achievable budgets.

### Background and motivation
Supports the Atriveo PRD and M10 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Propose cold start p95 <=1.5s, warm summon <=100ms, text capture <=100ms, search <=100ms at 100k items, idle CPU <=0.5% of one core, memory <=150MiB and installer <=60MiB; measure on named hardware per OS and approve achievable budgets.

### Scope
Deliver the outcome above and document limitations. Parent: [E10 · #11](https://github.com/atishay-kasliwal/Atriveo/issues/11).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Propose cold start p95 <=1.5s, warm summon <=100ms, text capture <=100ms, search <=100ms at 100k items, idle CPU <=0.5% of one core, memory <=150MiB and installer <=60MiB; measure on named hardware per OS and approve achievable budgets.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M00-02 · #18](https://github.com/atishay-kasliwal/Atriveo/issues/18), [M01-06 · #27](https://github.com/atishay-kasliwal/Atriveo/issues/27) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M10: Testing and performance; priority: high; labels: performance, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/verification-readiness.md).

- [ ] Ratify draft PRD budgets on named reference systems; measure whole process tree, runtime-inclusive installer, source/polling delay versus capture latency and painted search results.
- [ ] Record release profile, sample counts, cache/power state, p50/p95/p99, failures/skips, peak memory and realistic 10k/100k/1m payload mixes; no benchmark results exist yet.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


### Readiness refinement

[Readiness report](https://github.com/atishay-kasliwal/Atriveo/blob/docs/32-development-readiness/docs/planning/readiness-review.md). Architecture direction and Apache-2.0 are owner accepted; development and PR merge approvals remain separate.

- [ ] Use the benchmark protocol as future execution criteria; reference hardware and measured feasibility remain unratified, not a claimed performance pass.

Existing native dependencies remain unchanged. No native/application benchmark or independent audit is claimed. Keep this issue open until its complete acceptance evidence is satisfied.


## M10-02: [Build unit verification for content and policy logic (#71)](https://github.com/atishay-kasliwal/Atriveo/issues/71)

<!-- atriveo-planning-id: M10-02 -->

Planning ID: **[M10-02 · #71](https://github.com/atishay-kasliwal/Atriveo/issues/71)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Cover classification, duplicates, conversions, JSON errors, retention and exclusions with deterministic synthetic cases and malformed-input boundaries.

### Background and motivation
Supports the Atriveo PRD and M10 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Cover classification, duplicates, conversions, JSON errors, retention and exclusions with deterministic synthetic cases and malformed-input boundaries.

### Scope
Deliver the outcome above and document limitations. Parent: [E10 · #11](https://github.com/atishay-kasliwal/Atriveo/issues/11).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Cover classification, duplicates, conversions, JSON errors, retention and exclusions with deterministic synthetic cases and malformed-input boundaries.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M10: Testing and performance; priority: high; labels: testing, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/verification-readiness.md).

- [ ] Plan deterministic classification/dedup, URI, quota, revision/generation and retention policy unit fixtures; no native correctness claim from mocks alone.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## M10-03: [Build integration verification for capture and persistence (#72)](https://github.com/atishay-kasliwal/Atriveo/issues/72)

<!-- atriveo-planning-id: M10-03 -->

Planning ID: **[M10-03 · #72](https://github.com/atishay-kasliwal/Atriveo/issues/72)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Cover OS adapter contracts, queue ordering, self-copy loops, attachment/index cleanup, migration, permissions, locking and interrupted writes.

### Background and motivation
Supports the Atriveo PRD and M10 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Cover OS adapter contracts, queue ordering, self-copy loops, attachment/index cleanup, migration, permissions, locking and interrupted writes.

### Scope
Deliver the outcome above and document limitations. Parent: [E10 · #11](https://github.com/atishay-kasliwal/Atriveo/issues/11).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Cover OS adapter contracts, queue ordering, self-copy loops, attachment/index cleanup, migration, permissions, locking and interrupted writes.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M10: Testing and performance; priority: high; labels: testing, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/verification-readiness.md).

- [ ] Cover changing snapshots, privacy-before-write, rollback/missing/orphan blobs, stale OCR, key denial and copy-loop suppression with synthetic data.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## M10-04: [Build application workflow verification (#73)](https://github.com/atishay-kasliwal/Atriveo/issues/73)

<!-- atriveo-planning-id: M10-04 -->

Planning ID: **[M10-04 · #73](https://github.com/atishay-kasliwal/Atriveo/issues/73)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Cover workspace restoration, search, keyboard focus, pin/favorite/collections, sequential paste, undo and import/export across restarts.

### Background and motivation
Supports the Atriveo PRD and M10 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Cover workspace restoration, search, keyboard focus, pin/favorite/collections, sequential paste, undo and import/export across restarts.

### Scope
Deliver the outcome above and document limitations. Parent: [E10 · #11](https://github.com/atishay-kasliwal/Atriveo/issues/11).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Cover workspace restoration, search, keyboard focus, pin/favorite/collections, sequential paste, undo and import/export across restarts.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M10: Testing and performance; priority: high; labels: testing, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/verification-readiness.md).

- [ ] Cover first-run activation, full workspace/dock/layout, accessible navigation, search, edits/conflicts, denied paste, bulk cancel and restart on both platforms.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## M10-05: [Validate corruption and unexpected termination recovery (#74)](https://github.com/atishay-kasliwal/Atriveo/issues/74)

<!-- atriveo-planning-id: M10-05 -->

Planning ID: **[M10-05 · #74](https://github.com/atishay-kasliwal/Atriveo/issues/74)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Inject corrupt DB/attachments and kill during capture/migrate/export; ensure actionable recovery, no silent data loss and privacy-safe error reporting.

### Background and motivation
Supports the Atriveo PRD and M10 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Inject corrupt DB/attachments and kill during capture/migrate/export; ensure actionable recovery, no silent data loss and privacy-safe error reporting.

### Scope
Deliver the outcome above and document limitations. Parent: [E10 · #11](https://github.com/atishay-kasliwal/Atriveo/issues/11).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Inject corrupt DB/attachments and kill during capture/migrate/export; ensure actionable recovery, no silent data loss and privacy-safe error reporting.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M10: Testing and performance; priority: high; labels: testing, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/verification-readiness.md).

- [ ] Create the interruption-point matrix for staging/rename/SQL commit, purge, backup, restore activation, migration/rotation, corruption and disk-full; preserve prior or complete new state.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## M10-06: [Benchmark large histories and background battery impact (#75)](https://github.com/atishay-kasliwal/Atriveo/issues/75)

<!-- atriveo-planning-id: M10-06 -->

Planning ID: **[M10-06 · #75](https://github.com/atishay-kasliwal/Atriveo/issues/75)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Test 10k/100k/1m synthetic items and mixed large images/files; measure p50/p95 CPU/RSS/latency/startup/size; evaluate lazy loading, virtualization and bounded background work.

### Background and motivation
Supports the Atriveo PRD and M10 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Test 10k/100k/1m synthetic items and mixed large images/files; measure p50/p95 CPU/RSS/latency/startup/size; evaluate lazy loading, virtualization and bounded background work.

### Scope
Deliver the outcome above and document limitations. Parent: [E10 · #11](https://github.com/atishay-kasliwal/Atriveo/issues/11).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Test 10k/100k/1m synthetic items and mixed large images/files; measure p50/p95 CPU/RSS/latency/startup/size; evaluate lazy loading, virtualization and bounded background work.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32), [M10-01 · #70](https://github.com/atishay-kasliwal/Atriveo/issues/70) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M10: Testing and performance; priority: high; labels: performance, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/verification-readiness.md).

- [ ] Exercise bounded capture/worker queues, 10k/100k/1m histories, large images, sustained rapid copies and whole-process-tree idle/power; report dropped events and cancellation.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## M10-07: [Build security regression and hostile-payload validation (#76)](https://github.com/atishay-kasliwal/Atriveo/issues/76)

<!-- atriveo-planning-id: M10-07 -->

Planning ID: **[M10-07 · #76](https://github.com/atishay-kasliwal/Atriveo/issues/76)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Use synthetic credentials only; verify no sensitive writes/logs/network calls, injection-safe previews, safe URLs, zip traversal protection and exclusion behavior.

### Background and motivation
Supports the Atriveo PRD and M10 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Use synthetic credentials only; verify no sensitive writes/logs/network calls, injection-safe previews, safe URLs, zip traversal protection and exclusion behavior.

### Scope
Deliver the outcome above and document limitations. Parent: [E10 · #11](https://github.com/atishay-kasliwal/Atriveo/issues/11).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Use synthetic credentials only; verify no sensitive writes/logs/network calls, injection-safe previews, safe URLs, zip traversal protection and exclusion behavior.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M10: Testing and performance; priority: critical; labels: security, privacy, priority: critical.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/verification-readiness.md).

- [ ] Map T01–T15 to adversarial tests: hostile render/decoder inputs, forged commands, tampered streams/import paths, unknown source/key loss and scans for plaintext temp/index/backup artifacts.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## M10-08: [Validate accessibility and localization (#77)](https://github.com/atishay-kasliwal/Atriveo/issues/77)

<!-- atriveo-planning-id: M10-08 -->

Planning ID: **[M10-08 · #77](https://github.com/atishay-kasliwal/Atriveo/issues/77)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Manual VoiceOver/NVDA, keyboard-only, focus, contrast, zoom, reduced motion, long strings, RTL and supported locale checks on both OSes.

### Background and motivation
Supports the Atriveo PRD and M10 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Manual VoiceOver/NVDA, keyboard-only, focus, contrast, zoom, reduced motion, long strings, RTL and supported locale checks on both OSes.

### Scope
Deliver the outcome above and document limitations. Parent: [E10 · #11](https://github.com/atishay-kasliwal/Atriveo/issues/11).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Manual VoiceOver/NVDA, keyboard-only, focus, contrast, zoom, reduced motion, long strings, RTL and supported locale checks on both OSes.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M10: Testing and performance; priority: high; labels: accessibility, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/verification-readiness.md).

- [ ] Validate actual VoiceOver/Narrator, focus restore, keyboard resize/reorder, dock/global hidden-category search, contrast/transparency/motion, scale, Unicode/IME and locale plan.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## M10-09: [Perform manual macOS release validation (#78)](https://github.com/atishay-kasliwal/Atriveo/issues/78)

<!-- atriveo-planning-id: M10-09 -->

Planning ID: **[M10-09 · #78](https://github.com/atishay-kasliwal/Atriveo/issues/78)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Use real supported Intel/Apple Silicon targets as agreed; validate clipboard formats, permissions, signatures, notarization, updates, uninstall, offline and recovery paths.

### Background and motivation
Supports the Atriveo PRD and M10 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Use real supported Intel/Apple Silicon targets as agreed; validate clipboard formats, permissions, signatures, notarization, updates, uninstall, offline and recovery paths.

### Scope
Deliver the outcome above and document limitations. Parent: [E10 · #11](https://github.com/atishay-kasliwal/Atriveo/issues/11).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Use real supported Intel/Apple Silicon targets as agreed; validate clipboard formats, permissions, signatures, notarization, updates, uninstall, offline and recovery paths.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M10: Testing and performance; priority: high; labels: macOS, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/verification-readiness.md).

- [ ] Execute and record the macOS platform matrix on supported builds, including signing/notarization, offline install/update, permissions revoke, sleep/lock, files and recovery.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## M10-10: [Perform manual Windows release validation (#79)](https://github.com/atishay-kasliwal/Atriveo/issues/79)

<!-- atriveo-planning-id: M10-10 -->

Planning ID: **[M10-10 · #79](https://github.com/atishay-kasliwal/Atriveo/issues/79)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Use supported Windows versions/architectures as agreed; validate formats, DPI, target apps, installer/signature, update/uninstall, offline and recovery paths.

### Background and motivation
Supports the Atriveo PRD and M10 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Use supported Windows versions/architectures as agreed; validate formats, DPI, target apps, installer/signature, update/uninstall, offline and recovery paths.

### Scope
Deliver the outcome above and document limitations. Parent: [E10 · #11](https://github.com/atishay-kasliwal/Atriveo/issues/11).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Use supported Windows versions/architectures as agreed; validate formats, DPI, target apps, installer/signature, update/uninstall, offline and recovery paths.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M10: Testing and performance; priority: high; labels: Windows, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Architecture/security review refinement

Proposed design, not implementation or security acceptance. [Review plan](https://github.com/atishay-kasliwal/Atriveo/blob/docs/29-architecture-security/docs/architecture/verification-readiness.md).

- [ ] Execute and record the Windows platform matrix on supported builds, including signing, WebView2 offline install/update, integrity-restricted paste, sleep/lock, files and recovery.

Implementation remains blocked until #32 readiness approval. Native evidence and independent review are not claimed by documentation. Existing dependency relationships are unchanged.


## E11: [[Epic] M11: Public beta (#12)](https://github.com/atishay-kasliwal/Atriveo/issues/12)

<!-- atriveo-planning-id: E11 -->

Planning ID: **[E11 · #12](https://github.com/atishay-kasliwal/Atriveo/issues/12)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Coordinate public beta and review the linked child outcomes.

### Background and motivation
Supports the Atriveo PRD and M11 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Coordinate public beta and review the linked child outcomes.

### Scope
Deliver the outcome above and document limitations. Parent: none (epic).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] All required M11 children are verified or explicitly deferred with approval.
- [ ] Dependencies and gate evidence are recorded; no scope is silently promoted into v1.

### Dependencies
[E10 · #11](https://github.com/atishay-kasliwal/Atriveo/issues/11) See roadmap for milestone-level gates. Epic children: [M11-01 · #80](https://github.com/atishay-kasliwal/Atriveo/issues/80), [M11-02 · #81](https://github.com/atishay-kasliwal/Atriveo/issues/81), [M11-03 · #82](https://github.com/atishay-kasliwal/Atriveo/issues/82), [M11-04 · #83](https://github.com/atishay-kasliwal/Atriveo/issues/83).

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M11: Public beta; priority: high; labels: epic, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M11-01: [Package and sign macOS beta installer (#80)](https://github.com/atishay-kasliwal/Atriveo/issues/80)

<!-- atriveo-planning-id: M11-01 -->

Planning ID: **[M11-01 · #80](https://github.com/atishay-kasliwal/Atriveo/issues/80)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Plan signing identity, hardened runtime, notarization, entitlements, installer and clean-device Gatekeeper verification; protect release credentials.

### Background and motivation
Supports the Atriveo PRD and M11 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Plan signing identity, hardened runtime, notarization, entitlements, installer and clean-device Gatekeeper verification; protect release credentials.

### Scope
Deliver the outcome above and document limitations. Parent: [E11 · #12](https://github.com/atishay-kasliwal/Atriveo/issues/12).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Plan signing identity, hardened runtime, notarization, entitlements, installer and clean-device Gatekeeper verification; protect release credentials.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32), [M10-07 · #76](https://github.com/atishay-kasliwal/Atriveo/issues/76), [M10-09 · #78](https://github.com/atishay-kasliwal/Atriveo/issues/78) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M11: Public beta; priority: high; labels: distribution, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M11-02: [Package and sign Windows beta installer (#81)](https://github.com/atishay-kasliwal/Atriveo/issues/81)

<!-- atriveo-planning-id: M11-02 -->

Planning ID: **[M11-02 · #81](https://github.com/atishay-kasliwal/Atriveo/issues/81)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Evaluate installer formats and signing identity; verify clean install/update/uninstall, SmartScreen behavior and integrity on supported targets.

### Background and motivation
Supports the Atriveo PRD and M11 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Evaluate installer formats and signing identity; verify clean install/update/uninstall, SmartScreen behavior and integrity on supported targets.

### Scope
Deliver the outcome above and document limitations. Parent: [E11 · #12](https://github.com/atishay-kasliwal/Atriveo/issues/12).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Evaluate installer formats and signing identity; verify clean install/update/uninstall, SmartScreen behavior and integrity on supported targets.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32), [M10-07 · #76](https://github.com/atishay-kasliwal/Atriveo/issues/76), [M10-10 · #79](https://github.com/atishay-kasliwal/Atriveo/issues/79) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M11: Public beta; priority: high; labels: distribution, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M11-03: [Establish public beta feedback and triage (#82)](https://github.com/atishay-kasliwal/Atriveo/issues/82)

<!-- atriveo-planning-id: M11-03 -->

Planning ID: **[M11-03 · #82](https://github.com/atishay-kasliwal/Atriveo/issues/82)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Publish known limitations and privacy-safe feedback templates, reproduction guidance and triage cadence without compulsory accounts in the app.

### Background and motivation
Supports the Atriveo PRD and M11 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Publish known limitations and privacy-safe feedback templates, reproduction guidance and triage cadence without compulsory accounts in the app.

### Scope
Deliver the outcome above and document limitations. Parent: [E11 · #12](https://github.com/atishay-kasliwal/Atriveo/issues/12).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Publish known limitations and privacy-safe feedback templates, reproduction guidance and triage cadence without compulsory accounts in the app.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M11: Public beta; priority: medium; labels: community, priority: medium.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M11-04: [Publish beta installation and recovery documentation (#83)](https://github.com/atishay-kasliwal/Atriveo/issues/83)

<!-- atriveo-planning-id: M11-04 -->

Planning ID: **[M11-04 · #83](https://github.com/atishay-kasliwal/Atriveo/issues/83)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Document OS support, permissions, privacy defaults, shortcuts, storage, backup, migration and removal; label roadmap vault clearly unavailable.

### Background and motivation
Supports the Atriveo PRD and M11 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Document OS support, permissions, privacy defaults, shortcuts, storage, backup, migration and removal; label roadmap vault clearly unavailable.

### Scope
Deliver the outcome above and document limitations. Parent: [E11 · #12](https://github.com/atishay-kasliwal/Atriveo/issues/12).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Document OS support, permissions, privacy defaults, shortcuts, storage, backup, migration and removal; label roadmap vault clearly unavailable.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M11: Public beta; priority: high; labels: documentation, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## E12: [[Epic] M12: Version 1.0 release (#13)](https://github.com/atishay-kasliwal/Atriveo/issues/13)

<!-- atriveo-planning-id: E12 -->

Planning ID: **[E12 · #13](https://github.com/atishay-kasliwal/Atriveo/issues/13)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Coordinate version 1.0 release and review the linked child outcomes.

### Background and motivation
Supports the Atriveo PRD and M12 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Coordinate version 1.0 release and review the linked child outcomes.

### Scope
Deliver the outcome above and document limitations. Parent: none (epic).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] All required M12 children are verified or explicitly deferred with approval.
- [ ] Dependencies and gate evidence are recorded; no scope is silently promoted into v1.

### Dependencies
[E11 · #12](https://github.com/atishay-kasliwal/Atriveo/issues/12) See roadmap for milestone-level gates. Epic children: [M12-01 · #84](https://github.com/atishay-kasliwal/Atriveo/issues/84), [M12-02 · #85](https://github.com/atishay-kasliwal/Atriveo/issues/85), [M12-03 · #86](https://github.com/atishay-kasliwal/Atriveo/issues/86), [M12-04 · #87](https://github.com/atishay-kasliwal/Atriveo/issues/87), [M12-05 · #88](https://github.com/atishay-kasliwal/Atriveo/issues/88), [M12-06 · #89](https://github.com/atishay-kasliwal/Atriveo/issues/89).

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M12: Version 1.0 release; priority: high; labels: epic, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M12-01: [Verify v1 release readiness and feature coverage (#84)](https://github.com/atishay-kasliwal/Atriveo/issues/84)

<!-- atriveo-planning-id: M12-01 -->

Planning ID: **[M12-01 · #84](https://github.com/atishay-kasliwal/Atriveo/issues/84)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Require seven categories, horizontal workspace/dock, offline capture/search, privacy controls, themes and two installers; resolve critical security/data-loss failures and record release decision.

### Background and motivation
Supports the Atriveo PRD and M12 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Require seven categories, horizontal workspace/dock, offline capture/search, privacy controls, themes and two installers; resolve critical security/data-loss failures and record release decision.

### Scope
Deliver the outcome above and document limitations. Parent: [E12 · #13](https://github.com/atishay-kasliwal/Atriveo/issues/13).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Require seven categories, horizontal workspace/dock, offline capture/search, privacy controls, themes and two installers; resolve critical security/data-loss failures and record release decision.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32), [E10 · #11](https://github.com/atishay-kasliwal/Atriveo/issues/11), [E11 · #12](https://github.com/atishay-kasliwal/Atriveo/issues/12) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M12: Version 1.0 release; priority: critical; labels: testing, priority: critical.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M12-02: [Automate signed releases and changelog publication (#85)](https://github.com/atishay-kasliwal/Atriveo/issues/85)

<!-- atriveo-planning-id: M12-02 -->

Planning ID: **[M12-02 · #85](https://github.com/atishay-kasliwal/Atriveo/issues/85)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Build/test/sign/notarize artifacts on approved runners, verify provenance/checksums and publish versioned changelog with migration/rollback notes.

### Background and motivation
Supports the Atriveo PRD and M12 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Build/test/sign/notarize artifacts on approved runners, verify provenance/checksums and publish versioned changelog with migration/rollback notes.

### Scope
Deliver the outcome above and document limitations. Parent: [E12 · #13](https://github.com/atishay-kasliwal/Atriveo/issues/13).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Build/test/sign/notarize artifacts on approved runners, verify provenance/checksums and publish versioned changelog with migration/rollback notes.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32), [M12-01 · #84](https://github.com/atishay-kasliwal/Atriveo/issues/84), [M11-01 · #80](https://github.com/atishay-kasliwal/Atriveo/issues/80), [M11-02 · #81](https://github.com/atishay-kasliwal/Atriveo/issues/81) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M12: Version 1.0 release; priority: high; labels: distribution, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M12-03: [Prepare professional README, screenshots and animated demo (#86)](https://github.com/atishay-kasliwal/Atriveo/issues/86)

<!-- atriveo-planning-id: M12-03 -->

Planning ID: **[M12-03 · #86](https://github.com/atishay-kasliwal/Atriveo/issues/86)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Explain concrete use cases, free/open-source/offline promise and limitations; use original assets and synthetic sample content only.

### Background and motivation
Supports the Atriveo PRD and M12 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Explain concrete use cases, free/open-source/offline promise and limitations; use original assets and synthetic sample content only.

### Scope
Deliver the outcome above and document limitations. Parent: [E12 · #13](https://github.com/atishay-kasliwal/Atriveo/issues/13).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Explain concrete use cases, free/open-source/offline promise and limitations; use original assets and synthetic sample content only.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M12: Version 1.0 release; priority: high; labels: documentation, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M12-04: [Plan Homebrew distribution (#87)](https://github.com/atishay-kasliwal/Atriveo/issues/87)

<!-- atriveo-planning-id: M12-04 -->

Planning ID: **[M12-04 · #87](https://github.com/atishay-kasliwal/Atriveo/issues/87)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Select tap/cask path, licensing and signing expectations, upgrade checks and maintainer ownership; verify on clean macOS.

### Background and motivation
Supports the Atriveo PRD and M12 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Select tap/cask path, licensing and signing expectations, upgrade checks and maintainer ownership; verify on clean macOS.

### Scope
Deliver the outcome above and document limitations. Parent: [E12 · #13](https://github.com/atishay-kasliwal/Atriveo/issues/13).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Select tap/cask path, licensing and signing expectations, upgrade checks and maintainer ownership; verify on clean macOS.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M12: Version 1.0 release; priority: medium; labels: distribution, priority: medium.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M12-05: [Plan Windows package manager distribution (#88)](https://github.com/atishay-kasliwal/Atriveo/issues/88)

<!-- atriveo-planning-id: M12-05 -->

Planning ID: **[M12-05 · #88](https://github.com/atishay-kasliwal/Atriveo/issues/88)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Evaluate winget/Scoop/Chocolatey submission requirements, checksums and update ownership; prioritize one approved channel.

### Background and motivation
Supports the Atriveo PRD and M12 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Evaluate winget/Scoop/Chocolatey submission requirements, checksums and update ownership; prioritize one approved channel.

### Scope
Deliver the outcome above and document limitations. Parent: [E12 · #13](https://github.com/atishay-kasliwal/Atriveo/issues/13).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Evaluate winget/Scoop/Chocolatey submission requirements, checksums and update ownership; prioritize one approved channel.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M12: Version 1.0 release; priority: medium; labels: distribution, priority: medium.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M12-06: [Plan ethical public launch and repository discoverability (#89)](https://github.com/atishay-kasliwal/Atriveo/issues/89)

<!-- atriveo-planning-id: M12-06 -->

Planning ID: **[M12-06 · #89](https://github.com/atishay-kasliwal/Atriveo/issues/89)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Prepare repository topics, description, Product Hunt, Show HN, relevant Reddit/community outreach and curated lists; follow community rules, no artificial stars or star gating.

### Background and motivation
Supports the Atriveo PRD and M12 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Prepare repository topics, description, Product Hunt, Show HN, relevant Reddit/community outreach and curated lists; follow community rules, no artificial stars or star gating.

### Scope
Deliver the outcome above and document limitations. Parent: [E12 · #13](https://github.com/atishay-kasliwal/Atriveo/issues/13).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Prepare repository topics, description, Product Hunt, Show HN, relevant Reddit/community outreach and curated lists; follow community rules, no artificial stars or star gating.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M12: Version 1.0 release; priority: medium; labels: community, priority: medium.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## E13: [[Epic] M13: Secure credential vault (#14)](https://github.com/atishay-kasliwal/Atriveo/issues/14)

<!-- atriveo-planning-id: E13 -->

Planning ID: **[E13 · #14](https://github.com/atishay-kasliwal/Atriveo/issues/14)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Coordinate secure credential vault and review the linked child outcomes.

### Background and motivation
Supports the Atriveo PRD and M13 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Coordinate secure credential vault and review the linked child outcomes.

### Scope
Deliver the outcome above and document limitations. Parent: none (epic).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] All required M13 children are verified or explicitly deferred with approval.
- [ ] Dependencies and gate evidence are recorded; no scope is silently promoted into v1.

### Dependencies
[E02 · #3](https://github.com/atishay-kasliwal/Atriveo/issues/3) See roadmap for milestone-level gates. Epic children: [M13-01 · #90](https://github.com/atishay-kasliwal/Atriveo/issues/90), [M13-02 · #91](https://github.com/atishay-kasliwal/Atriveo/issues/91), [M13-03 · #92](https://github.com/atishay-kasliwal/Atriveo/issues/92), [M13-04 · #93](https://github.com/atishay-kasliwal/Atriveo/issues/93).

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M13: Secure credential vault; priority: high; labels: epic, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M13-01: [Independently review vault threat model and security requirements (#90)](https://github.com/atishay-kasliwal/Atriveo/issues/90)

<!-- atriveo-planning-id: M13-01 -->

Planning ID: **[M13-01 · #90](https://github.com/atishay-kasliwal/Atriveo/issues/90)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Define vault assets/adversaries, unlock/recovery/lock policies, local attacker limits and credential clipboard exposure; obtain qualified independent review before implementation.

### Background and motivation
Supports the Atriveo PRD and M13 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Define vault assets/adversaries, unlock/recovery/lock policies, local attacker limits and credential clipboard exposure; obtain qualified independent review before implementation.

### Scope
Deliver the outcome above and document limitations. Parent: [E13 · #14](https://github.com/atishay-kasliwal/Atriveo/issues/14).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Define vault assets/adversaries, unlock/recovery/lock policies, local attacker limits and credential clipboard exposure; obtain qualified independent review before implementation.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M02-03 · #30](https://github.com/atishay-kasliwal/Atriveo/issues/30), [M02-04 · #31](https://github.com/atishay-kasliwal/Atriveo/issues/31). See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M13: Secure credential vault; priority: critical; labels: security, privacy, priority: critical.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M13-02: [Review vault encryption and key lifecycle architecture (#91)](https://github.com/atishay-kasliwal/Atriveo/issues/91)

<!-- atriveo-planning-id: M13-02 -->

Planning ID: **[M13-02 · #91](https://github.com/atishay-kasliwal/Atriveo/issues/91)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Use established libraries; review authenticated encryption, key derivation, OS wrapping, biometric unlock, auto-lock, memory handling, migrations and backup/recovery; no custom crypto.

### Background and motivation
Supports the Atriveo PRD and M13 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Use established libraries; review authenticated encryption, key derivation, OS wrapping, biometric unlock, auto-lock, memory handling, migrations and backup/recovery; no custom crypto.

### Scope
Deliver the outcome above and document limitations. Parent: [E13 · #14](https://github.com/atishay-kasliwal/Atriveo/issues/14).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Use established libraries; review authenticated encryption, key derivation, OS wrapping, biometric unlock, auto-lock, memory handling, migrations and backup/recovery; no custom crypto.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M13-01 · #90](https://github.com/atishay-kasliwal/Atriveo/issues/90) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M13: Secure credential vault; priority: critical; labels: security, privacy, priority: critical.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


### Storage and visual-plan refinement

Proposed details for evaluation; existing approval gates remain in force. Follow the [flowcharts and change rule](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/flowchart.md).

- [ ] Keep vault storage, key material, search and backups independent from ordinary clipboard history and attachments; there is no automatic capture-to-vault path.
- [ ] Independently review every stored representation and key lifecycle before implementation. Ordinary history encryption decisions do not approve the vault architecture.


## M13-03: [Implement isolated encrypted credential vault after review (#92)](https://github.com/atishay-kasliwal/Atriveo/issues/92)

<!-- atriveo-planning-id: M13-03 -->

Planning ID: **[M13-03 · #92](https://github.com/atishay-kasliwal/Atriveo/issues/92)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Separate DB/index/keys/lifecycle from ordinary history; implement credentials, secure notes, API keys and password generator only after reviews and explicit scope approval.

### Background and motivation
Supports the Atriveo PRD and M13 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Separate DB/index/keys/lifecycle from ordinary history; implement credentials, secure notes, API keys and password generator only after reviews and explicit scope approval.

### Scope
Deliver the outcome above and document limitations. Parent: [E13 · #14](https://github.com/atishay-kasliwal/Atriveo/issues/14).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Separate DB/index/keys/lifecycle from ordinary history; implement credentials, secure notes, API keys and password generator only after reviews and explicit scope approval.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M13-01 · #90](https://github.com/atishay-kasliwal/Atriveo/issues/90), [M13-02 · #91](https://github.com/atishay-kasliwal/Atriveo/issues/91), [M02-05 · #32](https://github.com/atishay-kasliwal/Atriveo/issues/32) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M13: Secure credential vault; priority: high; labels: security, privacy, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M13-04: [Validate vault import/export, recovery and security regression (#93)](https://github.com/atishay-kasliwal/Atriveo/issues/93)

<!-- atriveo-planning-id: M13-04 -->

Planning ID: **[M13-04 · #93](https://github.com/atishay-kasliwal/Atriveo/issues/93)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Use synthetic credentials, verify encrypted exports, lock transitions, failure/rate-limit handling, malicious imports and independent assessment; never claim perfect memory erasure.

### Background and motivation
Supports the Atriveo PRD and M13 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Use synthetic credentials, verify encrypted exports, lock transitions, failure/rate-limit handling, malicious imports and independent assessment; never claim perfect memory erasure.

### Scope
Deliver the outcome above and document limitations. Parent: [E13 · #14](https://github.com/atishay-kasliwal/Atriveo/issues/14).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Use synthetic credentials, verify encrypted exports, lock transitions, failure/rate-limit handling, malicious imports and independent assessment; never claim perfect memory erasure.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
[M13-03 · #92](https://github.com/atishay-kasliwal/Atriveo/issues/92) See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Use synthetic clipboard content and credentials only. Verify successful behavior and relevant invalid input, permission denial, offline, restart and resource-limit cases on both OSes; attach reproducible evidence.

### Milestone, priority and labels
M13: Secure credential vault; priority: high; labels: testing, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## E14: [[Epic] M14: Synchronization and advanced integrations (#15)](https://github.com/atishay-kasliwal/Atriveo/issues/15)

<!-- atriveo-planning-id: E14 -->

Planning ID: **[E14 · #15](https://github.com/atishay-kasliwal/Atriveo/issues/15)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Coordinate synchronization and advanced integrations and review the linked child outcomes.

### Background and motivation
Supports the Atriveo PRD and M14 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Coordinate synchronization and advanced integrations and review the linked child outcomes.

### Scope
Deliver the outcome above and document limitations. Parent: none (epic).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] All required M14 children are verified or explicitly deferred with approval.
- [ ] Dependencies and gate evidence are recorded; no scope is silently promoted into v1.

### Dependencies
[E02 · #3](https://github.com/atishay-kasliwal/Atriveo/issues/3) See roadmap for milestone-level gates. Epic children: [M14-01 · #94](https://github.com/atishay-kasliwal/Atriveo/issues/94), [M14-02 · #95](https://github.com/atishay-kasliwal/Atriveo/issues/95), [M14-03 · #96](https://github.com/atishay-kasliwal/Atriveo/issues/96), [M14-04 · #97](https://github.com/atishay-kasliwal/Atriveo/issues/97), [M14-05 · #98](https://github.com/atishay-kasliwal/Atriveo/issues/98).

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M14: Synchronization and advanced integrations; priority: high; labels: epic, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M14-01: [Research optional encrypted synchronization (#94)](https://github.com/atishay-kasliwal/Atriveo/issues/94)

<!-- atriveo-planning-id: M14-01 -->

Planning ID: **[M14-01 · #94](https://github.com/atishay-kasliwal/Atriveo/issues/94)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Threat-model endpoints, key recovery, conflict resolution, metadata leakage and deletion propagation; no compulsory server or account; vault sync requires separate review.

### Background and motivation
Supports the Atriveo PRD and M14 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Threat-model endpoints, key recovery, conflict resolution, metadata leakage and deletion propagation; no compulsory server or account; vault sync requires separate review.

### Scope
Deliver the outcome above and document limitations. Parent: [E14 · #15](https://github.com/atishay-kasliwal/Atriveo/issues/15).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Threat-model endpoints, key recovery, conflict resolution, metadata leakage and deletion propagation; no compulsory server or account; vault sync requires separate review.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M14: Synchronization and advanced integrations; priority: low; labels: research, priority: low.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M14-02: [Research local semantic search and optional local AI (#95)](https://github.com/atishay-kasliwal/Atriveo/issues/95)

<!-- atriveo-planning-id: M14-02 -->

Planning ID: **[M14-02 · #95](https://github.com/atishay-kasliwal/Atriveo/issues/95)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Evaluate opt-in model size, latency, licensing and retention; embeddings inherit exclusions/deletion; natural-language search works only on authorized scope.

### Background and motivation
Supports the Atriveo PRD and M14 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Evaluate opt-in model size, latency, licensing and retention; embeddings inherit exclusions/deletion; natural-language search works only on authorized scope.

### Scope
Deliver the outcome above and document limitations. Parent: [E14 · #15](https://github.com/atishay-kasliwal/Atriveo/issues/15).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Evaluate opt-in model size, latency, licensing and retention; embeddings inherit exclusions/deletion; natural-language search works only on authorized scope.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M14: Synchronization and advanced integrations; priority: low; labels: research, priority: low.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M14-03: [Plan browser extensions and password autofill (#96)](https://github.com/atishay-kasliwal/Atriveo/issues/96)

<!-- atriveo-planning-id: M14-03 -->

Planning ID: **[M14-03 · #96](https://github.com/atishay-kasliwal/Atriveo/issues/96)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Assess browser permissions, signed origin binding and vault authorization; never expose general history to websites.

### Background and motivation
Supports the Atriveo PRD and M14 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Assess browser permissions, signed origin binding and vault authorization; never expose general history to websites.

### Scope
Deliver the outcome above and document limitations. Parent: [E14 · #15](https://github.com/atishay-kasliwal/Atriveo/issues/15).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Assess browser permissions, signed origin binding and vault authorization; never expose general history to websites.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M14: Synchronization and advanced integrations; priority: low; labels: research, priority: low.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M14-04: [Plan authorized selected-content MCP integration (#97)](https://github.com/atishay-kasliwal/Atriveo/issues/97)

<!-- atriveo-planning-id: M14-04 -->

Planning ID: **[M14-04 · #97](https://github.com/atishay-kasliwal/Atriveo/issues/97)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Define explicit per-item grants, expiry/revocation, client identity and audit metadata; no blanket clipboard or vault access; external AI requires separate consent.

### Background and motivation
Supports the Atriveo PRD and M14 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Define explicit per-item grants, expiry/revocation, client identity and audit metadata; no blanket clipboard or vault access; external AI requires separate consent.

### Scope
Deliver the outcome above and document limitations. Parent: [E14 · #15](https://github.com/atishay-kasliwal/Atriveo/issues/15).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Define explicit per-item grants, expiry/revocation, client identity and audit metadata; no blanket clipboard or vault access; external AI requires separate consent.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M14: Synchronization and advanced integrations; priority: low; labels: security, privacy, priority: low.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M14-05: [Evaluate mobile companion and Linux support (#98)](https://github.com/atishay-kasliwal/Atriveo/issues/98)

<!-- atriveo-planning-id: M14-05 -->

Planning ID: **[M14-05 · #98](https://github.com/atishay-kasliwal/Atriveo/issues/98)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Research OS background/clipboard restrictions, privacy and distribution separately; do not promise desktop parity.

### Background and motivation
Supports the Atriveo PRD and M14 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Research OS background/clipboard restrictions, privacy and distribution separately; do not promise desktop parity.

### Scope
Deliver the outcome above and document limitations. Parent: [E14 · #15](https://github.com/atishay-kasliwal/Atriveo/issues/15).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Research OS background/clipboard restrictions, privacy and distribution separately; do not promise desktop parity.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M14: Synchronization and advanced integrations; priority: low; labels: research, priority: low.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## E15: [[Epic] M15: Community ecosystem (#16)](https://github.com/atishay-kasliwal/Atriveo/issues/16)

<!-- atriveo-planning-id: E15 -->

Planning ID: **[E15 · #16](https://github.com/atishay-kasliwal/Atriveo/issues/16)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Coordinate community ecosystem and review the linked child outcomes.

### Background and motivation
Supports the Atriveo PRD and M15 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Coordinate community ecosystem and review the linked child outcomes.

### Scope
Deliver the outcome above and document limitations. Parent: none (epic).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] All required M15 children are verified or explicitly deferred with approval.
- [ ] Dependencies and gate evidence are recorded; no scope is silently promoted into v1.

### Dependencies
[E00 · #1](https://github.com/atishay-kasliwal/Atriveo/issues/1) See roadmap for milestone-level gates. Epic children: [M15-01 · #99](https://github.com/atishay-kasliwal/Atriveo/issues/99), [M15-02 · #100](https://github.com/atishay-kasliwal/Atriveo/issues/100), [M15-03 · #101](https://github.com/atishay-kasliwal/Atriveo/issues/101), [M15-04 · #102](https://github.com/atishay-kasliwal/Atriveo/issues/102), [M15-05 · #103](https://github.com/atishay-kasliwal/Atriveo/issues/103), [M15-06 · #104](https://github.com/atishay-kasliwal/Atriveo/issues/104).

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M15: Community ecosystem; priority: high; labels: epic, priority: high.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M15-01: [Publish contributor guide, onboarding and architecture docs (#99)](https://github.com/atishay-kasliwal/Atriveo/issues/99)

<!-- atriveo-planning-id: M15-01 -->

Planning ID: **[M15-01 · #99](https://github.com/atishay-kasliwal/Atriveo/issues/99)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Document local setup after stack approval, synthetic fixtures, contribution workflow, ADR index and maintainer review expectations.

### Background and motivation
Supports the Atriveo PRD and M15 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Document local setup after stack approval, synthetic fixtures, contribution workflow, ADR index and maintainer review expectations.

### Scope
Deliver the outcome above and document limitations. Parent: [E15 · #16](https://github.com/atishay-kasliwal/Atriveo/issues/16).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Document local setup after stack approval, synthetic fixtures, contribution workflow, ADR index and maintainer review expectations.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M15: Community ecosystem; priority: medium; labels: documentation, priority: medium.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.

### Issue-first contribution governance

Tracked policy work for the required issue → branch → PR → review → merge cycle.

- [ ] Publish CONTRIBUTING.md with issue completeness, contribution scope, branch/PR/review/merge lifecycle and plan-change examples.
- [ ] Use the planned-work issue form for documentation, research, governance and configuration as well as application changes; preserve required approval gates.


## M15-02: [Establish code of conduct, PR template and community roadmap (#100)](https://github.com/atishay-kasliwal/Atriveo/issues/100)

<!-- atriveo-planning-id: M15-02 -->

Planning ID: **[M15-02 · #100](https://github.com/atishay-kasliwal/Atriveo/issues/100)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Choose maintainers and enforcement contact; publish roadmap/gates and checklist-based PR review; do not invent contact addresses.

### Background and motivation
Supports the Atriveo PRD and M15 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Choose maintainers and enforcement contact; publish roadmap/gates and checklist-based PR review; do not invent contact addresses.

### Scope
Deliver the outcome above and document limitations. Parent: [E15 · #16](https://github.com/atishay-kasliwal/Atriveo/issues/16).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Choose maintainers and enforcement contact; publish roadmap/gates and checklist-based PR review; do not invent contact addresses.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M15: Community ecosystem; priority: medium; labels: community, priority: medium.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.

### Issue-first contribution governance

Tracked policy work for the required issue → branch → PR → review → merge cycle.

- [ ] Require a linked issue before every change, including documentation, diagrams, research, configuration, dependencies, releases and repository administration.
- [ ] Define branch naming, draft/ready PR criteria, review/revision cycles, final owner merge authorization, squash integration, issue closure and post-merge verification.
- [ ] Protect main with PR-only changes, resolved conversations, administrator enforcement, no force pushes or deletion, and linear history; disable automatic merging.
- [ ] Use recorded owner review in the solo-maintainer phase; require an independent GitHub approval once an eligible reviewer is appointed. Do not pretend that a PR author can approve their own PR.
- [ ] Keep chart/PRD/issues/inventories aligned and preserve the exact required commit identity; leave this broader issue open until code of conduct, contacts and remaining roadmap work are complete.


### Readiness refinement

[Readiness report](https://github.com/atishay-kasliwal/Atriveo/blob/docs/32-development-readiness/docs/planning/readiness-review.md). Architecture direction and Apache-2.0 are owner accepted; development and PR merge approvals remain separate.

- [ ] Record owner-approved GitHub squash committer exception while preserving owner-account merge authorship and forbidding assistant signatures/attribution; record resolved forced-email failure, verified PR105 merge and no protection bypass.

Existing native dependencies remain unchanged. No native/application benchmark or independent audit is claimed. Keep this issue open until its complete acceptance evidence is satisfied.

Owner account-identity clarification: https://github.com/atishay-kasliwal/Atriveo/pull/105#issuecomment-7611281327. PR #105 merged at 8e2af9c9d5e8c9891134a4708977399774b93aeb; former forced-email error resolved. Authored commits keep both Gmail identities and no assistant attribution/trailers.


## M15-03: [Design community extension boundaries and example extensions (#101)](https://github.com/atishay-kasliwal/Atriveo/issues/101)

<!-- atriveo-planning-id: M15-03 -->

Planning ID: **[M15-03 · #101](https://github.com/atishay-kasliwal/Atriveo/issues/101)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Threat-model permissions, isolation, signing and API versioning before examples; extensions have no implicit secrets/history/network access.

### Background and motivation
Supports the Atriveo PRD and M15 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Threat-model permissions, isolation, signing and API versioning before examples; extensions have no implicit secrets/history/network access.

### Scope
Deliver the outcome above and document limitations. Parent: [E15 · #16](https://github.com/atishay-kasliwal/Atriveo/issues/16).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Threat-model permissions, isolation, signing and API versioning before examples; extensions have no implicit secrets/history/network access.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M15: Community ecosystem; priority: low; labels: architecture, priority: low.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M15-04: [Plan custom categories, transformations and developer utilities (#102)](https://github.com/atishay-kasliwal/Atriveo/issues/102)

<!-- atriveo-planning-id: M15-04 -->

Planning ID: **[M15-04 · #102](https://github.com/atishay-kasliwal/Atriveo/issues/102)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Define safe user-controlled transformations, language utilities and category rules without executing pasted code implicitly.

### Background and motivation
Supports the Atriveo PRD and M15 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Define safe user-controlled transformations, language utilities and category rules without executing pasted code implicitly.

### Scope
Deliver the outcome above and document limitations. Parent: [E15 · #16](https://github.com/atishay-kasliwal/Atriveo/issues/16).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Define safe user-controlled transformations, language utilities and category rules without executing pasted code implicitly.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M15: Community ecosystem; priority: low; labels: enhancement, priority: low.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M15-05: [Plan advanced text expansion, placeholders and variables (#103)](https://github.com/atishay-kasliwal/Atriveo/issues/103)

<!-- atriveo-planning-id: M15-05 -->

Planning ID: **[M15-05 · #103](https://github.com/atishay-kasliwal/Atriveo/issues/103)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Specify trigger conflicts, app exclusions, escaped variables and confirmation for sensitive substitutions; preserve basic snippets in v1.

### Background and motivation
Supports the Atriveo PRD and M15 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Specify trigger conflicts, app exclusions, escaped variables and confirmation for sensitive substitutions; preserve basic snippets in v1.

### Scope
Deliver the outcome above and document limitations. Parent: [E15 · #16](https://github.com/atishay-kasliwal/Atriveo/issues/16).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Specify trigger conflicts, app exclusions, escaped variables and confirmation for sensitive substitutions; preserve basic snippets in v1.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M15: Community ecosystem; priority: low; labels: enhancement, priority: low.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.


## M15-06: [Curate verified good-first-issue and help-wanted opportunities (#104)](https://github.com/atishay-kasliwal/Atriveo/issues/104)

<!-- atriveo-planning-id: M15-06 -->

Planning ID: **[M15-06 · #104](https://github.com/atishay-kasliwal/Atriveo/issues/104)**. [Product requirements](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/prd.md) · [Roadmap and approval gates](https://github.com/atishay-kasliwal/Atriveo/blob/main/docs/planning/roadmap.md)

### Objective
Apply contributor labels only to scoped, unblocked tasks with setup guidance; do not label security-critical work as beginner tasks.

### Background and motivation
Supports the Atriveo PRD and M15 roadmap outcome; addresses a user requirement rather than a reported defect.

### Expected behavior
Apply contributor labels only to scoped, unblocked tasks with setup guidance; do not label security-critical work as beginner tasks.

### Scope
Deliver the outcome above and document limitations. Parent: [E15 · #16](https://github.com/atishay-kasliwal/Atriveo/issues/16).

### Out of scope
Unapproved technology decisions, unrelated functionality and work beyond the current approval gate. Vault and advanced integrations do not block v1.

### Acceptance criteria
- [ ] Apply contributor labels only to scoped, unblocked tasks with setup guidance; do not label security-critical work as beginner tasks.
- [ ] Record evidence for normal, empty, malformed and denied/unavailable states relevant to this scope.
- [ ] Document macOS and Windows behavior, privacy limits and any approved deviation.

### Dependencies
None; inspect repository and existing work first. See roadmap for milestone-level gates. Epic children: N/A.

### Platform considerations
macOS and Windows are first-class targets. Record platform differences; do not promise unsupported parity. Platform-specific tasks must record implications for the other OS.

### Privacy and security considerations
No private clipboard data in logs, fixtures, issues or external requests. Apply exclusions before persistence. No vault data in ordinary history/search. Record scope-specific trust boundaries and residual risks.

### Testing requirements
Review documented evidence against the PRD and obtain the required named approval.

### Milestone, priority and labels
M15: Community ecosystem; priority: low; labels: community, priority: low.

### Definition of done
Acceptance evidence reviewed; relevant documentation and tests complete; linked dependencies resolved; actual GitHub relationships verified; approval recorded where required. Implementation tasks remain blocked until explicit development readiness approval.

**Approval gate:** This issue does not authorize application development. Product/design, stack, architecture/security and final development readiness approvals must be recorded in order. Future vault and advanced integrations never block v1.

## Credential manager expansion (#124)

The full issue specifications for the credential manager epics (VE1–VE9) and their 86 child issues are kept in machine-readable form in [credential-manager/issues.json](credential-manager/issues.json) and published on GitHub. They are not repeated here.
