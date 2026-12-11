# Verification plan and development readiness

Status: architecture direction accepted and readiness review prepared; application execution not started. Refs #32/#70–#79. The owner authorized architecture planning, not production implementation. Read [the approval register](../planning/approvals.md).

## Acceptance and test ownership

| Layer / existing issue | Required scenarios | Evidence and gate |
|---|---|---|
| Unit #71 | Classification precedence/manual override, complete-format dedup, URI validation, limits, revision/generation state machine and retention exceptions | Deterministic synthetic fixtures; no native integration claim |
| Integration #72 | Snapshot changes mid-read; privacy gate before all artifact writes; SQL rollback; blob missing/orphan; stale OCR; blocked key access; repeat copy suppression | Native adapters mocked plus OS-specific adapters exercised later; inspect all artifacts |
| Application #73 | First-run activation; summon/search; 1–7 columns/dock; restart layout; keyboard navigation; copy/paste denial; edit conflict; bulk operations/cancel | Repeatable user journeys on both OSes; final interaction/accessibility evidence still needed |
| Recovery #74 | Terminate before/after staging, rename, SQL commit, notify, purge, backup snapshot, restore activation, migration and rotation; disk full/read-only/corrupt DB | Failure matrix ties each injection point to intact prior or complete new state; never a phantom committed item |
| Large-history/power #75 | 10k/100k/1m synthetic items, rich/image mix, burst copying, queue overflow, OCR cancellation, idle/background and battery modes | Named hardware/build/OS, reproducible scripts after authorization, distributions rather than anecdotes |
| Security #76 | T01–T15; hostile HTML/images/SVG, forged command IDs/paths, altered/truncated streams, archive traversal, key loss, unknown source, secret markers, no plaintext temp/FTS/WAL, offline egress | Synthetic marker scan and network observation; both OSes; no real credentials |
| Accessibility/localization #77 | VoiceOver/Narrator, focus order/restore, hidden category search, keyboard resize/reorder, high contrast, reduced transparency/motion, text scale, Unicode/IME/RTL plan | Record actual assistive-tech results; static images are not evidence |
| Manual macOS #78 / Windows #79 | Install/sign/launch, opt-in startup, tray/menu bar, permissions revoke, session lock/sleep, external files, uninstall/update/recovery and offline installation | Independent platform checklists; no parity inferred from one machine |

A security failure involving leakage, unauthorized execution or silent data loss blocks release. Flaky native tests need reproduction and tracked resolution, not repeated runs until green. Use a synthetic fixed corpus and seeds; private credentials and user clipboard data must never enter fixtures, screenshots or CI artifacts.

## Benchmark protocol proposal — #70

Preserve the PRD's draft budgets: cold startup p95 ≤1.5 s, warm summon ≤100 ms, plain-text capture-to-available p95 ≤100 ms, local search p95 ≤100 ms at 100k items, idle CPU ≤0.5% of one core, resident memory ≤150 MiB, installer ≤60 MiB per architecture. These are goals awaiting hardware/platform ratification; no result has been measured.

Measure the entire process tree, including webview/helper processes. Separate app executable/package size from required runtime/offline installer size. Record OS/build, CPU/RAM/storage, display scale/monitor count, compiler/build profile, dependency versions and power state. Use release builds; include startup with locked/unlocked keys. Cold start after a defined reboot/cache condition; warm summon from tray with existing process. Capture latency starts at native change observation and also reports polling delay separately on macOS; do not compare that alone with source-copy time. Search ends at a painted visible result, not only SQL completion. Report text versus OCR/image latency separately.

Propose 30 cold launches, 100 warm summons, 1000 ordinary captures/queries, 10-minute settled idle samples and 30-minute background workload/power samples per named reference system. Record p50/p95/p99, sample count, failures, dropped-event counts and peak working set as well as medians. Warm/cold search caches and mixed payload distributions are separate runs. Performance is accepted only with reliable privacy/correctness; do not lower encryption or drop work silently to hit a latency number. Exact machines and realistic payload proportions remain owner/maintainer decisions before benchmark acceptance.

## Refined delivery slices (not authorization)

| Order | Existing issues | Planned reviewable result | Precondition |
|---|---|---|---|
| 1 | #33/#34 | Minimal application lifecycle, constrained UI boundary, reproducible build/dependency/license checks and real CI | Explicit #32 readiness approval; stack/security decisions reviewed |
| 2 | #35/#37/#60/#61/#62 | Encrypted dataset lifecycle, keys, crash/migration tests and privacy barriers before live capture | Storage ADR accepted; synthetic-only fixtures first |
| 3 | #65/#66 then #36/#38/#39 | Native capture with bounded snapshot and supported-format matrix, dedup and quotas | Platform feasibility evidence, privacy persistence controls working |
| 4 | #40–#48 and associated category issues | Seven content categories, inert preview/local OCR and snippets | Capture/storage contracts, restricted decoder evidence |
| 5 | #49–#59 | Approved workspace, search, keyboard/actions and backup/import | Core item lifecycle and privacy-safe action boundary |
| 6 | #67–#69/#70–#81 | Platform polish, verified updates, execution of tests/benchmarks and signed beta installers | Implemented features plus both OS validation |

These are execution slices within the existing milestone dependencies, not new blocker relationships or permission to skip them. Research/test design can proceed without code. No new duplicate issues are needed. Estimate effort/confidence with the implementing maintainer once API/binding/OS decisions are resolved; no fabricated dates or delivery estimates are assigned.

## Readiness review — still open

- [x] Product, selected visual direction and stack approvals recorded with limits.
- [x] Proposed architecture, storage/key design, threat model and platform/test plans prepared.
- [x] Owner accepted architecture direction and ADR 0002/0003; no independent audit claimed.
- [ ] Dependencies/bindings/providers and licenses reviewed; project license selected.
- [ ] Supported OS/CPU matrix and native permission/format/worker feasibility evidence reviewed.
- [ ] Retention/quotas, source-attribution policy, backup behavior and reference hardware settled.
- [ ] Remaining interaction/accessibility design gaps assigned concrete acceptance evidence.
- [ ] Security/disclosure and signing responsibilities assigned; unresolved critical/high risks handled.
- [x] Preliminary backlog sizing and all 104 issues/148 native blocker links reviewed; no mismatches/cycles.
- [ ] Remaining PRs integrated through authorized merge policy; #105 is merged and the former email blocker is resolved.
- [ ] Explicit owner development readiness authorization recorded under #32 after the review above.

Prepared documents do not complete #29–#32 automatically. Implementation tests are intentionally not run for an unbuilt application. Before requesting final readiness, publish a factual evidence report distinguishing reviewed decisions, failed checks, deferred scope and unresolved blockers.

## Readiness gate refinement

Use the [readiness report](../planning/readiness-review.md) to distinguish foundation, feature and release gates. The owner has not approved its proposed limited #33/#34 authorization. Unexecuted implementation tests are feature/release evidence rather than fabricated prerequisites already passed for an unbuilt foundation. Existing native blocker relationships remain unchanged; broader issue completion is still pending.
