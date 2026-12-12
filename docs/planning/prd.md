# Atriveo product requirements

Version: 0.2, 2026-12-10 (America/Chicago). Product scope approved in #18; selected visual design approved; remaining interaction/platform validation is tracked. Planning only; visual design and the stack baseline are owner approved; Apache-2.0 is selected; development readiness remains open.

## Purpose and users

Atriveo is a completely free, open source, offline clipboard workspace for macOS and Windows. Developers retrieve code/commands, designers reuse images/colors, students recover notes/links, and general users reuse everyday content. Success means reliable capture and fast retrieval without compulsory accounts, subscriptions, AI or cloud infrastructure. Community interest is an outcome of usefulness, never a condition of use.

Product name: Atriveo. Intended main domain: atriveo.com. The owner authorized retirement of the main website only; existing subdomains and their products must remain intact. The clipboard repository is atishay-kasliwal/Atriveo, as requested by the owner. The former Tracker repository was preserved under atishay-kasliwal/atriveo-tracker, with its identity, code and issues intact. Main website routing was retired; no replacement UI is approved yet.

## Immutable principles

Core functionality is free and open source. All core workflows operate offline. User content remains local by default. Optional link metadata and future external processing require explicit opt-in; no clipboard payloads in logs, crash reports or telemetry. macOS and Windows receive independent feasibility, UX, security and release validation. Linux is future scope. Never claim sensitive-content detection is complete.

## Launch scope and category behavior

| Category | Required behavior | Constraints and acceptance |
|---|---|---|
| Text | Plain/rich capture, previews, editing, search, formatting removal, reuse | Preserve original representations; sanitize previews; edited state is explicit |
| Code | Automatic detection, language identification, highlighting, preview, formatting, JSON validation, reusable snippets | No execution; uncertain classification can be corrected; secret checks precede persistence |
| Links | Recognition, titles, domain grouping, previews, bookmarks, duplicates, tracking cleanup | Remote metadata off by default; offline placeholders; original URL retained; cleanup is reversible and does not silently break signed URLs |
| Images | Clipboard/screenshot capture, thumbnails, full resolution, local OCR/search, copy/save | Preserve bytes; bounded decoding; OCR/index/cache deletion follows source; no cloud OCR |
| Colors | HEX/RGB/HSL recognition, preview, conversion, palettes, saved colors | Define precision, alpha and gamut; evaluate additional spaces separately |
| Files | Single/multiple references, name/type/size/previews, copy actions | Missing/moved/unavailable references are actionable; preservation of file copies is an unresolved opt-in policy |
| Snippets | Permanent templates, commands, prompts, addresses, responses, collections | Explicit save; independent from expiring history; placeholders/variables/expansion are future |
| Passwords | Roadmap only in v1 | No credential capture or functional claims; encrypted vault must pass independent threat-model/encryption review before implementation |

Every supported clipboard event is processed through privacy eligibility before payloads, previews, indexes or logs can persist. Preserve multiple representations of a logical item. Define classification precedence and duplicate normalization through product review. Unrecognized content must fail gracefully rather than become an application crash.

## Signature workspace

Eight available category concepts; seven functional launch categories. Users control visibility, order and widths. Expanded categories always occupy one horizontal row, each with independent vertical scrolling. Hidden categories remain in a persistent bottom dock and restore instantly; remaining columns redistribute available space. Support one through eight expanded-category designs, with the eighth explicitly unavailable until vault release. Narrow windows explore horizontal navigation and compact presentation without forcing a second row. Persist layout after restart, monitor changes and crashes. Explore developer/designer/student/general presets. Resizing/reordering must have keyboard alternatives. Vault unlock state is independent of width, position, visibility and presets.

## Productivity and history

Global monitoring and summon shortcuts; universal/category search; local history; duplicate detection; pins and favorites; permanent collections; item editing; copy versus direct paste; plain-text paste; sequential paste queue; keyboard navigation; drag/drop; context menus; bulk selection/deletion; bounded undo/recovery. Search covers content, approved metadata and local OCR, never the vault. Direct paste must respect focus and permission failures. No auto-execution of code, commands, files or links.

Retention supports configurable age/item/byte limits and storage accounting. Define pinned/permanent exceptions, oversized payload treatment and collection storage separately. Expiration cleans attachments, OCR and indexes. Privacy erasure must bypass undo; explain backup/SSD limitations. Provide pause monitoring, application exclusions and private sessions with clear state and no disk persistence of session content.

## Settings, reliability and platform integration

Provide optional startup, tray on Windows/menu bar on macOS, permissions guidance, import/export, backup/restore, local data deletion, updates, crash recovery, light/dark/system appearance, accessibility and internationalization. Core first run cannot require a network connection or account. Imports validate size/path/schema and do not execute content; ordinary exports/backups exclude future vault data. Updates verify authenticity and fail safely offline.

Investigate each OS independently: clipboard formats/events, file references, delayed rendering/locks, source attribution, keyboard hooks/hotkeys, target focus, notifications, startup, permissions, elevated targets, secure storage and biometrics. Document unsupported functionality instead of claiming parity. Supported OS versions/CPU architectures remain a product decision.

## Privacy and security requirements

Separate ordinary history from future encrypted credentials, including stores, indexes, keys, backups and access authorization. Honor concealed/transient clipboard signals where available and known password-manager exclusions. Heuristic secret detection is defense in depth; arbitrary unmarked passwords cannot be reliably identified. Never automatically route suspected secrets into a vault. Document source attribution races and OS clipboard exposure. Use established cryptographic libraries only; evaluate ordinary-history encryption and OS-protected keys in M02.

Threat-model hostile rich content, parser/decoder abuse, resource exhaustion, local account access, optional metadata fetching (including redirects/private endpoints), imported archives, extensions and update compromise. Rendering must not execute active clipboard content. No external processing of clipboard payloads without explicit scoped consent; future AI grants are revocable and optional. Publish a verified vulnerability disclosure contact before release.

## Performance and quality

Draft budgets, not promises: cold startup p95 <=1.5s; warm workspace summon <=100ms; plain-text capture-to-available p95 <=100ms; local search p95 <=100ms at 100k synthetic items; idle CPU <=0.5% of one core; idle resident memory <=150MiB; installer <=60MiB per architecture. Ratify after stack feasibility on named reference machines per OS. Specify warm/cold caches, payload mix, power state and measurement intervals. Run 10k/100k/1m histories, sustained rapid copies and large images/files. OCR/metadata must not block capture. Evaluate virtualization, lazy loading and bounded background work.

Separate unit, integration, application, security, accessibility, corruption/termination, performance and manual macOS/Windows release validation. Use only synthetic credentials/content. Both OSes must pass install/update/uninstall, offline, permissions and recovery checks. Data-loss/security-critical failures block release.

## Future scope

Secure vault credentials, secure notes, API keys, password generation, import/export and biometric unlocking follow independent review. Browser autofill/extensions, optional encrypted sync, mobile companions, Linux, local semantic/natural-language search, optional local AI, custom categories, extension ecosystem, transformations, developer utilities, advanced text expansion and explicitly selected-content MCP are separate future work. They never block the stable clipboard release.

## Approval and traceability

No production UI before design approval; stack evaluation follows product/design approval; final stack choice requires explicit approval. Architecture/security and refined backlog precede explicit development readiness authorization. This assignment stops after planning. Every feature group maps to a stable draft ID in feature-inventory.csv, with complete issue bodies in issue-drafts.md and machine-readable dependencies in backlog.json. These IDs are not GitHub issue numbers. Planning gate approval is pending and must be recorded with date and evidence.

## Visual plan and change control

[flowchart.md](flowchart.md) explains the proposed user flow, storage boundaries, approval sequence and change process. Follow the approved flow; update affected diagrams and linked requirements/issues whenever the plan changes. Tauri 2, Rust, React/TypeScript, SQLite/FTS5 and local attachment files are owner approved; see ADR 0001. Encryption and keys remain open. This approval does not authorize application development.

## Contribution workflow

Every change is tracked in an issue and published on a branch through a linked PR, verification, review and explicit owner merge authorization. Follow [CONTRIBUTING.md](../../CONTRIBUTING.md) and the corresponding flowchart. These contribution rules do not waive the existing stage approvals. Repository settings changes also require issue/PR evidence.

## End-to-end design research

The owner requested the Copy Haste UI feel and authorized [end-to-end UI/UX research](../design/ui-ux-research.md). The report includes three original concept directions, layout rules, journeys, states and a review checklist. It does not select the final interface or stack. See [approvals.md](approvals.md) and #22–#27.

## Visual-direction refinement

The owner requested warmer, premium, cozy Apple-like tinted glass after reviewing the initial concepts. [Revision 2](../design/material-direction.md) proposes restrained navigation/control glass, thicker readable content and a fully usable opaque fallback. Keep macOS/Windows differences, accessibility, battery cost and privacy constraints explicit. This request authorizes design revision, not final design or production implementation.

## Broader visual review

The owner requested 10–15 different experiments before finalization. [Twelve original directions](../design/experiments/README.md) now vary material, tint, geometry, typography, card treatment and density while retaining the required workspace behavior. The owner selected Pearl light / Smoked dark and approved the revised pair; the twelve experiments remain references.

## Selected theme pair

The owner selected [Pearl Glass light and Smoked Glass dark](../design/selected/README.md) with the integrated full-width bottom rail from experiments 04/06. Theme switching preserves layout and actions; platform chrome is independent of theme. The revised pair is owner approved; component/state, accessibility and platform validation remains outstanding under #27.

## Approved stack and remaining gates

The owner accepted [ADR 0001](../architecture/decisions/0001-desktop-stack.md) on 2026-12-10. Proceed to architecture/security #29–#31 and backlog refinement; explicit readiness approval #32 is still required before application development. Both platform feasibility and outstanding design validation remain tracked.

## Architecture/security review proposal

Review [the architecture package](../architecture/README.md) under #29–#32. Proposed boundaries include stable bounded snapshots, pre-persistence privacy screening, generation barriers, encrypted ordinary history/attachments, OS-protected keys, immutable blob publication with reconciliation, portable encrypted backups and staged recovery. These refine requirements without selecting cryptographic bindings or claiming native verification. Retention defaults, supported OS/CPU matrix and explicit development readiness remain unresolved. Future vault data stays isolated and independently reviewed.

## Architecture acceptance and readiness refinement

The owner accepted ADR 0002/0003 as architecture directions and selected Apache-2.0. [Readiness review](readiness-review.md) and [implementation backlog](implementation-backlog.md) separate the proposed synthetic foundation from capture/persistence/release gates. Numeric retention defaults and initial support targets remain proposals. Development authorization is still pending; no feature runtime evidence is inferred from approval.

## Credential manager expansion (scope accepted 2026-12-11)

The owner requested on 2026-12-11 a plan for two credential modules inside this application and repository (#124) and accepted the proposed scope the same day ([owner decision on #124](https://github.com/atishay-kasliwal/Atriveo/issues/124#issuecomment-7643796605)). Implementation is still blocked by the gates listed below. The launch scope above, including "Passwords: roadmap only in v1", is unchanged, and the modules never block the stable clipboard release.

- **Password manager**, with Bitwarden as a functional reference only: encrypted vault, multiple accounts per site, master password, Touch ID and Windows Hello, auto-lock, generator, secure notes, strength and reuse analysis, browser form detection, save and update prompts, autofill, passkeys, imports from Chrome, Firefox and Bitwarden, encrypted backup and restore, and optional encrypted device sync.
- **Developer secrets manager**, with Infisical as a functional reference and Gitleaks rules for detection: encrypted API keys, local detection and provider identification, a save prompt for detected credentials, provider/project/environment organization, `.env` import and export, secure copy with auto-clear, expiry and rotation reminders, duplicate detection, optional provider validation, CLI and shell, process injection, VS Code and Cursor, and controlled access for AI coding agents and MCP clients.
- **Shared security core**: isolated vault storage and keys, Argon2id, OS keychain and biometrics, session expiry, an authorization broker, strict browser origin checks, no plaintext in logs or history, and no external transmission without consent.

Rules carried over from this PRD: core use stays free, offline and accountless; vault data never joins ordinary history, search or backups; detection is never described as complete; established cryptographic libraries only; independent threat-model and encryption review before implementation.

**Approved change (D17, 2026-12-11):** detected credentials are still excluded from ordinary history and are never routed into the vault automatically. An optional, off-by-default prompt may offer to save a detected credential. The value stays in memory only and is wiped on ignore, timeout or lock. Saving needs the user's explicit confirmation and an unlocked vault.

**Remaining gates:** independent reviews #90/#91, final credential UI approval (V7-08), approval of technology decisions (#143) and explicit development authorization.

Plan, research and licensing: [credential manager plan](credential-manager/README.md). Bitwarden code is GPL-3.0 or source-available and is not reused ([license review](credential-manager/license-review.md)).
