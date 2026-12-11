# ADR 0002: Rust service ownership and constrained UI

Status: accepted by owner as an architecture direction, 2026-12-10. Refs #29/#30. Depends on accepted ADR 0001; owner review recorded in #29; implementation evidence remains required.

Recommend the boundaries and generation/barrier contracts in [system-design.md](../system-design.md). Rust owns capture, privacy, storage and explicit OS actions; the React webview gets narrow validated commands. Isolate untrusted decode/OCR from history keys and networking with proven OS restrictions or disable the affected feature. Immutable blob publication and a single writer make recovery states explicit.

Alternatives: frontend-owned persistence exposes too much authority; a general-purpose local HTTP service adds an authentication/attack surface unnecessary for core use; an in-process thread pool alone does not isolate a malicious decoder. Separate helper processes increase packaging/IPC complexity but permit clearer authority limits. Exact helper restrictions remain platform feasibility work.

Consequences: command validation, session generations, cancellation, revision checks and redacted errors become shared contracts tested before live capture. No guarantee that Tauri configuration alone protects custom commands. Reject this proposal through a reviewed replacement if the chosen platform cannot enforce its restrictions. This ADR does not authorize code.
