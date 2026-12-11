# ADR 0001: Desktop stack and local storage baseline

Status: accepted by owner, 2026-12-10. Tracking: #28. Architecture/security details remain proposed under #29–#31. No development or PR merge authorization.

## Decision and evidence

After approving the revised visual design, the owner accepted the recommendation with “Lets do it then”. Use Tauri 2 as the desktop shell, Rust for core services and platform adapters, React with TypeScript for the interface, SQLite with FTS5 for local records and text search, and app-managed local files for large images/attachments. No server or account is required. Exact versions, libraries, schema, cryptography and key management remain open.

## Alternatives and tradeoffs

These are architectural assessments, not measured benchmark results.

| Option | Strengths for Atriveo | Costs and unresolved evidence |
|---|---|---|
| Tauri + Rust + React/TypeScript (selected) | OS webview avoids shipping a separate browser engine; Rust core and reusable web UI fit a cross-platform workspace | Two webview engines require separate rendering/accessibility testing; native clipboard coverage needs platform adapters; Rust increases contributor learning cost |
| Electron + TypeScript | Shared Chromium rendering and Node ecosystem; familiar web contributor workflow | Bundled runtime footprint must be justified against background utility budgets; native modules and privilege boundaries still need maintenance |
| Qt + C++/QML | Cross-platform desktop toolkit and native integration route | Different contributor skill set; premium material treatments still need OS work; distribution and module license obligations require review |
| Separate native applications | Direct OS integration and platform-specific controls | Two UI/tooling paths increase coordination and maintenance; shared behavior and equal platform delivery need deliberate staffing |

Tauri's WKWebView on macOS and WebView2 on Windows are documented in its [process model](https://v2.tauri.app/concept/process-model/). Electron documents its [Chromium/main/renderer model](https://www.electronjs.org/docs/latest/tutorial/process-model). SQLite documents [FTS5](https://www.sqlite.org/fts5.html). Neither framework choice proves lower measured memory, correct clipboard behavior, accessibility, or security. Dependency licenses and the project license still require the existing review; this ADR selects neither a project license nor every dependency.

## Boundaries and consequences

The Rust core owns capture eligibility, persistence and privileged operations. The UI receives bounded, sanitized data through narrow commands; clipboard HTML must never execute. Tauri capabilities and CSP require explicit review against [its security guidance](https://v2.tauri.app/security/). This is a planning boundary, not an implemented security claim.

SQLite and attachment files form one logical dataset. Architecture must define staging, atomic publication/recovery, deletion of derived data, consistent backups and storage accounting. FTS5 supplies text search, not OCR or semantic search. File references must not delete originals. SQLCipher/attachment encryption and OS key protection remain separate decisions; plain SQLite is not a promise of encryption. The future vault stays separate and requires independent reviews.

## Verification and revisit conditions

Before implementation readiness, finish #29–#31, #65/#66 platform feasibility, #70 benchmark planning, dependency/license review and backlog refinement under #32. Define synthetic fixtures for rich text, images, file lists, unavailable clipboard states, private sessions, recovery and exclusions. Verify both OSes; do not infer parity from one platform.

Measure startup, summon/search latency, idle memory/CPU, installer size and large-history behavior on named machines after approved implementation exists. Revisit this ADR through an issue and PR if clipboard formats, accessibility, platform packaging or the performance budgets cannot be met. No scaffold, package installation or production implementation is part of this change.
