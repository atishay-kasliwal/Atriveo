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

## Credential detection evaluation (V1-03, #138)

The [Gitleaks evaluation](credential-manager/gitleaks-evaluation.md) found that all 221 regex rules compile with Rust `regex::bytes` in ASCII mode. The 120 self-identifying provider rules produced no false positives on synthetic corpora. The 101 context-dependent rules flagged 18.6% of assignment-shaped non-secrets. Proposal: two confidence tiers, with only high-confidence matches offering the save prompt. Whether low-confidence matches are kept out of history is part of D06 under #60. Proposal only; no dependency or code is added.
