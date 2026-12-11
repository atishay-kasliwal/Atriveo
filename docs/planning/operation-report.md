# Verified GitHub issue creation report

Planning publication completed on 2026-12-10. No production application code, UI implementation, final technology selection or license selection occurred.

- Repository: [atishay-kasliwal/Atriveo](https://github.com/atishay-kasliwal/Atriveo)
- Public [Project board](https://github.com/users/atishay-kasliwal/projects/1) and Inventory view: 104 linked items, status and priority values.
- **104 issues created: 16 epics and 88 children. Existing issues reused: 0.**
- **16 milestones created. 19 labels created; 6 requested labels reused.** There are 25 requested labels plus 4 preserved default labels.
- **88 native parent-child relationships and 148 native blocking relationships** read back and compared with the manifest.
- Each issue includes objective, background, behavior, scope, exclusions, acceptance criteria, dependencies, platform/privacy/security considerations, testing, milestone/priority/labels and definition of done.

## Scope and decisions

Seven functional launch categories: text, code, links, images, colors, files and snippets. Passwords remain a separate future security-reviewed track. The horizontal workspace/dock, history/search, productivity, privacy, platform integrations, validation, distribution and community strategy are mapped in feature-inventory.csv and requirements-traceability.csv.

Open decisions: product/design approval; license; OS/CPU support; retention defaults; file preservation; classification/deduplication rules; detection policy; performance budgets; local encryption; update behavior; security reviewers. See [decisions and risks](decisions-and-risks.md).

Dependencies: product approval → UI exploration → final design approval → platform/stack evaluation and stack approval → architecture/security → refined backlog and explicit development readiness approval → production development. M09 feasibility research and M10 benchmark planning have explicit pre-development exceptions. Vault/advanced integrations do not block the first stable release.

Principal risks: unmarked-secret capture, hostile payloads, source-attribution races, resource exhaustion, privacy/recovery conflicts, platform differences, signing costs and vault scope. These are risks and planned tests, not invented bug reports.

## Existing work and naming

Created the clipboard repository as atriveo-clipboard, then renamed it to **Atriveo** at the owner's request. The former Tracker repository was renamed to [atriveo-tracker](https://github.com/atishay-kasliwal/atriveo-tracker), preserving its repository identity, code and 10 open issue/PR entries. Its tracker.atriveo.com endpoint returned HTTP 200 after the rename. Legacy links/integrations should be audited under #20; old exact Atriveo URLs now identify the new product.

The new repository was inspected while empty. The prior main-site repository's seven issue/PR entries concerned the old hub and were not reused. No subdomain product was retired.

## Failures and recovery

Initial GitHub CLI access failed. An incorrect fallback OAuth client authenticated identity but lacked repository permissions; its unused token was submitted for revocation. Corrected GitHub CLI OAuth authorization provided repo/project scopes; repository, issues, milestones, labels, Project and relationships were then created and verified. A duplicate Project-add response for #84 was resolved by reading back its existing membership; all 104 memberships are verified. Intermediate query/script errors were corrected before the final verification. No GitHub publication operation remains blocked. Local `git init` was denied by the workspace filesystem policy; all 17 planning files were published through GitHub’s Git API instead. The local files remain available, but this folder has no initialized Git metadata.

Cloudflare DNS inventory lacks permission; no DNS records were changed. Main-site Worker routes and legacy Pages custom-domain associations for atriveo.com/www were removed successfully and read back. Other Worker routes and Pages domain memberships were unchanged. Deployed assets/projects and domain registration were preserved for rollback. The main domain returns HTTP 522 while retired; no replacement page exists. Local raw account evidence is intentionally excluded from Git publication.

## Readiness

The planning package and published backlog are ready for owner review and approval to proceed to UI exploration. Stop here. Design, stack, architecture/security and explicit development readiness approvals are still required before production code.

## Complete issue index

| ID | Issue | Milestone | Priority | Parent |
|---|---|---|---|---|
| E00 | [#1 — [Epic] M00: Product research and planning](https://github.com/atishay-kasliwal/Atriveo/issues/1) | M00 | high | Epic |
| M00-01 | [#17 — Validate personas, workflows and competitive hypotheses](https://github.com/atishay-kasliwal/Atriveo/issues/17) | M00 | high | #1 |
| M00-02 | [#18 — Approve PRD, feature inventory and release boundaries](https://github.com/atishay-kasliwal/Atriveo/issues/18) | M00 | critical | #1 |
| M00-03 | [#19 — Evaluate open source licenses and dependency compatibility](https://github.com/atishay-kasliwal/Atriveo/issues/19) | M00 | high | #1 |
| M00-04 | [#20 — Confirm Atriveo repository identity and retire the main website](https://github.com/atishay-kasliwal/Atriveo/issues/20) | M00 | high | #1 |
| M00-05 | [#21 — Audit existing GitHub resources and publish the planning backlog](https://github.com/atishay-kasliwal/Atriveo/issues/21) | M00 | high | #1 |
| E01 | [#2 — [Epic] M01: UI and UX design](https://github.com/atishay-kasliwal/Atriveo/issues/2) | M01 | high | Epic |
| M01-01 | [#22 — Explore multiple horizontal workspace concepts](https://github.com/atishay-kasliwal/Atriveo/issues/22) | M01 | high | #2 |
| M01-02 | [#23 — Design content cards, details and management flows](https://github.com/atishay-kasliwal/Atriveo/issues/23) | M01 | high | #2 |
| M01-03 | [#24 — Design themes, typography and native platform adaptations](https://github.com/atishay-kasliwal/Atriveo/issues/24) | M01 | high | #2 |
| M01-04 | [#25 — Design keyboard, screen-reader and internationalized flows](https://github.com/atishay-kasliwal/Atriveo/issues/25) | M01 | high | #2 |
| M01-05 | [#26 — Explore workspace presets and locked vault roadmap states](https://github.com/atishay-kasliwal/Atriveo/issues/26) | M01 | medium | #2 |
| M01-06 | [#27 — Record final design approval](https://github.com/atishay-kasliwal/Atriveo/issues/27) | M01 | critical | #2 |
| E02 | [#3 — [Epic] M02: Technical architecture and security](https://github.com/atishay-kasliwal/Atriveo/issues/3) | M02 | high | Epic |
| M02-01 | [#28 — Compare desktop technology candidates after product and design approval](https://github.com/atishay-kasliwal/Atriveo/issues/28) | M02 | critical | #3 |
| M02-02 | [#29 — Plan architecture and record approved decisions](https://github.com/atishay-kasliwal/Atriveo/issues/29) | M02 | high | #3 |
| M02-03 | [#30 — Threat-model clipboard capture, previews and local storage](https://github.com/atishay-kasliwal/Atriveo/issues/30) | M02 | critical | #3 |
| M02-04 | [#31 — Evaluate secure storage and OS key management](https://github.com/atishay-kasliwal/Atriveo/issues/31) | M02 | high | #3 |
| M02-05 | [#32 — Refine backlog and obtain development readiness approval](https://github.com/atishay-kasliwal/Atriveo/issues/32) | M02 | critical | #3 |
| E03 | [#4 — [Epic] M03: Application foundation](https://github.com/atishay-kasliwal/Atriveo/issues/4) | M03 | high | Epic |
| M03-01 | [#33 — Create approved application foundation and lifecycle](https://github.com/atishay-kasliwal/Atriveo/issues/33) | M03 | high | #4 |
| M03-02 | [#34 — Establish CI, dependency policy and reproducible builds](https://github.com/atishay-kasliwal/Atriveo/issues/34) | M03 | high | #4 |
| M03-03 | [#35 — Implement crash recovery and safe migrations](https://github.com/atishay-kasliwal/Atriveo/issues/35) | M03 | high | #4 |
| E04 | [#5 — [Epic] M04: Clipboard monitoring and storage](https://github.com/atishay-kasliwal/Atriveo/issues/5) | M04 | high | Epic |
| M04-01 | [#36 — Implement global clipboard monitoring and capture queue](https://github.com/atishay-kasliwal/Atriveo/issues/36) | M04 | critical | #5 |
| M04-02 | [#37 — Implement local history persistence and retrieval](https://github.com/atishay-kasliwal/Atriveo/issues/37) | M04 | high | #5 |
| M04-03 | [#38 — Implement duplicate detection policies](https://github.com/atishay-kasliwal/Atriveo/issues/38) | M04 | high | #5 |
| M04-04 | [#39 — Implement retention, expiration and configurable limits](https://github.com/atishay-kasliwal/Atriveo/issues/39) | M04 | high | #5 |
| E05 | [#6 — [Epic] M05: Content classification and categories](https://github.com/atishay-kasliwal/Atriveo/issues/6) | M05 | high | Epic |
| M05-01 | [#40 — Implement classification and manual correction](https://github.com/atishay-kasliwal/Atriveo/issues/40) | M05 | high | #6 |
| M05-02 | [#41 — Implement text capture and reusable editing](https://github.com/atishay-kasliwal/Atriveo/issues/41) | M05 | high | #6 |
| M05-03 | [#42 — Implement code detection and developer content tools](https://github.com/atishay-kasliwal/Atriveo/issues/42) | M05 | high | #6 |
| M05-04 | [#43 — Implement links, bookmarks and optional metadata](https://github.com/atishay-kasliwal/Atriveo/issues/43) | M05 | high | #6 |
| M05-05 | [#44 — Implement images, screenshots and local OCR](https://github.com/atishay-kasliwal/Atriveo/issues/44) | M05 | high | #6 |
| M05-06 | [#45 — Implement colors, conversions and saved palettes](https://github.com/atishay-kasliwal/Atriveo/issues/45) | M05 | medium | #6 |
| M05-07 | [#46 — Implement file references and unavailable-file states](https://github.com/atishay-kasliwal/Atriveo/issues/46) | M05 | high | #6 |
| M05-08 | [#47 — Evaluate optional managed copies of referenced files](https://github.com/atishay-kasliwal/Atriveo/issues/47) | M05 | medium | #6 |
| M05-09 | [#48 — Implement permanent snippets and collections](https://github.com/atishay-kasliwal/Atriveo/issues/48) | M05 | high | #6 |
| E06 | [#7 — [Epic] M06: Customizable workspace](https://github.com/atishay-kasliwal/Atriveo/issues/7) | M06 | high | Epic |
| M06-01 | [#49 — Implement single-row workspace and minimized dock](https://github.com/atishay-kasliwal/Atriveo/issues/49) | M06 | high | #7 |
| M06-02 | [#50 — Implement column order, resizing and layout restoration](https://github.com/atishay-kasliwal/Atriveo/issues/50) | M06 | high | #7 |
| M06-03 | [#51 — Implement narrow-window behavior and workspace presets](https://github.com/atishay-kasliwal/Atriveo/issues/51) | M06 | medium | #7 |
| M06-04 | [#52 — Implement approved themes and content details](https://github.com/atishay-kasliwal/Atriveo/issues/52) | M06 | high | #7 |
| E07 | [#8 — [Epic] M07: Search and productivity tools](https://github.com/atishay-kasliwal/Atriveo/issues/8) | M07 | high | Epic |
| M07-01 | [#53 — Implement universal and category search](https://github.com/atishay-kasliwal/Atriveo/issues/53) | M07 | high | #8 |
| M07-02 | [#54 — Implement pinning, favorites and collection organization](https://github.com/atishay-kasliwal/Atriveo/issues/54) | M07 | high | #8 |
| M07-03 | [#55 — Implement copy, paste and sequential pasting](https://github.com/atishay-kasliwal/Atriveo/issues/55) | M07 | high | #8 |
| M07-04 | [#56 — Implement global shortcuts and keyboard navigation](https://github.com/atishay-kasliwal/Atriveo/issues/56) | M07 | high | #8 |
| M07-05 | [#57 — Implement drag and drop and context menus](https://github.com/atishay-kasliwal/Atriveo/issues/57) | M07 | medium | #8 |
| M07-06 | [#58 — Implement bulk selection, deletion, undo and recovery](https://github.com/atishay-kasliwal/Atriveo/issues/58) | M07 | high | #8 |
| M07-07 | [#59 — Implement import/export, backup and restoration](https://github.com/atishay-kasliwal/Atriveo/issues/59) | M07 | high | #8 |
| E08 | [#9 — [Epic] M08: Privacy and security controls](https://github.com/atishay-kasliwal/Atriveo/issues/9) | M08 | high | Epic |
| M08-01 | [#60 — Implement pre-storage secret signals and sensitive-content safeguards](https://github.com/atishay-kasliwal/Atriveo/issues/60) | M08 | critical | #9 |
| M08-02 | [#61 — Implement application exclusions, pause and private sessions](https://github.com/atishay-kasliwal/Atriveo/issues/61) | M08 | high | #9 |
| M08-03 | [#62 — Implement local data deletion and privacy-safe diagnostics](https://github.com/atishay-kasliwal/Atriveo/issues/62) | M08 | high | #9 |
| M08-04 | [#63 — Enforce offline operation and external-processing consent](https://github.com/atishay-kasliwal/Atriveo/issues/63) | M08 | critical | #9 |
| M08-05 | [#64 — Prepare responsible vulnerability disclosure process](https://github.com/atishay-kasliwal/Atriveo/issues/64) | M08 | high | #9 |
| E09 | [#10 — [Epic] M09: Platform integration](https://github.com/atishay-kasliwal/Atriveo/issues/10) | M09 | high | Epic |
| M09-01 | [#65 — Validate macOS clipboard and integration compatibility](https://github.com/atishay-kasliwal/Atriveo/issues/65) | M09 | high | #10 |
| M09-02 | [#66 — Validate Windows clipboard and integration compatibility](https://github.com/atishay-kasliwal/Atriveo/issues/66) | M09 | high | #10 |
| M09-03 | [#67 — Implement macOS menu bar, startup and permission guidance](https://github.com/atishay-kasliwal/Atriveo/issues/67) | M09 | high | #10 |
| M09-04 | [#68 — Implement Windows tray, startup and permission guidance](https://github.com/atishay-kasliwal/Atriveo/issues/68) | M09 | high | #10 |
| M09-05 | [#69 — Implement secure application update workflow](https://github.com/atishay-kasliwal/Atriveo/issues/69) | M09 | high | #10 |
| E10 | [#11 — [Epic] M10: Testing and performance](https://github.com/atishay-kasliwal/Atriveo/issues/11) | M10 | high | Epic |
| M10-01 | [#70 — Define benchmark protocol and ratify performance budgets](https://github.com/atishay-kasliwal/Atriveo/issues/70) | M10 | high | #11 |
| M10-02 | [#71 — Build unit verification for content and policy logic](https://github.com/atishay-kasliwal/Atriveo/issues/71) | M10 | high | #11 |
| M10-03 | [#72 — Build integration verification for capture and persistence](https://github.com/atishay-kasliwal/Atriveo/issues/72) | M10 | high | #11 |
| M10-04 | [#73 — Build application workflow verification](https://github.com/atishay-kasliwal/Atriveo/issues/73) | M10 | high | #11 |
| M10-05 | [#74 — Validate corruption and unexpected termination recovery](https://github.com/atishay-kasliwal/Atriveo/issues/74) | M10 | high | #11 |
| M10-06 | [#75 — Benchmark large histories and background battery impact](https://github.com/atishay-kasliwal/Atriveo/issues/75) | M10 | high | #11 |
| M10-07 | [#76 — Build security regression and hostile-payload validation](https://github.com/atishay-kasliwal/Atriveo/issues/76) | M10 | critical | #11 |
| M10-08 | [#77 — Validate accessibility and localization](https://github.com/atishay-kasliwal/Atriveo/issues/77) | M10 | high | #11 |
| M10-09 | [#78 — Perform manual macOS release validation](https://github.com/atishay-kasliwal/Atriveo/issues/78) | M10 | high | #11 |
| M10-10 | [#79 — Perform manual Windows release validation](https://github.com/atishay-kasliwal/Atriveo/issues/79) | M10 | high | #11 |
| E11 | [#12 — [Epic] M11: Public beta](https://github.com/atishay-kasliwal/Atriveo/issues/12) | M11 | high | Epic |
| M11-01 | [#80 — Package and sign macOS beta installer](https://github.com/atishay-kasliwal/Atriveo/issues/80) | M11 | high | #12 |
| M11-02 | [#81 — Package and sign Windows beta installer](https://github.com/atishay-kasliwal/Atriveo/issues/81) | M11 | high | #12 |
| M11-03 | [#82 — Establish public beta feedback and triage](https://github.com/atishay-kasliwal/Atriveo/issues/82) | M11 | medium | #12 |
| M11-04 | [#83 — Publish beta installation and recovery documentation](https://github.com/atishay-kasliwal/Atriveo/issues/83) | M11 | high | #12 |
| E12 | [#13 — [Epic] M12: Version 1.0 release](https://github.com/atishay-kasliwal/Atriveo/issues/13) | M12 | high | Epic |
| M12-01 | [#84 — Verify v1 release readiness and feature coverage](https://github.com/atishay-kasliwal/Atriveo/issues/84) | M12 | critical | #13 |
| M12-02 | [#85 — Automate signed releases and changelog publication](https://github.com/atishay-kasliwal/Atriveo/issues/85) | M12 | high | #13 |
| M12-03 | [#86 — Prepare professional README, screenshots and animated demo](https://github.com/atishay-kasliwal/Atriveo/issues/86) | M12 | high | #13 |
| M12-04 | [#87 — Plan Homebrew distribution](https://github.com/atishay-kasliwal/Atriveo/issues/87) | M12 | medium | #13 |
| M12-05 | [#88 — Plan Windows package manager distribution](https://github.com/atishay-kasliwal/Atriveo/issues/88) | M12 | medium | #13 |
| M12-06 | [#89 — Plan ethical public launch and repository discoverability](https://github.com/atishay-kasliwal/Atriveo/issues/89) | M12 | medium | #13 |
| E13 | [#14 — [Epic] M13: Secure credential vault](https://github.com/atishay-kasliwal/Atriveo/issues/14) | M13 | high | Epic |
| M13-01 | [#90 — Independently review vault threat model and security requirements](https://github.com/atishay-kasliwal/Atriveo/issues/90) | M13 | critical | #14 |
| M13-02 | [#91 — Review vault encryption and key lifecycle architecture](https://github.com/atishay-kasliwal/Atriveo/issues/91) | M13 | critical | #14 |
| M13-03 | [#92 — Implement isolated encrypted credential vault after review](https://github.com/atishay-kasliwal/Atriveo/issues/92) | M13 | high | #14 |
| M13-04 | [#93 — Validate vault import/export, recovery and security regression](https://github.com/atishay-kasliwal/Atriveo/issues/93) | M13 | high | #14 |
| E14 | [#15 — [Epic] M14: Synchronization and advanced integrations](https://github.com/atishay-kasliwal/Atriveo/issues/15) | M14 | high | Epic |
| M14-01 | [#94 — Research optional encrypted synchronization](https://github.com/atishay-kasliwal/Atriveo/issues/94) | M14 | low | #15 |
| M14-02 | [#95 — Research local semantic search and optional local AI](https://github.com/atishay-kasliwal/Atriveo/issues/95) | M14 | low | #15 |
| M14-03 | [#96 — Plan browser extensions and password autofill](https://github.com/atishay-kasliwal/Atriveo/issues/96) | M14 | low | #15 |
| M14-04 | [#97 — Plan authorized selected-content MCP integration](https://github.com/atishay-kasliwal/Atriveo/issues/97) | M14 | low | #15 |
| M14-05 | [#98 — Evaluate mobile companion and Linux support](https://github.com/atishay-kasliwal/Atriveo/issues/98) | M14 | low | #15 |
| E15 | [#16 — [Epic] M15: Community ecosystem](https://github.com/atishay-kasliwal/Atriveo/issues/16) | M15 | high | Epic |
| M15-01 | [#99 — Publish contributor guide, onboarding and architecture docs](https://github.com/atishay-kasliwal/Atriveo/issues/99) | M15 | medium | #16 |
| M15-02 | [#100 — Establish code of conduct, PR template and community roadmap](https://github.com/atishay-kasliwal/Atriveo/issues/100) | M15 | medium | #16 |
| M15-03 | [#101 — Design community extension boundaries and example extensions](https://github.com/atishay-kasliwal/Atriveo/issues/101) | M15 | low | #16 |
| M15-04 | [#102 — Plan custom categories, transformations and developer utilities](https://github.com/atishay-kasliwal/Atriveo/issues/102) | M15 | low | #16 |
| M15-05 | [#103 — Plan advanced text expansion, placeholders and variables](https://github.com/atishay-kasliwal/Atriveo/issues/103) | M15 | low | #16 |
| M15-06 | [#104 — Curate verified good-first-issue and help-wanted opportunities](https://github.com/atishay-kasliwal/Atriveo/issues/104) | M15 | low | #16 |

## Storage and flowchart planning update

Added flowchart.md with everyday workflow, local storage, approval gates and plan-change diagrams. Updated 13 existing issues with concrete storage/governance acceptance criteria; no duplicate issues, milestones or labels were created. AGENTS.md and the PR template require chart review and coordinated updates whenever the plan changes. The requirement inventory now maps 309 requirements. Concrete storage and language choices remain candidates. This update does not approve application development.

## Issue-first contribution policy

Governance work is tracked under existing #100, #99 and #34; no new issues were created. CONTRIBUTING.md, a planned-work issue form, CODEOWNERS and the expanded PR checklist are proposed through an issue-numbered branch and linked PR. The chart, instructions and inventories are updated together. The PR records verified branch-protection/settings evidence and remains open for owner review; it does not close the broader conduct/onboarding/CI issues. Current required CI checks remain empty because no workflow exists. The solo-maintainer phase uses recorded owner review and zero required independent approvals; add an independent approval requirement when an eligible reviewer is appointed.

Policy changes are proposed in [governance PR #105](https://github.com/atishay-kasliwal/Atriveo/pull/105). See [verified settings and review status](contribution-policy-status.md). Main remains unchanged; the PR is intentionally unmerged pending owner authorization.

## UI research review package

Owner product approval is recorded in #18, which is closed as completed. The owner authorized deep Copy Haste UI research under #22. The review package contains an end-to-end report, three original layout concepts, a narrow-window/one-through-eight study, rendered PNGs, source register and review checklist. Existing #2 and #22–#27 are refined; no duplicate issues are created. The design epic now depends directly on approved #18, preserving the final design/development gates. Research remains open for owner review and does not approve production UI or the stack.

## UI material revision

Owner feedback requested a more premium/cozy Apple-like tinted-glass feel. Existing PR #106 is revised with warm/smoked concepts and a glass/opaque comparison, keeping the same issue-first process and commit identity. Existing #22/#24/#25/#65/#66 receive material, accessibility and platform criteria. No new issue, production code, native glass implementation or final approval is claimed.

## Twelve-direction exploration

The owner requested broader experimentation before final design selection. Existing #22/#24 and PR #106 now contain twelve original visual recipes, individual SVG/PNG boards and a numbered comparison sheet. Existing #25 tracks accessibility validation of shortlisted directions. No duplicate issues, native implementation or final design approval is claimed. The flowchart now includes shortlisting and matched-theme refinement.

## Selected direction and bottom-rail refinement

Owner selected 01 for light, 02 for dark and the integrated bottom treatment from 04/06. Existing #22/#24 and PR #106 record the selection. A matched pair and review sheet replace the floating pill with a full-width separator/left-aligned category rail. Starting-direction selection is recorded separately from pending final design/development approval; no new issues or production code were created.

## Stack approval — 2026-12-10

Owner accepted the recommended stack; ADR 0001 and the approval register, flowchart, PRD, roadmap and manifest now record the baseline. Current scope is documentation/architecture planning, with issue #28 retained open until its remaining comparison/platform evidence is satisfied. No production code or native performance evidence is claimed. GitHub publication must be verified separately.

## Architecture/security planning revision — 2026-12-10

Prepared eight architecture/security documents including two proposed ADRs, refined 26 existing issues without creating duplicate issues or changing native blockers, and synchronized flowchart, PRD, roadmap, risks, manifest and inventories. This is a proposal for review; native tests, benchmarks and independent audit have not occurred. Actual GitHub publication and verification results are reported in the linked PR rather than assumed by this local record. No production application code was written.

## Architecture acceptance and readiness refinement — 2026-12-10

Owner accepted architecture direction and selected Apache-2.0. Added official license, a readiness report, refined first-slice scope, 57 relative complexity estimates, direct dependency intake, compile-only platform evidence and a public dependency audit. Audited all 104 issues/148 native blocker links: no mismatches or cycles; no native relationships changed. Twelve existing issues refined; no new issues or production application code.

The owner approved normal GitHub merge committer metadata while preserving Gmail authorship and excluding assistant signatures. Policy correction published on #105 and synchronized through stacked branches. Previously authorized #105 squash merge failed: GitHub returned “Invalid email address” for requested authorEmail. Verified #105 open/main unchanged; no alternate email or protection bypass. The account email endpoint was unavailable with these credentials. [Failure record](https://github.com/atishay-kasliwal/Atriveo/pull/105#issuecomment-7610978174). Application development and remaining PR merges are not authorized by this report.

## Owner identity clarification and resolved policy merge

The owner permitted normal GitHub account identity for merges while prohibiting assistant signatures. Updated contribution rules and synchronized them across PRs #105–#109. Previously authorized PR #105 was squash-merged at 8e2af9c9d5e8c9891134a4708977399774b93aeb; read back main, merged PR and actual commit author account atishay-kasliwal / Atishay Kasliwal. Verified one parent and no assistant attribution or co-author trailer. The earlier Invalid email address error is resolved; no forced rejected email, unrelated identity or protection bypass was used. Authored branch commits retain both Gmail identities. No later PR or application development was authorized or merged.

Issue #100 was observed closed by the owner account during integration. This change updated its description only and preserved that state; it did not close or reopen the issue. Remaining onboarding/CI work stays tracked separately.
