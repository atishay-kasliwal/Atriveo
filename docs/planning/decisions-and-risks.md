# Decisions and initial risk register

All proposals remain unapproved unless explicitly marked owner-directed. Review at M00 exit, M02 exit, beta and stable release. Owner assignments below are roles pending appointment.

## Outstanding decisions

| ID | Decision | Proposed approach | Gate / issue |
|---|---|---|---|
| D01 | Repository identity | Owner-directed: clipboard repository is Atriveo; legacy Tracker preserved as atriveo-tracker | M00-04; rename identities verified |
| D02 | Main website retirement | Owner-directed: main atriveo.com only; preserve subdomains; inspect www alias and live route/binding dependencies | M00-04 |
| D03 | License | Evaluate MIT (simple permissive), Apache-2.0 (permissive with explicit patent terms), GPL-3.0 (reciprocal distribution obligations); owner selected Apache-2.0; full resolved dependency/notices review remains | M00-03 |
| D04 | Supported OS/CPU matrix | Decide minimum macOS/Windows versions and ARM/x64 coverage independently | M09-01/02 before stack approval |
| D05 | History defaults | Propose bounded history, no automatic external metadata, explicit pin/permanent semantics; decide age/item/byte defaults | M04-04 |
| D06 | Sensitive content behavior | Suppress recognized secrets before persistence; choose false-positive handling and user explanation | M08-01 |
| D07 | File preservation | Reference-only baseline; opt-in managed copies require consent and quota policy | M05-08 |
| D08 | Workspace and vault placeholder | Explore 1–8 columns; seven usable in v1; unavailable vault state must never invite credential entry | M01-01/05 |
| D09 | Classification/deduplication | Preserve originals and manual correction; approve precedence and normalization | M04-03, M05-01 |
| D10 | Performance budgets | Ratify proposed p95 budgets against reference hardware and approved stack | M10-01, M02-01 |
| D11 | Ordinary history encryption | Compare at-rest encryption versus OS protections, key availability and backup limits | M02-04 |
| D12 | Telemetry/update policy | Prefer no telemetry; decide explicit update network behavior and signing funding | M08-04, M09-05 |
| D13 | Accessibility/locales | Set supported launch languages and accessibility acceptance matrix | M01-04, M10-08 |
| D14 | Stack and architecture | Owner approved Tauri 2/Rust/React+TypeScript/SQLite+FTS5/local attachments; architecture ADR 0002/0003 owner accepted; implementation evidence pending | M02-01/02 |
| D15 | Security ownership | Appoint disclosure contact, independent vault reviewers and incident owner | M08-05, M13-01/02 |
| D16 | Naming/trademark and scope validation | Validate Atriveo name availability and seven-category usability with target users; do not claim legal clearance | M00-01/02 |

License descriptions above are evaluation questions, not legal advice or a license grant; authoritative license review and owner selection remain future research. No LICENSE file has been installed.

## Risks

| Risk | Likelihood / impact | Mitigation and acceptance evidence | Owner / issue |
|---|---|---|---|
| Unmarked passwords enter history | High / critical | Honor secret signals/exclusions before persistence; synthetic false-negative tests; disclose limitations, no absolute detection claim | Security / M08-01 |
| Source-app attribution race | High / high | Test each OS under rapid copies; fail-safe policy and pause/private controls | Platform / M09-01/02, M08-02 |
| Clipboard/rich preview is hostile | Medium / critical | Disable active content; bound decoding, imports and parsers; fuzz/regression tests | Security / M02-03, M10-07 |
| Large images/OCR/history exhaust resources | High / high | Queues, quotas, lazy loading, cancellation; 1m-item benchmark and power measurement | Performance / M10-06 |
| Retention removes permanent user data | Medium / high | Explicit pin/collection rules, recoverable ordinary deletion, interruption tests | Storage / M04-04, M07-06 |
| Recovery/backup contradicts privacy erasure | High / high | Clear artifacts, document backups/SSD limits, distinguish undo from purge | Privacy / M08-03, M07-07 |
| Local compromise defeats history protection | Medium / critical | State local-account/OS limits; evaluate encrypted storage and key lifecycle | Security / M02-03/04 |
| Optional metadata leaks URLs or accesses internal hosts | Medium / high | Off by default, scoped consent, redirect/private-address policy, network tests | Security / M05-04, M08-04 |
| Platform paste/permissions differ | High / high | Separate feasibility and manual validation; clear unsupported-target behavior | Platform / M09-01/02, M10-09/10 |
| Vault creates unacceptable liability/scope | High / critical | Independent threat/encryption review; isolated future milestone, no v1 claims | Security / E13 |
| Signing cost/identity delays distribution | Medium / high | Evaluate funding, certificates and notarization early; clean-device verification | Release / M11-01/02 |
| Feature sprawl erodes instant performance | High / high | Seven-category release boundary; advanced integrations deferred | Product / M00-02, M12-01 |
| Extension/MCP accesses too much data | Medium / critical | Explicit scoped grants, sandbox model and revocation before implementation | Security / M14-04, M15-03 |
| Deleting shared Cloudflare service affects other products | Medium / critical | Inventory route/binding/domain dependencies; preserve all subdomains; prefer reversible route retirement with rollback | Infrastructure / M00-04 |
| Duplicate backlog or mistaken repository deletion | Medium / high | Authenticated existing-resource inventory; stable local IDs; never infer deletion targets from brand names | Maintainer / M00-04/05 |
| Missing GitHub/Cloudflare access blocks publication | Observed / high | Restore authenticated access; report local drafts honestly; verify each mutation | Maintainer / M00-05 |

No risk above is filed as an existing bug. No defects in the unbuilt clipboard app are asserted.

## Storage candidates and diagram governance update

The proposed local-storage flow is documented in [flowchart.md](flowchart.md). SQLite/FTS5 and app-managed attachments are approved baseline choices; SQLCipher Community and authenticated attachment encryption remain proposals in ADR 0003. Database/attachment consistency, full-set backups, derived-data cleanup and transient private sessions now have explicit issue acceptance criteria. The chart and related requirements/issues must change together whenever the plan changes; a chart cannot waive approval gates.

## Architecture review risks and decisions

[Threats T01–T15](../architecture/threat-model.md) now map controls and acceptance evidence to existing issues. Review key-loss/portable backup recovery, transient-file coverage, valid-dataset replay, native decoder restrictions, source ambiguity and pasteboard permissions explicitly. No residual risk is accepted merely by writing this package. The [readiness checklist](../architecture/verification-readiness.md) tracks default quotas/retention, supported OS/CPU matrix, exact bindings/providers/licenses, security/signing owners and remaining design validation. No new bugs are asserted.

## Readiness refinement

Architecture direction and Apache-2.0 are owner accepted. The [readiness report](readiness-review.md) records remaining scope authorization, native/runtime evidence and resolved policy merge author-email restriction. All 104 native issue dependency sets were read back: 148 edges, no mismatch or cycle. Proposed numeric defaults are in implementation-backlog.md; they remain reviewable decisions before persistence. The GitHub merge exception permits the owner account’s normal identity and GitHub committer metadata; it does not permit assistant signatures or unrelated authorship.

## Credential manager expansion: decisions and risks (proposed, #124)

Scope accepted and D17/D18 approved on 2026-12-11 ([owner decision on #124](https://github.com/atishay-kasliwal/Atriveo/issues/124#issuecomment-7643796605)). D19–D25 remain open.

### Decisions needed from the owner

| ID | Decision | Recommendation | Issue |
|---|---|---|---|
| D17 | Detected-secret save prompt. **Approved by the owner on 2026-12-11** | Allow an **optional, off-by-default, user-confirmed** prompt. Value held in memory only, wiped on ignore, timeout or lock. Never automatic | V5-04, V7-04 |
| D18 | Reuse of Bitwarden code. **Approved by the owner on 2026-12-11** | **Reference only, clean-room.** GPL-3.0 and Bitwarden licenses are incompatible with including code in Apache-2.0 Atriveo | V1-04 |
| D19 | Release order | Desktop password manager first, then developer secrets, extension, integrations, imports and sync | Roadmap |
| D20 | Vault layout in the workspace | Use the reserved eighth category for the vault. Choose one column with sub-views or separate Passwords and Secrets columns during design | V7-01 |
| D21 | Launch browsers | Chromium browsers (Chrome, Edge, Brave) and Firefox first. Safari after macOS signing is in place | V4-01 |
| D22 | AI agent access model | Injection by default. Raw secret values never returned to agents without a separate per-request approval | V6-05, V6-06 |
| D23 | Sync approach | Folder-based or device-to-device end-to-end encrypted sync. No Atriveo-run server | V9-05 |
| D24 | Provider validation | Off by default, consent per provider, read-only endpoints on the provider's own API host | V5-12 |
| D25 | Passkeys | Extension-based passkeys first. OS provider integration after feasibility evidence | V3-13, V1-06 |

### Risks

| Risk | Likelihood / impact | Mitigation | Issue |
|---|---|---|---|
| Credential manager scope delays the clipboard release | High / high | Separate milestones, never blocking M12. Implementation stays blocked behind its own gates | Roadmap |
| A vault design flaw exposes many credentials | Medium / critical | Independent reviews before code, automated security tests, penetration test, independent sign-off | #90, #91, V8-02, V8-07, V8-08 |
| Autofill to the wrong site (phishing, iframes) | Medium / critical | Strict origin checks in extension and core, fill on user action, hostile-page tests | V4-04, V8-04 |
| A prompt-injected agent extracts secrets | Medium / critical | Injection by default, output masking, human approvals that agents cannot answer | V6-05, V8-05 |
| Detection misses secrets or flags normal text | High / medium | Clear wording that detection is incomplete, manual privacy controls, false-positive measurement | V5-02, #61 |
| Lost master password means lost data | Medium / high | Optional recovery key and emergency kit, plain warnings, encrypted backups | V2-10, V9-01 |
| GPL or source-available code copied by mistake | Low / high | Clean-room rule, PR checklist item, review | V1-04 |
| Store review or signing blocks the extension | Medium / medium | Plan store requirements early, Safari after macOS signing | V4-07, #64 |
