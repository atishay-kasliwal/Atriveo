# Platform feasibility evidence — planning stage

Status: partial evidence, 2026-12-10. Refs #65/#66/#34. This does not establish a supported OS matrix or a working clipboard application.

## macOS compile-only check

Observed environment: macOS 27.2.1 (26B131), arm64, Command Line Tools SDK 27.2. SDK NSPasteboard.h declares AccessBehavior and accessBehavior available from macOS 15.4. This is local SDK evidence; the app still needs runtime availability guards and permission tests on supported OSes.

Executed `swiftc -typecheck -target arm64-apple-macos14.0 -module-cache-path /tmp/atriveo-readiness-swift-cache /tmp/atriveo-readiness-api-signatures.swift`; exit 0, no diagnostics. The uncalled function below checks API signatures only. No executable was produced and no pasteboard/keychain API was invoked. No real clipboard data was read, copied, logged or modified.

```swift
import AppKit
import Security
import ApplicationServices

func checkSignaturesOnly(_ pasteboard: NSPasteboard) {
    let _: Int = pasteboard.changeCount
    if #available(macOS 15.4, *) {
        let _: NSPasteboard.AccessBehavior = pasteboard.accessBehavior
    }
    let _ = AXIsProcessTrustedWithOptions
    let _ = SecItemAdd
    let _ = SecItemCopyMatching
    let _ = kSecAttrSynchronizable
}

```

This validates compile-time references to pasteboard change count, availability-guarded access state, Accessibility trust and Keychain APIs. It proves neither background monitoring, source attribution, permission behavior, key persistence nor power efficiency. Older SDK/Intel compile and runtime tests remain required. The temporary probe is not production application code or an app scaffold.

## Other environment results and limitations

The Rust `rustc --version` invocation did not return promptly and was interrupted (exit 130); the sequential cargo/node/swift version commands in that invocation therefore did not complete. Rust toolchain readiness is unverified and belongs to #34; do not claim a successful Rust or Tauri build. No toolchain installation or repair was attempted during planning. A process-list query was unavailable in the restricted environment; it is not an application defect.

No Windows runtime was available in this session. Windows event handling, DPAPI, file formats, integrity-limited paste, Narrator and offline WebView2 installation remain unexecuted. Primary sources and the required evidence matrix are in [platform-compatibility.md](platform-compatibility.md).

## Candidate matrix for review

Propose macOS 14+ on arm64/x86_64 and Windows 11 on x86_64 as initial test targets; Windows arm64 needs a separately verified native-build/runtime path before it is advertised. These are proposed test targets, not selected minimum support promises. Validate supported vendor lifecycle, Tauri/runtime/provider requirements, accessibility and signed installer behavior before finalizing the public matrix. A framework's minimum supported version is not automatically Atriveo's supported minimum.

Both operating systems keep the same seven-category launch scope. Platform limitations and missing hardware must remain explicit in their issues; a compile-only macOS check never counts as a Windows pass.
