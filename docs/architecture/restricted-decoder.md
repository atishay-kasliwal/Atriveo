# Restricted image decoding (#44, #76; slice 4 gate)

Status: implemented and evidenced on macOS, 2026-12-11. Windows previews are **disabled** until an equivalent restriction exists. This follows `system-design.md`: "If an adequate restriction cannot be achieved, disable the affected decoder/preview pending a revised ADR rather than describing a process boundary as a sandbox." Slice 4 was authorized on #32.

## Design

- **Untrusted input:** clipboard image bytes are never decoded in the app process and never given to the webview as-is.
- **Helper process:** for a preview, the app starts a fresh helper (the same executable with `--atriveo-thumbnail-helper`) with an empty environment. `main()` routes to the helper before any Tauri or webview code runs.
- **Helper steps:**
  1. Read at most 32 MiB from stdin.
  2. Apply the OS restriction (below), and exit without decoding if it fails.
  3. Read the PNG header and reject anything over 16,384 px on a side or 40 megapixels **before** allocating pixel memory.
  4. Decode with a 192 MiB allocation limit (`png` crate limits).
  5. Box-filter down to at most 320 px.
  6. Write a fresh RGBA PNG, framed (`ATRVTHB1` + length + PNG), to stdout.
- **Parent checks:**
  - It kills the helper after 4 s.
  - It accepts at most 2 MiB of output.
  - The reply must be exactly one frame, with no bytes before or after it and a length that matches.
  - The parent decodes the helper's PNG completely in memory-safe Rust and rejects anything over 320 px, anything that isn't 8-bit RGBA, and anything damaged or truncated. It then encodes the pixels again, so text chunks and other metadata a compromised helper might add are dropped.
  - Only the parent's own re-encoded PNG reaches the UI, as a `data:` URL (CSP `img-src 'self' data:`).
- **Formats:** only PNG is previewed. Other formats report "can't be previewed yet", and the stored original is untouched.

## Platform restriction

| Platform | Restriction | Status |
|---|---|---|
| macOS | `sandbox_init` with `(deny default)(allow sysctl-read)`, applied by the helper before parsing. Already-open stdin and stdout keep working; network, file opens and process launches are refused | **Enabled.** Evidence below |
| Windows | AppContainer or restricted-token helper not built yet | **Previews disabled.** The app reports "Image previews aren't available on this system yet" (#66) |

`sandbox_init` is a long-standing but deprecated macOS API. If Apple removes it, the helper fails closed (exit 3 → "unavailable"). A signed release build should move to an App Sandbox helper with entitlements (#64).

## Evidence (macOS 27.2 arm64, local; repeated in CI on macOS 15)

The sandbox tests re-run the test binary as a child that sandboxes itself and probes what it can still do. Each probe has a **control**: the same child without the sandbox, which must succeed. This proves the refusal comes from the sandbox.

| Probe | Control (no sandbox) | Sandboxed |
|---|---|---|
| TCP connect to a local listener | connects | **refused** |
| Read a temp file | reads | **refused** |
| Write a new file | (n/a) | **refused**; the file is not created |
| Launch `/bin/echo` | launches | **refused** |
| Thumbnail of a synthetic 900×300 PNG | — | valid 320-px PNG |
| Non-PNG input | — | rejected (`Unsupported`) |

Decoder unit tests cover:
- Aspect ratio is kept and images are never upscaled.
- Decompression bombs are rejected from the header alone: 100,000² and 8,000² (64 MP).
- Truncated, corrupted and oversized input are rejected.

The real app binary was also run in helper mode: an 800×400 PNG produced a framed 320×160 thumbnail, and a non-PNG input exited with code 11.
