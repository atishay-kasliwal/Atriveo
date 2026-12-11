# How Atriveo works

Status: product scope approved; detailed interface/data-flow choices remain proposals. Version 0.3, 2026-12-10 (America/Chicago). This chart describes the plan; it does not approve a stack, production UI or application development. Seven functional categories are planned for v1. The credential vault remains future scope.

## The everyday workflow

```mermaid
flowchart TD
    A[You copy something] --> B{Privacy check}
    B -->|Paused, excluded or recognized secret| C[Discard without saving]
    B -->|Allowed| D{Private session?}
    D -->|Yes| E[Temporary session memory only]
    E --> F[Use during this session]
    F --> G[Clear when the session ends]
    D -->|No| H[Identify the content category]
    H --> I[Save to local history]
    I --> J[Show cards in your chosen columns]
    I --> K[Build local search and previews]
    K --> J
    J --> L[Search, edit, pin or save a snippet]
    L --> M[Copy or paste when you need it]
```

In plain language: **copy → check privacy → organize locally → find it → reuse it**. Recognized secrets and excluded content never reach app persistence. Detection cannot identify every unmarked password. Private sessions must not write content to app databases, attachments, indexes, caches or logs; OS swap/crash-dump exposure and cleanup limitations need security review. Recopying an item must not create an endless capture loop.

The seven categories are text, code, links, images, colors, files and snippets. Expanded categories stay in one horizontal row; hidden categories remain accessible in the bottom dock. Each expanded column scrolls vertically. Global search and category search use the same eligible local content.

## Where information goes

```mermaid
flowchart TD
    A[Content passes privacy checks] --> B[Local storage service]
    B --> C[History and item metadata]
    B --> D[Large images and attachments]
    B --> E[Workspace layout and settings]
    C --> F[Local search index]
    D --> G[Local OCR and thumbnails]
    G --> F
    C --> H[Consistent backup snapshot]
    D --> H
    E --> H
    I[Retention or explicit deletion] --> J[Remove selected records and owned attachments]
    J --> K[Remove related OCR, indexes, caches and recovery entries]
    V[Future vault: manual credential entry only] --> W[Independent encrypted storage and keys]
```

The database and attachment folders form one logical dataset. An interrupted write must not leave an item pointing at a missing attachment. Backups must capture a consistent database/attachment set. Deleting an external file reference must not delete the user's original file. Privacy purge must bypass undo and state the limits of OS backups, SSD erasure and exported copies.

**Candidate technologies, awaiting evaluation:** Rust core; TypeScript interface; Tauri desktop framework; SQLite for records/settings; FTS5 for local text search; app-managed files for large payloads; SQLCipher Community and established attachment encryption as options for at-rest protection. SQLite encryption alone does not encrypt separate attachments. No server, cloud database or account is required for core use. These are candidates, not approved architecture.

External link metadata defaults off. A future optional request must show what is sent and require consent; it cannot bypass the privacy check. The future vault has no automatic-capture path from ordinary clipboard history, and its contents never join ordinary search or backups. Vault design requires independent security reviews.

## How we move from planning to a release

```mermaid
flowchart TD
    A[Research, PRD and GitHub backlog] --> B{Product approval}
    B -->|Approved| C[Explore multiple UI concepts]
    C --> D{Final design approval}
    D -->|Approved| E[Evaluate platforms and technology candidates]
    E --> F{Stack approval}
    F -->|Approved| G[Architecture, security and backlog refinement]
    G --> H{Explicit development readiness approval}
    H -->|Approved| I[Application development]
    I --> J[macOS and Windows testing and performance validation]
    J --> K[Public beta]
    K --> L[Version 1.0 release]
    style C fill:#EEF1F8,stroke:#315DDC
```

**Current position:** product scope approved under #18; UI research and three concept studies are prepared for review under #22. Final design approval, stack approval and explicit development readiness approval remain pending. Discussion of a technology candidate does not advance an approval gate. At every approval node, absence of approval means dependent work stays blocked. Vault and advanced integrations run as separately approved future tracks and never become prerequisites for v1.

## The change rule

```mermaid
flowchart LR
    A[Propose a plan change] --> B[Update affected chart and explanation]
    B --> C[Update PRD, roadmap and decision record as needed]
    C --> D[Update existing issues, inventory and dependencies]
    D --> E[Obtain any newly required approval]
    E --> F[Verify alignment before dependent work]
```

Read this chart before starting a task. Follow the current approved flow and approval gates. Whenever behavior, storage, privacy, security boundaries, scope, milestones or dependencies change, update the affected chart and explanation in the same documentation change; update related requirements, issues and inventories as part of that change. Mark proposals clearly. Record approved architecture choices in ADRs when that stage is authorized.

If the chart was reviewed and no diagram change is needed, state why in the pull request or issue. A chart cannot grant approval or override an approved requirement. Resolve inconsistencies before dependent implementation; obtain owner approval when the affected gate requires it. Changes to the plan must not be left only in chat.

## Every change follows an issue and PR

```mermaid
flowchart TD
    A[Find or create the tracking issue] --> B[Confirm scope, blockers and approval gates]
    B --> C[Create an issue-numbered branch]
    C --> D[Open a linked draft PR]
    D --> E[Verify the change and update charts and docs]
    E --> F[Mark ready and record review]
    F --> G{Changes requested?}
    G -->|Yes| H[Add corrections and rerun affected checks]
    H --> E
    G -->|No| I{Owner authorizes merge and all gates pass?}
    I -->|No| F
    I -->|Yes| J[Squash merge through the PR]
    J --> K[Verify main and update issue status]
    K --> L{Full acceptance criteria satisfied?}
    L -->|Yes| M[Close the issue]
    L -->|No| N[Record remaining work and keep issue open]
```

This applies to docs, diagrams, research, configuration, dependencies, CI and releases as well as application work. Repository administration changes are tracked in an issue and described with before/after evidence in the related PR. No direct pushes to main and no automatic merging. The solo-maintainer phase uses explicit recorded owner review; authors cannot approve their own PR. Require independent GitHub approval once an eligible reviewer is appointed, and preserve the vault's independent-review gate throughout.

The existing plan-change flow now takes place on an issue branch and is published through this PR cycle. A PR merge cannot silently grant product/design/stack/development approval. See [CONTRIBUTING.md](../../CONTRIBUTING.md), [#100](https://github.com/atishay-kasliwal/Atriveo/issues/100), [#99](https://github.com/atishay-kasliwal/Atriveo/issues/99) and [#34](https://github.com/atishay-kasliwal/Atriveo/issues/34). Governance additions are proposed in the linked PR until merged; verified branch settings are recorded there.

## Related planning issues

- Product approval and diagram review: [#18](https://github.com/atishay-kasliwal/Atriveo/issues/18)
- Architecture and ongoing chart maintenance: [#29](https://github.com/atishay-kasliwal/Atriveo/issues/29)
- Stack comparison: [#28](https://github.com/atishay-kasliwal/Atriveo/issues/28)
- Secure local storage and keys: [#31](https://github.com/atishay-kasliwal/Atriveo/issues/31)
- Final readiness and chart consistency: [#32](https://github.com/atishay-kasliwal/Atriveo/issues/32)
- History and attachment persistence: [#37](https://github.com/atishay-kasliwal/Atriveo/issues/37)
- Retention: [#39](https://github.com/atishay-kasliwal/Atriveo/issues/39)
- Search: [#53](https://github.com/atishay-kasliwal/Atriveo/issues/53)
- Backup and restore: [#59](https://github.com/atishay-kasliwal/Atriveo/issues/59)
- Private sessions: [#61](https://github.com/atishay-kasliwal/Atriveo/issues/61)
- Deletion and derived data: [#62](https://github.com/atishay-kasliwal/Atriveo/issues/62)
- Independent vault encryption review: [#91](https://github.com/atishay-kasliwal/Atriveo/issues/91)

References for candidate evaluation: [SQLite local application storage](https://www.sqlite.org/whentouse.html), [FTS5](https://www.sqlite.org/fts5.html), [consistent SQLite backups](https://www.sqlite.org/backup.html), [SQLCipher Community](https://www.zetetic.net/sqlcipher/), [Tauri](https://v2.tauri.app/start/).

## UI research and design-review loop

```mermaid
flowchart LR
    A[Product scope approved in issue 18] --> B[Explore twelve original visual directions]
    B --> C[Review end-to-end document and static boards]
    C --> D[Record owner feedback in issue and PR]
    D --> E[Refine selected direction and validate prototype]
    E --> F{Explicit final design approval in issue 27?}
    F -->|No| D
    F -->|Yes| G[Begin authorized stack evaluation]
```

The [UI/UX research package](../design/README.md) documents the reference evidence, original concepts, journeys, state rules and remaining tests. Static boards are design artifacts; they do not authorize production UI. Research acceptance is separate from final design approval. Keep this loop, issues #22–#27 and the review checklist synchronized.

## Proposed appearance-material choice

```mermaid
flowchart TD
    A[Choose light or dark appearance] --> B{Reduce transparency or increase contrast?}
    B -->|Yes| C[Use an opaque readable treatment]
    B -->|No| D{Supported material and acceptable rendering cost?}
    D -->|Yes| E[Restrained tinted navigation and satin content]
    D -->|No| C
    C --> F[Same category layout, dock, actions and keyboard access]
    E --> F
```

Revision 2 explores the owner's [warm tinted-glass direction](../design/material-direction.md) under #22/#24. Native macOS/Windows effects and power behavior remain feasibility work under #65/#66. Never add desktop capture or screen-recording permission merely for the visual finish. This appearance loop is proposed and does not change clipboard privacy/data flow or grant final design/development approval.

## Broader visual exploration before selection

```mermaid
flowchart LR
    A[Compare twelve visual recipes] --> B[Owner selects Pearl light and Smoked dark with integrated footer]
    B --> C[Refine and compare in matched themes and window sizes]
    C --> D[Validate interaction, accessibility and privacy states]
    D --> E{Explicit final design approval in issue 27?}
    E -->|No| B
    E -->|Yes| F[Proceed through the stack and architecture gates]
```

The twelve experiments led to the [selected Pearl/Smoked theme pair](../design/selected/README.md) and the integrated footer rail from 04/06. All studies preserve the single horizontal workspace and minimized dock. Clipboard data/privacy flow is unchanged; no direction is final and no production UI is authorized.

## Selected footer refinement

Pearl Glass is the selected light direction and Smoked Glass the selected dark direction. Both use the full-width integrated footer from experiments 04/06: separator and left-aligned minimized categories, with the same restore/overflow/keyboard behavior. The twelve-experiment shortlist step is complete by owner selection; refine and validate this pair before #27. No clipboard data/privacy-flow change or production authorization is implied.
