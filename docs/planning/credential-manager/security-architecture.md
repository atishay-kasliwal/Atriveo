# Proposed shared security architecture

Status: **proposal for review, not an approved design.** Refs #124. ADR 0005 (V1-05) will turn the accepted parts into an architecture decision. The independent threat-model and encryption reviews (#90, #91) must be completed before any implementation. Nothing here claims a control exists.

## Goals

- One security core for both the password manager and the developer secrets manager.
- Full isolation from ordinary clipboard history: separate files, keys, search, backups, logs and UI commands.
- Local, offline and accountless by default. Network features (provider validation, sync) are opt-in and need explicit consent.
- Every secret access is explicitly authorized by the user, scoped and time limited.
- Established cryptographic libraries only. No homemade cryptography.

## Components

```mermaid
flowchart TB
    subgraph Desktop[Atriveo desktop app]
        UI[Workspace UI in the webview]
        subgraph Core[Rust core]
            Hist[Ordinary history storage]
            Detect[Local credential detection]
            subgraph Vault[Vault core: isolated]
                Store[Encrypted vault database]
                Keys[Key hierarchy and KDF]
                Session[Session and auto-lock]
                Broker[Access broker and grants]
                Clip[Secure clipboard]
            end
            IPC[Local IPC server]
            Net[Network module, consent gated]
        end
    end
    OSKey[(macOS Keychain or Windows protected storage)]
    Ext[Browser extension]
    CLI[CLI and shell]
    IDE[VS Code and Cursor]
    MCP[MCP server for AI agents]
    UI -->|typed commands| Broker
    Detect -->|excluded before persistence| Hist
    Detect -->|optional user-confirmed save| Broker
    Keys <--> OSKey
    Broker --> Store
    Broker --> Clip
    Ext -->|native messaging| IPC
    CLI --> IPC
    IDE --> IPC
    MCP --> IPC
    IPC --> Broker
    Broker -->|only with consent| Net
```

- **Ordinary history never sees vault data**, and the vault never reads history storage.
- **Clients never touch storage.** The extension, CLI, IDE extension and MCP server talk only to the broker through the IPC server.
- **The webview never holds keys.** It gets a secret value only for an explicit reveal and drops it on hide or lock.

## Key hierarchy (for #91 review)

```mermaid
flowchart TD
    MP[Master password] -->|Argon2id, per-device parameters| KEK[Password key]
    RK[Optional recovery key] --> RKEK[Recovery wrapping key]
    DK[Device key in the OS keychain, released by Touch ID or Windows Hello] --> DKEK[Device wrapping key]
    KEK -->|unwraps| VK[Random vault key]
    RKEK -->|unwraps| VK
    DKEK -->|unwraps| VK
    VK -->|derives| DBK[Vault database key]
    VK -->|derives| IK[Per-item keys]
    IK -->|XChaCha20-Poly1305| Fields[Secret fields]
    DBK -->|SQLCipher| DB[(Vault database)]
```

- The vault key is random. Changing the master password re-wraps it and does not re-encrypt every item.
- Derived keys use HKDF with separate labels (domain separation).
- The vault uses its own keys and its own keychain items. It never reuses the ordinary history keys from ADR 0004, although it may use the same primitives and bindings.
- Without the master password or recovery key, the vault cannot be recovered. The UI must say this plainly.

## Detected-secret handling (D17 approved 2026-12-11)

```mermaid
flowchart TD
    A[Clipboard event] --> B[Local detection in memory]
    B -->|No match| C[Normal privacy checks and history]
    B -->|Likely credential| D[Exclude from ordinary history]
    D --> E{Save prompt enabled?}
    E -->|No| F[Discard]
    E -->|Yes| G[Hold in memory and show prompt]
    G -->|Save| H[Unlock if needed, then store in vault]
    G -->|Ignore, timeout or lock| F
```

The current approved plan says the vault has **no automatic capture path** from clipboard history ([PRD](../prd.md), [flowchart](../flowchart.md)). This proposal keeps that rule: nothing is saved automatically. It adds a **user-confirmed** path. The owner approved this change (D17) on 2026-12-11, and the approved chart and PRD now say so.

Detection will miss some secrets. Users still need the manual controls planned for v1: pause, app exclusions and private sessions (#61).

## Secret access authorization

```mermaid
sequenceDiagram
    participant C as Client (extension, CLI, IDE or agent)
    participant B as Broker in the desktop app
    participant U as User
    C->>B: Request (client ID, scope, action)
    B->>B: Check pairing, lock state, origin or process, existing grant
    alt No valid grant
        B->>U: Desktop prompt naming the client and scope
        U-->>B: Allow once, allow for a period, or deny
    end
    B-->>C: Fill, inject or metadata only. Raw values only with a separate approval
    B->>B: Record metadata-only audit entry
```

- **Browser origins** come from the browser, never from page content. The desktop re-checks them (V4-04).
- **AI agents** get injection by default. The secret value is placed in the child process environment and is masked in output, so it does not enter the model's context. Raw reads need a separate approval each time (V6-05).
- **Grants end when the vault locks.**

## Rules that apply everywhere

- No plaintext credentials in logs, analytics, crash reports, widgets, notifications, window titles or clipboard history (V2-08, V8-03).
- Clipboard copies are marked as concealed and transient and are cleared automatically (V2-07).
- No external transmission without explicit, revocable consent that shows what is sent and where (V2-11).
- Memory protection is best effort. Swap, hibernation and crash dumps are documented residual risks (V2-09).
- Vault backups use their own password-based encryption and never include ordinary history (V9-01).

## Threats to add to the model (V8-01)

T16 hostile web page or iframe, T17 malicious or spoofed extension, T18 same-user process connecting to IPC, T19 prompt-injected AI agent, T20 secret leaking through process environment or output, T21 malicious import file, T22 detected-secret prompt misuse, T23 provider validation sending a key to the wrong host, T24 sync replay, rollback or device theft, T25 brute force against a stolen vault file.
