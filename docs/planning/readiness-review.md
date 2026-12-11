# Development readiness review

Status: backlog refinement prepared; explicit development authorization is pending. Reviewed 2026-12-10 (America/Chicago). Tracking #32; related #19, #27–#31, #33/#34, #65/#66 and #70. This report does not merge PRs, change branch protections or approve a release.

## Decisions and verified evidence

| Item | Current result | Limits |
|---|---|---|
| Product / selected visual design | Owner approved; Pearl light, Smoked dark, integrated footer | Interactive/native accessibility evidence remains tracked |
| Stack | Owner accepted Tauri 2 / Rust / React+TypeScript / SQLite+FTS5 / local attachments | No application exists yet |
| Architecture / security direction | [Owner approved](https://github.com/atishay-kasliwal/Atriveo/issues/29#issuecomment-7610887253) ADR 0002/0003 and PR #108 | Design acceptance, not implementation verification or independent audit |
| Project license | [Owner accepted Apache-2.0](https://github.com/atishay-kasliwal/Atriveo/issues/19#issuecomment-7610887487); official text added in this PR | Final transitive dependency and notices review still required |
| Native dependency graph | All 104 issues and 148 native blocker links read back; match manifest; no cycles | These reads validate relationships, not completed acceptance criteria |
| macOS API feasibility | SDK header inspection and compile-only signature probe succeeded for arm64 macOS 14 target using SDK 27.2 | No general clipboard read/write, Keychain operation or permission prompt was executed |
| Windows feasibility | Primary API documentation reviewed | No Windows execution environment or native pass claimed |
| Dependency intake | [Direct-source/license/build review](../architecture/dependency-intake.md) prepared | No resolved lockfile, full SBOM, vulnerability-clean result or native linking proof |
| Repository integration | PRs #105–#108 open; main remains 011a1cf3e511a575cbaf8ae46be8d24e79c1635c | No merge performed; identity exception approved; GitHub rejected requested merge author email |

See the [public dependency-audit summary](readiness-dependency-audit.json), [platform evidence](../architecture/platform-evidence.md) and [refined implementation backlog](implementation-backlog.md). All test statuses distinguish source review, compile-only evidence and actual runtime execution.

## Proposed first development authorization

The concrete first slice is **#33 and #34 only**: create the Tauri/Rust/React+TypeScript foundation, synthetic empty workspace and constrained command boundary; pin reviewed toolchain/dependency versions, add real macOS/Windows build checks and contributor setup instructions. Show the approved light/dark direction without real clipboard content. No clipboard read, persistent payload, credential vault, decoder, external metadata or update download is in this first slice.

This limited scope is a proposal for the owner's explicit readiness decision. It is not automatically granted by approving architecture. Keep #32 open and record the exact authorized scope before any application scaffold. Expanding beyond foundation requires the corresponding feature prerequisites below; a foundation build does not declare the entire application ready.

## Gate placement and remaining work

Readiness must not depend on running tests for an application that does not yet exist. The earlier combined checklist is refined into gates below; no evidence is relabeled as passed. Existing issue dependencies remain unchanged until the owner accepts any scoped readiness plan. Open platform/design issues still prevent their full dependent issues being declared complete.

| Gate | Required before crossing it | Tracking |
|---|---|---|
| Before foundation code | Explicit owner authorization for #33/#34; accepted product/design/stack/architecture records; license selected; reviewed first-slice dependency/license plan; tracked PR base/integration strategy | #32/#33/#34; pending authorization and integration decision |
| Before live capture or persistent payloads | Native format/permission/source evidence on each platform; verified SQLCipher/libsodium builds, keys/temp coverage and barrier/recovery tests; approve retention/default limits; no plaintext fallback | #35–#39, #60–#66, #72/#74/#76 |
| Before decoding or rich previews | Prove helper restrictions and bounded rendering/OCR; no remote resources or active clipboard HTML | #40–#48, #65/#66/#76 |
| Before external metadata/import/backup | Consent/address policy; portable key recovery; authenticated staged restore and integrity/resource checks | #43/#59/#63/#76 |
| Before beta/public distribution | Tested supported OS/CPU matrix, full security/accessibility/performance/recovery evidence, verified disclosure route and signing/notarization, clean-machine offline install | #64, #69–#81 |
| Future vault | Independent threat-model and encryption reviews, isolated stores/keys/search/backups | #90/#91; does not block v1 |

The owner may require broader evidence before foundation. Without a recorded scoped readiness approval, all application development remains blocked. Native issue relationships cannot be silently waived by this table or by a Project status.

## Decisions available for the owner

- Approve or revise the limited first slice; this is the explicit development-readiness decision still required by the original project process and repository instructions.
- The owner approved normal GitHub squash committer metadata while preserving Gmail authorship and prohibiting signatures. [Rule record](https://github.com/atishay-kasliwal/Atriveo/pull/105#issuecomment-7610964590). The authorized #105 merge failed: GitHub rejected authorEmail katishay@gmail.com as “Invalid email address”. [Failure record](https://github.com/atishay-kasliwal/Atriveo/pull/105#issuecomment-7610978174). The email-verification endpoint was unavailable with current credentials. Make the address eligible for merge authorship before retrying; no substitute email or protection bypass is permitted. PR #105 and dependent PRs remain open.
- Review proposed product defaults in the refined backlog before persistence work. No need to buy signing certificates or settle release hardware to create an empty synthetic foundation; those remain release/feature gates rather than invented passes.

No native capture, Windows run, application test, benchmark or independent audit has been fabricated. No production application code was written during this refinement.
