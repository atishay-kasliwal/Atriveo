# Atriveo roadmap and approval gates

Status: proposed, no dates committed. Product scope is approved in #18 and M01 UI research/exploration is active. Remaining M00 follow-ups remain tracked. The selected visual design and stack baseline are owner approved; architecture direction is accepted; runtime evidence and development readiness remain open.

| Milestone | Dependency | Exit evidence |
|---|---|---|
| M00: Product research and planning | None | Explicit product approval before M01 |
| M01: UI and UX design | M00 | Explicit final design approval before stack evaluation |
| M02: Technical architecture and security | M00, M01 | Stack approval, architecture/security review, refined backlog and explicit development readiness approval |
| M03: Application foundation | M02 | Verified child acceptance evidence |
| M04: Clipboard monitoring and storage | M03, M08, M09 | Verified child acceptance evidence |
| M05: Content classification and categories | M04 | Verified child acceptance evidence |
| M06: Customizable workspace | M05 | Verified child acceptance evidence |
| M07: Search and productivity tools | M04, M06, M09 | Verified child acceptance evidence |
| M08: Privacy and security controls | M02, M03 | Verified child acceptance evidence |
| M09: Platform integration | M02, M03 | Verified child acceptance evidence |
| M10: Testing and performance | M04, M05, M06, M07, M08, M09 | Verified child acceptance evidence |
| M11: Public beta | M10 | Verified child acceptance evidence |
| M12: Version 1.0 release | M11 | Verified child acceptance evidence |
| M13: Secure credential vault | M02 | Independent vault reviews before implementation; never blocks v1 |
| M14: Synchronization and advanced integrations | M02 | Verified child acceptance evidence |
| M15: Community ecosystem | M00 | Verified child acceptance evidence |

The mandated sequence is product research → GitHub backlog → UI exploration → design approval → stack evaluation → architecture/security → backlog refinement → explicit development readiness approval → application development → validation and launch. Milestones organize delivery, not permission to bypass this sequence.

M03–M09 implementation can be scheduled in parallel only after the M02 gate; the dependency graph in backlog.json sequences security/platform foundations before capture. Security research and platform feasibility precede capture. M10 benchmark/test design is planned before implementation, execution follows implemented features. M11 requires both platform validations; M12 requires beta evidence and closure of critical issues. M13–M15 are separate future tracks, not prerequisites for M12. Product/UX research for those tracks does not authorize code.

Proposed Project board: Backlog, Needs decision, Ready, In progress, In review, Done. Fields: Milestone, Priority, Platform, Type, Gate, Parent, Dependencies. Initially all implementation cards are Backlog/blocked; planning cards may be In progress. Use native sub-issues and blocking links if supported, with body links as portable fallback. Do not invent milestone dependency API relationships: document them in milestone descriptions and this roadmap.

Platform feasibility research (#65/#66) and benchmark protocol planning (#70) may run after design approval and before development readiness. Production integration and benchmark execution remain behind that approval gate. Actual Project fields are Status, Priority, native Milestone, Labels, Repository, Parent issue and Sub-issues progress; labels carry platform/type and native blockers carry dependencies. Additional custom fields remain optional.

## Flowchart alignment

Use [flowchart.md](flowchart.md) as the visual guide. Update it alongside any change to stages, dependencies, data flow or approval gates; keep native GitHub relationships and backlog.json consistent. The diagram cannot waive required approvals.

## Contribution workflow

Every change is tracked in an issue and published on a branch through a linked PR, verification, review and explicit owner merge authorization. Follow [CONTRIBUTING.md](../../CONTRIBUTING.md) and the corresponding flowchart. These contribution rules do not waive the existing stage approvals. Repository settings changes also require issue/PR evidence.

The M01 research gate is the explicit product approval in #18. The design epic now records that direct native blocker. Review the [UI/UX report](../design/ui-ux-research.md) and [approval register](approvals.md); research review does not authorize final design or production code.

M01 revision 2 adds a [tinted-glass material study](../design/material-direction.md) and reduced-transparency comparison. Review the visual direction under #22/#24; retain accessibility validation #25 and platform feasibility #65/#66 before selecting native effects. Final design approval remains #27.

## Broader visual review

The owner requested 10–15 different experiments before finalization. [Twelve original directions](../design/experiments/README.md) now vary material, tint, geometry, typography, card treatment and density while retaining the required workspace behavior. The owner selected and approved the revised Pearl/Smoked pair; retain remaining interaction/accessibility/platform validation.

## Selected theme pair

The owner selected [Pearl Glass light and Smoked Glass dark](../design/selected/README.md) with the integrated full-width bottom rail from experiments 04/06. Theme switching preserves layout and actions; platform chrome is independent of theme. The revised visual pair is owner approved; component/state, accessibility and platform validation remains outstanding.

## Stack approval handoff

Owner accepted Tauri 2 / Rust / React+TypeScript / SQLite+FTS5 / app-managed attachments on 2026-12-10; see [ADR 0001](../architecture/decisions/0001-desktop-stack.md). Current stage: M02 architecture/security and backlog refinement. Outstanding interactive/accessibility/platform design validation is not claimed complete. No application development before #32 approval.

## Architecture/security review handoff

[Proposed system/storage/threat/platform plans](../architecture/README.md) and [verification/readiness checklist](../architecture/verification-readiness.md) refine M02 and existing implementation/test issues. Existing native blocker relationships are unchanged. ADR 0002/0003 require review; no development, cryptographic dependency or platform-validation completion is implied. Implementation slices follow milestone dependencies after explicit #32 approval.

## Backlog refinement and readiness review

Owner accepted architecture/security directions and the Apache-2.0 license. The [readiness review](readiness-review.md) proposes #33/#34 foundation scope with synthetic content before later feature evidence. [Implementation backlog](implementation-backlog.md) sizes existing work without dates, preserves the native dependency graph and identifies proposed defaults. All application work remains blocked pending explicit scoped readiness authorization under #32. Policy #105 was merged after owner clarification of normal GitHub account identity; its former email blocker is resolved. Later PRs remain open.

## Credential manager milestones (scope accepted 2026-12-11)

Proposed on 2026-12-11 under #124; the owner accepted the scope the same day. These milestones exist on GitHub to organize the backlog. They are future tracks and never block M12. Every implementation issue in them is labeled `blocked`.

| Milestone | Dependency | Exit evidence |
|---|---|---|
| M13: Secure credential vault (existing, expanded) | M02 | Research, licensing and feasibility (Epic 1); ADR 0005; threat model; independent reviews #90/#91; credential UI approval; shared vault core (Epic 2) |
| M16: Password manager | M13 | Desktop password features, encrypted backup and restore, leakage tests |
| M17: Browser extension and autofill | M16, #96 | Extension on supported browsers, pairing, origin validation, autofill, passkeys, hostile-page tests |
| M18: Developer secrets manager | M13 (can run alongside M16) | API key storage, detection, providers, environments, `.env`, expiry and rotation |
| M19: Developer integrations | M18, #97 | CLI, injection, shell, VS Code/Cursor, agent and MCP access, integration security tests |
| M20: Credential import and synchronization | M16, M18, #94 | Chrome/Firefox/Bitwarden imports, import fuzzing, optional encrypted sync |
| M21: Credential security validation | Milestones being released | Penetration test and independent sign-off for each release phase |

Proposed release phases: (1) desktop password manager, M13 + M16 + M21; (2) developer secrets manager, M18 + M21; (3) browser extension, M17 + M21; (4) developer integrations, M19 + M21; (5) imports and sync, M20 + M21. The owner may reorder phases. See the [credential manager plan](credential-manager/README.md) and the proposed gates chart in [flowchart.md](flowchart.md).
