# How Atriveo works

Status: product scope approved; detailed interface/data-flow choices remain proposals. Version 0.5, 2026-12-10 (America/Chicago). The selected visual design and stack are owner approved; architecture direction is owner accepted; readiness refinement does not authorize development. Seven functional categories are planned for v1. The credential vault remains future scope.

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
    L --> M[Copy when you need it]
    L --> P{Paste: is the named app back in front?}
    P -->|Yes| Q[Paste once into that app]
    P -->|No| R[Paste nothing and explain]
```

In plain language: **copy → check privacy → organize locally → find it → reuse it**. Recognized secrets and excluded content never reach app persistence. Detection cannot identify every unmarked password. Private sessions must not write content to app databases, attachments, indexes, caches or logs; OS swap/crash-dump exposure and cleanup limitations need security review. Recopying an item must not create an endless capture loop. Direct paste and the paste queue go only to the app named on the button; see [direct paste](../architecture/direct-paste.md).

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
    V[Future vault: manual entry, or user-confirmed save of a detected credential] --> W[Independent encrypted storage and keys]
```

The database and attachment folders form one logical dataset. An interrupted write must not leave an item pointing at a missing attachment. Backups must capture a consistent database/attachment set. Deleting an external file reference must not delete the user's original file. Privacy purge must bypass undo and state the limits of OS backups, SSD erasure and exported copies.

**Approved stack baseline:** Tauri 2; Rust core; React/TypeScript interface; SQLite/FTS5 for records and text search; app-managed local files for large payloads. [ADR 0001](../architecture/decisions/0001-desktop-stack.md) records owner approval and tradeoffs. Encryption, attachment consistency, key protection, native APIs and exact libraries remain architecture decisions. SQLite alone does not encrypt the dataset. Core use requires no server, cloud database or account.

External link metadata defaults off. A future optional request must show what is sent and require consent; it cannot bypass the privacy check. The future vault has no automatic-capture path from ordinary clipboard history, and its contents never join ordinary search or backups. Owner decision D17 (2026-12-11) allows an optional, user-confirmed prompt to save a detected credential, held in memory only; see the credential sections below. Vault design requires independent security reviews.

### Backup and restore (#59)

```mermaid
flowchart TD
    A[Back up: choose a passphrase and a place] --> B[Snapshot of records plus a hold on their attachments]
    B --> C[Write one encrypted file beside the destination]
    C --> D{Reads back correctly?}
    D -->|No| E[Remove it; any earlier backup is untouched]
    D -->|Yes| F[Rename into place]
    P[Privacy purge or private session starts] --> E
    G[Restore: passphrase and file] --> H{Passphrase, format and contents valid?}
    H -->|No| I[Say why; current history unchanged]
    H -->|Yes| J[Build a new history with new keys]
    J --> K[Switch to it in one step]
    K --> L[Keep the earlier history until the user switches back or deletes it]
```

A backup never holds this device's keys, private sessions, deleted items or vault data. Restoring replaces what is shown but never overwrites the earlier history. Merging a backup into the current history and plain-text export of selected items are not built yet. Details: [history storage](../architecture/history-storage.md#backup-and-restore-59).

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
    style H fill:#EEF1F8,stroke:#315DDC
```

**Current position:** product scope approved under #18; the owner approved the revised Pearl light / Smoked dark visual design with integrated footer on 2026-12-10. The owner approved the stack under #28 on 2026-12-10; proceed to architecture/security and backlog refinement under #29–#32. Interactive, accessibility and platform validation remain outstanding; architecture direction is owner accepted, and explicit scoped development readiness approval is still required. Vault and advanced integrations remain separate future tracks.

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

The twelve experiments led to the [selected Pearl/Smoked theme pair](../design/selected/README.md) and the integrated footer rail from 04/06. All studies preserve the single horizontal workspace and minimized dock. Clipboard data/privacy flow is unchanged; the selected visual direction is owner approved; no application development is authorized.

## Selected footer refinement

Pearl Glass is the selected light direction and Smoked Glass the selected dark direction. Both use the full-width integrated footer from experiments 04/06: separator and left-aligned minimized categories, with the same restore/overflow/keyboard behavior. The twelve-experiment shortlist step is complete by owner selection; the owner has approved this revised pair; record that decision under #27 and retain outstanding validation. No clipboard data/privacy-flow change or production authorization is implied.

## Approved stack handoff

Owner approval advances the project from stack evaluation to architecture/security planning. The data-flow charts retain logical services rather than unapproved schemas or encryption. Platform feasibility, threat modeling, storage/key design and refined acceptance criteria precede #32 development readiness approval. No application implementation is authorized.

## Proposed protected-storage publication and recovery

```mermaid
flowchart TD
    A[Eligible normal content and unlocked keys] --> B[Encrypt payload in private staging]
    B --> C[Finish and flush immutable blob]
    C --> D[Rename to final owned location]
    D --> E{Privacy generation still valid?}
    E -->|No| F[Discard and reconcile unreferenced blob]
    E -->|Yes| G[Commit records and FTS references in one transaction]
    G --> H[Publish item and queue bounded derived work]
    R[Restart after interruption] --> S[Validate keys and dataset]
    S --> T[Resume purge and reconcile owned blobs]
    T --> U{Usable consistent dataset?}
    U -->|Yes| V[Enable capture]
    U -->|No| W[Stop capture and show recovery without overwriting data]
```

The [architecture/security package](../architecture/README.md) proposes encrypted ordinary history, authenticated external payloads and OS-protected keys. SQLite and filesystem publication are not one atomic transaction: recovery explicitly handles orphan/missing blobs. Private sessions bypass all persistent staging, indexes and backup. A generation barrier prevents late jobs after pause/private/lock/purge. Backup pins a consistent snapshot and immutable blob set; portable encryption and staged restore are detailed in the storage plan. The owner accepted these directions under #29–#31; bindings/build/runtime evidence and #32 readiness approval remain pending. No native validation or crypto implementation is claimed.

## Readiness and first development scope

```mermaid
flowchart TD
    A[Architecture direction accepted] --> B[Refine existing backlog and verify native blockers]
    B --> C[Review readiness report and first-slice scope]
    C --> D{Explicit owner development authorization?}
    D -->|No| E[Keep application work blocked]
    D -->|Scoped foundation approval| F[Foundation and real build checks: issues 33 and 34]
    F --> G[Resolve platform and storage evidence before live capture]
    G --> H[Feature implementation with security and recovery tests]
    H --> I[Both-platform release validation and signed beta]
```

The [readiness report](readiness-review.md) proposed a limited foundation authorization with synthetic content. The owner granted it for #33/#34 only on 2026-12-11 ([recorded in #32](https://github.com/atishay-kasliwal/Atriveo/issues/32#issuecomment-7611401784)); clipboard capture, persistent payloads and the vault remain unauthorized. Keep full issue dependencies intact. Unexecuted feature/installer tests remain explicit feature/release gates rather than falsely completed checks. Apache-2.0 is owner selected. Authored commits keep both Gmail identities; owner-approved normal GitHub account merge identity and GitHub committer metadata are permitted, with no assistant signatures. Policy PR #105 is merged; the earlier forced-email failure is resolved. Other PRs remain open. No diagram edit substitutes for readiness or merge authorization.

Identity clarification review: lifecycle and storage Mermaid nodes are unchanged because this correction changes commit/merge metadata policy only. The contribution workflow still requires issues, PRs, verification and owner-authorized merges. Application readiness approval remains pending.

## Credential manager expansion (scope accepted 2026-12-11)

Status: **scope accepted; D17 and D18 approved** ([owner decision on #124](https://github.com/atishay-kasliwal/Atriveo/issues/124#issuecomment-7643796605)). The owner asked on 2026-12-11 for a plan to add a password manager and a developer secrets manager (#124). The detected-secret chart below reflects approved decision D17. The access and gate charts remain proposals until ADR 0005 is approved. None of these charts grants design, stack, security or development approval, and the independent vault reviews (#90, #91) are still required before implementation. Details: [credential manager plan](credential-manager/README.md) and [proposed security architecture](credential-manager/security-architecture.md).

### Where credential data would go

```mermaid
flowchart TD
    A[You copy something] --> B{Local credential detection}
    B -->|No match| C[Existing privacy check and history flow]
    B -->|Likely credential| D[Excluded from ordinary history]
    D --> E{Prompt on, high-confidence match and not concealed by another app?}
    E -->|No| F[Discard]
    E -->|Yes| G[Hold in memory and ask you]
    G -->|Save| H[Unlock vault, then save]
    G -->|Ignore or timeout| F
    I[You add a password, note or API key yourself] --> H
    H --> J[Isolated encrypted vault with its own keys]
    J --> K[Encrypted vault backup, never with history]
    J -.->|Optional, off by default| L[End-to-end encrypted device sync]
```

In plain language: **detected secrets never reach ordinary history.** Proposed in ADR 0005 (#140): the prompt appears only for high-confidence matches and never for copies that another password manager marked as concealed or transient. If you turn on the save prompt, Atriveo holds the value in memory for a short time and asks whether to save it. Nothing is ever saved automatically. The owner approved this user-confirmed prompt (decision D17), so the "Where information goes" chart and the PRD were updated in the same change. Detection misses some secrets, so pause, exclusions and private sessions (#61) stay necessary.

### Who can ask the vault for a secret

```mermaid
flowchart LR
    X[Browser extension] --> P[Paired local connection]
    Y[CLI and terminal] --> P
    Z[VS Code and Cursor] --> P
    W[AI agents through MCP] --> P
    P --> Q{Vault unlocked and client allowed?}
    Q -->|No| R[Ask you in the desktop app]
    R -->|Deny| S[Refuse]
    R -->|Allow| T[Fill, inject or show metadata]
    Q -->|Yes| T
    T --> U[Record who asked and when, without the secret]
```

Every client must be paired and every request is checked by the desktop app. Browser fills only go to the exact site the login belongs to. AI agents get secrets injected into the commands they run, so the values do not enter the model's context. Locking the vault ends every grant.

### Proposed credential programme gates

```mermaid
flowchart TD
    A[Research, licensing and platform feasibility: Epic 1] --> B{Owner approves scope and D17: done 2026-12-11}
    B --> C[Architecture ADR 0005 and threat model V8-01]
    C --> D{Independent reviews 90 and 91}
    D --> E[Credential UI design: Epic 7]
    E --> F{Final credential UI approval V7-08}
    F --> G{Technology decisions V1-08 and explicit development authorization}
    G --> H[Vault core and password manager: M13 and M16]
    G --> I[Developer secrets manager: M18]
    H --> J[Browser extension and autofill: M17]
    I --> K[Developer integrations: M19]
    H --> L[Import and sync: M20]
    J --> M[Penetration test and independent sign-off: M21]
    K --> M
    L --> M
    M --> N[Release credential features]
```

The credential programme runs separately from the clipboard release. It never blocks v1. Each phase ships only after its security validation in M21.
