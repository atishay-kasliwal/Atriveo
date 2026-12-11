# Refined implementation backlog

Status: planning estimates and scope proposal for #32; no implementation authorization. Existing issue hierarchy/milestones/native blockers are preserved. The dependency audit found 104 issues, 148 blocker edges, no mismatches and no cycles.

## First slice: foundation and real build checks

| Issue | Concrete deliverable | Acceptance before calling it done | Exclusions |
|---|---|---|---|
| #33 | Minimal Tauri/Rust/React+TypeScript app lifecycle and empty synthetic workspace with approved appearance direction | Launch/quit and offline first run; narrow validated command; no generic fs/shell bridge; documented configs/data-directory ownership; both platform build evidence | No reading system clipboard, persisted user payloads, decoder/OCR, vault, external fetch or real update download |
| #34 | Pinned toolchain, lockfiles, minimal dependencies, contribution instructions and real macOS/Windows CI | Source/build provenance and notices inventory; compile/lint/check results actually run; CI contexts required only after observed passes; no secrets in PR jobs | No release-signing secrets or automatic deployment; no claim that build success proves native UX |

#33/#34 remain blocked by #32. Before the foundation is merged, review its real diff and evidence through the existing contribution rules. The proposed slice does not close #32's full backlog of risks or grant later feature approval automatically.

## Delivery order

1. Foundation/build checks (#33/#34), after explicit readiness approval.
2. Synthetic encrypted storage and privacy state machine (#35/#37/#60–#62), after provider/binding, key and recovery verification.
3. Native platform evidence (#65/#66), then bounded live capture/dedup/retention (#36/#38/#39).
4. Seven categories (#40–#48); disabled unsupported decoders remain tracked, not silently shipped.
5. Workspace and actions (#49–#59), with search, keys, paste permissions and portable backup requirements.
6. Platform polish and validation (#67–#81), then beta/launch and community delivery (#82–#89).

Orders summarize existing dependencies; they do not permit skipping native blockers. Tests are designed during planning, then implemented/executed alongside each feature. Signing/disclosure and all release validation remain beta gates. Vault/advanced integrations stay outside the first stable release.

## Proposed product defaults before persistence

| Decision | Recommended initial default | Safety behavior / issue |
|---|---|---|
| Ordinary history | 30 days, 10,000 ordinary items, 1 GiB total managed dataset budget | First reached ordinary limit evicts oldest eligible history; pin/permanent semantics still protect explicit saves; #39 |
| Storage accounting | Database, owned originals, derivatives and undo count; temporary peak reserve checked before writes | Permanent content filling budget pauses capture; no deletion of originals/exempt data; #37/#39 |
| Pins / favorites | Pins and explicit permanent snippets/collections survive automatic expiration; favorites alone do not | UI explains difference before user relies on permanence; #39/#54 |
| Unknown source | Skip event when active exclusion rules cannot be applied confidently | Explain source limits and allow an explicit less restrictive setting; no fake attribution; #60/#61 |
| File preservation | References only; user must explicitly preserve a managed copy | No auto-copy of remote/removable trees; preserved files count toward budget; #46/#47 |
| External requests | Off by default, no remote UI assets or crash uploads | Consent scopes future metadata processing; core remains offline; #43/#63 |
| Private sessions | Memory only; clear on exit/lock/quit; no export or permanent save in v1 private mode | No disk caches/undo/indexes; OS swap/dumps cannot be guaranteed absent; #61 |
| Backup | Explicit encrypted portable backup with separate passphrase | No forgotten-passphrase promise; no vault/private content; #59 |

These numeric defaults and the initial OS/CPU targets are recommendations for review, not silently approved product changes. The memory/capture safety caps in the architecture remain proposals to ratify under #70/#75. No retention preference is needed to build an empty foundation, but persistence must not ship undefined behavior.

## Preliminary relative size and confidence

S = one focused bounded outcome; M = several local contracts; L = multiple components/platform interactions; XL = high uncertainty or security/recovery/system integration. These are comparative planning judgments, not elapsed-time promises or measured estimates. Confidence is low where platform/build/user evidence is missing. The implementing maintainer revises estimates when the first evidence resolves uncertainty; no dates or contributors are invented.

| Issue | Work | Size | Confidence |
|---|---|---|---|
| [#33](https://github.com/atishay-kasliwal/Atriveo/issues/33) | Create approved application foundation and lifecycle | M | medium |
| [#34](https://github.com/atishay-kasliwal/Atriveo/issues/34) | Establish CI, dependency policy and reproducible builds | L | low |
| [#35](https://github.com/atishay-kasliwal/Atriveo/issues/35) | Implement crash recovery and safe migrations | XL | low |
| [#36](https://github.com/atishay-kasliwal/Atriveo/issues/36) | Implement global clipboard monitoring and capture queue | XL | low |
| [#37](https://github.com/atishay-kasliwal/Atriveo/issues/37) | Implement local history persistence and retrieval | XL | low |
| [#38](https://github.com/atishay-kasliwal/Atriveo/issues/38) | Implement duplicate detection policies | M | medium |
| [#39](https://github.com/atishay-kasliwal/Atriveo/issues/39) | Implement retention, expiration and configurable limits | M | medium |
| [#40](https://github.com/atishay-kasliwal/Atriveo/issues/40) | Implement classification and manual correction | L | medium |
| [#41](https://github.com/atishay-kasliwal/Atriveo/issues/41) | Implement text capture and reusable editing | L | medium |
| [#42](https://github.com/atishay-kasliwal/Atriveo/issues/42) | Implement code detection and developer content tools | L | low |
| [#43](https://github.com/atishay-kasliwal/Atriveo/issues/43) | Implement links, bookmarks and optional metadata | L | low |
| [#44](https://github.com/atishay-kasliwal/Atriveo/issues/44) | Implement images, screenshots and local OCR | XL | low |
| [#45](https://github.com/atishay-kasliwal/Atriveo/issues/45) | Implement colors, conversions and saved palettes | M | medium |
| [#46](https://github.com/atishay-kasliwal/Atriveo/issues/46) | Implement file references and unavailable-file states | L | low |
| [#47](https://github.com/atishay-kasliwal/Atriveo/issues/47) | Evaluate optional managed copies of referenced files | M | low |
| [#48](https://github.com/atishay-kasliwal/Atriveo/issues/48) | Implement permanent snippets and collections | M | medium |
| [#49](https://github.com/atishay-kasliwal/Atriveo/issues/49) | Implement single-row workspace and minimized dock | L | medium |
| [#50](https://github.com/atishay-kasliwal/Atriveo/issues/50) | Implement column order, resizing and layout restoration | L | medium |
| [#51](https://github.com/atishay-kasliwal/Atriveo/issues/51) | Implement narrow-window behavior and workspace presets | L | medium |
| [#52](https://github.com/atishay-kasliwal/Atriveo/issues/52) | Implement approved themes and content details | L | medium |
| [#53](https://github.com/atishay-kasliwal/Atriveo/issues/53) | Implement universal and category search | L | low |
| [#54](https://github.com/atishay-kasliwal/Atriveo/issues/54) | Implement pinning, favorites and collection organization | M | medium |
| [#55](https://github.com/atishay-kasliwal/Atriveo/issues/55) | Implement copy, paste and sequential pasting | XL | low |
| [#56](https://github.com/atishay-kasliwal/Atriveo/issues/56) | Implement global shortcuts and keyboard navigation | L | low |
| [#57](https://github.com/atishay-kasliwal/Atriveo/issues/57) | Implement drag and drop and context menus | L | low |
| [#58](https://github.com/atishay-kasliwal/Atriveo/issues/58) | Implement bulk selection, deletion, undo and recovery | L | low |
| [#59](https://github.com/atishay-kasliwal/Atriveo/issues/59) | Implement import/export, backup and restoration | XL | low |
| [#60](https://github.com/atishay-kasliwal/Atriveo/issues/60) | Implement pre-storage secret signals and sensitive-content safeguards | XL | low |
| [#61](https://github.com/atishay-kasliwal/Atriveo/issues/61) | Implement application exclusions, pause and private sessions | XL | low |
| [#62](https://github.com/atishay-kasliwal/Atriveo/issues/62) | Implement local data deletion and privacy-safe diagnostics | XL | low |
| [#63](https://github.com/atishay-kasliwal/Atriveo/issues/63) | Enforce offline operation and external-processing consent | L | low |
| [#64](https://github.com/atishay-kasliwal/Atriveo/issues/64) | Prepare responsible vulnerability disclosure process | S | medium |
| [#65](https://github.com/atishay-kasliwal/Atriveo/issues/65) | Validate macOS clipboard and integration compatibility | L | low |
| [#66](https://github.com/atishay-kasliwal/Atriveo/issues/66) | Validate Windows clipboard and integration compatibility | L | low |
| [#67](https://github.com/atishay-kasliwal/Atriveo/issues/67) | Implement macOS menu bar, startup and permission guidance | M | medium |
| [#68](https://github.com/atishay-kasliwal/Atriveo/issues/68) | Implement Windows tray, startup and permission guidance | M | medium |
| [#69](https://github.com/atishay-kasliwal/Atriveo/issues/69) | Implement secure application update workflow | L | low |
| [#70](https://github.com/atishay-kasliwal/Atriveo/issues/70) | Define benchmark protocol and ratify performance budgets | M | medium |
| [#71](https://github.com/atishay-kasliwal/Atriveo/issues/71) | Build unit verification for content and policy logic | L | medium |
| [#72](https://github.com/atishay-kasliwal/Atriveo/issues/72) | Build integration verification for capture and persistence | XL | low |
| [#73](https://github.com/atishay-kasliwal/Atriveo/issues/73) | Build application workflow verification | XL | low |
| [#74](https://github.com/atishay-kasliwal/Atriveo/issues/74) | Validate corruption and unexpected termination recovery | XL | low |
| [#75](https://github.com/atishay-kasliwal/Atriveo/issues/75) | Benchmark large histories and background battery impact | XL | low |
| [#76](https://github.com/atishay-kasliwal/Atriveo/issues/76) | Build security regression and hostile-payload validation | XL | low |
| [#77](https://github.com/atishay-kasliwal/Atriveo/issues/77) | Validate accessibility and localization | XL | low |
| [#78](https://github.com/atishay-kasliwal/Atriveo/issues/78) | Perform manual macOS release validation | L | low |
| [#79](https://github.com/atishay-kasliwal/Atriveo/issues/79) | Perform manual Windows release validation | L | low |
| [#80](https://github.com/atishay-kasliwal/Atriveo/issues/80) | Package and sign macOS beta installer | L | low |
| [#81](https://github.com/atishay-kasliwal/Atriveo/issues/81) | Package and sign Windows beta installer | L | low |
| [#82](https://github.com/atishay-kasliwal/Atriveo/issues/82) | Establish public beta feedback and triage | M | medium |
| [#83](https://github.com/atishay-kasliwal/Atriveo/issues/83) | Publish beta installation and recovery documentation | M | medium |
| [#84](https://github.com/atishay-kasliwal/Atriveo/issues/84) | Verify v1 release readiness and feature coverage | L | low |
| [#85](https://github.com/atishay-kasliwal/Atriveo/issues/85) | Automate signed releases and changelog publication | L | low |
| [#86](https://github.com/atishay-kasliwal/Atriveo/issues/86) | Prepare professional README, screenshots and animated demo | M | medium |
| [#87](https://github.com/atishay-kasliwal/Atriveo/issues/87) | Plan Homebrew distribution | M | medium |
| [#88](https://github.com/atishay-kasliwal/Atriveo/issues/88) | Plan Windows package manager distribution | M | medium |
| [#89](https://github.com/atishay-kasliwal/Atriveo/issues/89) | Plan ethical public launch and repository discoverability | M | medium |

Implementation dependencies remain exactly those in backlog.json/native GitHub. Estimates do not change priority or scope. Research/design issues remain open until their actual definition of done is met; owner acceptance is recorded separately from issue completion.
