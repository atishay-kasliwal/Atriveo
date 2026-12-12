# Credential manager plan: password manager and developer secrets manager

Status: **scope accepted on 2026-12-11; D17 and D18 approved** ([owner decision on #124](https://github.com/atishay-kasliwal/Atriveo/issues/124#issuecomment-7643796605)). D19–D25 remain open. Tracking issue [#124](https://github.com/atishay-kasliwal/Atriveo/issues/124). Planning, research and design exploration are authorized. Implementation, production UI, new dependencies and store submissions are **not** authorized. Every implementation issue is labeled `blocked` until the owner approves the architecture (ADR 0005), the technology decisions (V1-08) and the final credential UI design (V7-08), the independent reviews in #90 and #91 are complete, and development is explicitly authorized. These modules never block the stable clipboard release.

## Documents

- [Reference research: Bitwarden, Infisical, Gitleaks](reference-research.md)
- [Licensing review and clean-room rule](license-review.md)
- [Proposed shared security architecture](security-architecture.md)
- [Machine-readable issue specifications](issues.json)
- Proposed charts: [flowchart.md, credential sections](../flowchart.md#proposed-credential-manager-expansion-pending-owner-review)
- Decisions D17–D25 and risks: [decisions-and-risks.md](../decisions-and-risks.md#credential-manager-expansion-decisions-and-risks-proposed-124)

## What was found

- **Atriveo today:** Tauri 2, Rust core, React/TypeScript UI, SQLCipher-encrypted history (ADR 0004), Apache-2.0. Development is authorized only for the foundation and storage stages. The vault was already planned as an isolated future track (M13, #90–#93), with browser extension planning (#96), sync research (#94) and selected-content MCP planning (#97). This plan builds on those issues and does not duplicate them.
- **Bitwarden** is the best functional reference for the password manager, but its code is GPL-3.0 or source-available. Atriveo uses it as a reference only.
- **Infisical** (MIT outside `ee/`) provides the project → environment → secret model and `run`-style injection.
- **Gitleaks** (MIT) has 222 detection rules, including OpenAI, Anthropic, GitHub, AWS, Stripe and Cloudflare. They can be adapted into a Rust rule pack with attribution.
- **One conflict with the approved plan:** the PRD says the vault has no capture path from clipboard history. The requested save prompt for detected credentials needs owner decision D17. The proposal keeps it optional, off by default and user-confirmed.

## Milestones and release phases

| Milestone | Contents | Depends on |
|---|---|---|
| M13: Secure credential vault | 29 new issues | M02 |
| M16: Password manager | 14 new issues | M13 |
| M17: Browser extension and autofill | 13 new issues | M16, #96 |
| M18: Developer secrets manager | 13 new issues | M13 |
| M19: Developer integrations | 7 new issues | M18, #97 |
| M20: Credential import and synchronization | 8 new issues | M16, M18, #94 |
| M21: Credential security validation | 2 new issues | Milestones being released |

Proposed release phases: (1) desktop password manager: M13, M16, M21; (2) developer secrets manager: M18, M21; (3) browser extension and autofill: M17, M21; (4) developer integrations: M19, M21; (5) imports and sync: M20, M21.

## Epics and issues

### VE1: Research and architecture ([#127](https://github.com/atishay-kasliwal/Atriveo/issues/127))

Study the reference repositories (Bitwarden clients, Infisical, Gitleaks), settle licensing and reuse, confirm platform feasibility and propose the architecture and technology choices that every later credential epic depends on.

| Issue | Title | Milestone | Priority | Size | Blocked by |
|---|---|---|---|---|---|
| [#136](https://github.com/atishay-kasliwal/Atriveo/issues/136) `V1-01` | Study Bitwarden clients architecture and map reusable patterns | M13 | High | L | None |
| [#137](https://github.com/atishay-kasliwal/Atriveo/issues/137) `V1-02` | Study Infisical secrets model, CLI injection and integrations | M13 | High | M | None |
| [#138](https://github.com/atishay-kasliwal/Atriveo/issues/138) `V1-03` | Evaluate Gitleaks rules and detection engine for local credential detection | M13 | High | M | None |
| [#139](https://github.com/atishay-kasliwal/Atriveo/issues/139) `V1-04` | Review licensing compatibility and third-party reuse for credential modules | M13 | Critical | M | #136, #137, #138 |
| [#140](https://github.com/atishay-kasliwal/Atriveo/issues/140) `V1-05` | Propose credential manager architecture and module boundaries (ADR 0005) | M13 | Critical | L | #136, #137, #138, #139, #141 |
| [#141](https://github.com/atishay-kasliwal/Atriveo/issues/141) `V1-06` | Validate platform feasibility for biometrics, keychain access control and passkey providers | M13 | High | L | None |
| [#142](https://github.com/atishay-kasliwal/Atriveo/issues/142) `V1-07` | Assess developer tooling integration feasibility | M13 | Medium | M | #137 |
| [#143](https://github.com/atishay-kasliwal/Atriveo/issues/143) `V1-08` | Record technology decisions and dependency intake for credential modules | M13 | High | M | #140, #141, #142 |

Reused existing issues: #96 (browser extension planning) feeds the browser compatibility work in Epic 4. #94 (sync research) and #97 (MCP planning) feed Epics 9 and 6.

### VE2: Shared security infrastructure ([#128](https://github.com/atishay-kasliwal/Atriveo/issues/128))

Build the one security core that both the password manager and the developer secrets manager use: isolated encrypted vault storage, key derivation and key hierarchy, OS keychain and biometric integration, session expiry, an authorization broker, a secure local IPC channel, secure clipboard handling and leak-proof logging.

| Issue | Title | Milestone | Priority | Size | Blocked by |
|---|---|---|---|---|---|
| [#144](https://github.com/atishay-kasliwal/Atriveo/issues/144) `V2-01` | Implement isolated encrypted vault storage | M13 | Critical | L | #140, #143, #90, #91 |
| [#145](https://github.com/atishay-kasliwal/Atriveo/issues/145) `V2-02` | Implement vault key hierarchy and master password key derivation | M13 | Critical | L | #140, #143, #90, #91 |
| [#146](https://github.com/atishay-kasliwal/Atriveo/issues/146) `V2-03` | Integrate OS keychain and biometric-protected device keys | M13 | Critical | L | #145, #141 |
| [#147](https://github.com/atishay-kasliwal/Atriveo/issues/147) `V2-04` | Implement session lifecycle and automatic expiration engine | M13 | Critical | M | #145 |
| [#148](https://github.com/atishay-kasliwal/Atriveo/issues/148) `V2-05` | Implement secret access broker and explicit authorization policy | M13 | Critical | L | #144, #147 |
| [#149](https://github.com/atishay-kasliwal/Atriveo/issues/149) `V2-06` | Implement secure local IPC channel for vault clients | M13 | Critical | L | #148, #207 |
| [#150](https://github.com/atishay-kasliwal/Atriveo/issues/150) `V2-07` | Implement secure clipboard copy with concealment and automatic clearing | M13 | Critical | M | #144 |
| [#151](https://github.com/atishay-kasliwal/Atriveo/issues/151) `V2-08` | Enforce secret-safe logging, diagnostics, widgets and UI redaction | M13 | Critical | M | #140 |
| [#152](https://github.com/atishay-kasliwal/Atriveo/issues/152) `V2-09` | Harden memory handling for decrypted secrets | M13 | High | M | #145 |
| [#153](https://github.com/atishay-kasliwal/Atriveo/issues/153) `V2-10` | Implement vault recovery and unlock attempt limiting | M13 | High | M | #145, #146 |
| [#154](https://github.com/atishay-kasliwal/Atriveo/issues/154) `V2-11` | Enforce no external transmission of secrets without explicit permission | M13 | Critical | M | #140 |

Reused existing issues: #92 (implement isolated encrypted vault) is decomposed by this epic and Epics 3 and 5. Its acceptance is met when these children are done. #90 and #91 (independent threat-model and encryption reviews) are blocking gates for every implementation child.

### VE3: Password manager ([#129](https://github.com/atishay-kasliwal/Atriveo/issues/129))

Deliver every password management feature as an individual issue: vault items, multiple accounts per site, master password, Touch ID and Windows Hello, auto-lock, generator, secure notes, strength and reuse analysis, browser form detection, save and update prompts, autofill, passkeys and imports.

| Issue | Title | Milestone | Priority | Size | Blocked by |
|---|---|---|---|---|---|
| [#155](https://github.com/atishay-kasliwal/Atriveo/issues/155) `V3-01` | Implement encrypted password vault login items | M16 | Critical | L | #144, #145, #204 |
| [#156](https://github.com/atishay-kasliwal/Atriveo/issues/156) `V3-02` | Support multiple accounts per website with URI match rules | M16 | High | M | #155 |
| [#157](https://github.com/atishay-kasliwal/Atriveo/issues/157) `V3-03` | Implement master password authentication flows | M16 | Critical | M | #145, #204 |
| [#158](https://github.com/atishay-kasliwal/Atriveo/issues/158) `V3-04` | Support Touch ID and Windows Hello unlock | M16 | High | M | #146, #157 |
| [#159](https://github.com/atishay-kasliwal/Atriveo/issues/159) `V3-05` | Provide automatic vault locking preferences | M16 | Critical | S | #147, #157 |
| [#160](https://github.com/atishay-kasliwal/Atriveo/issues/160) `V3-06` | Implement password and passphrase generator | M16 | High | S | #143, #144 |
| [#161](https://github.com/atishay-kasliwal/Atriveo/issues/161) `V3-07` | Implement secure notes | M16 | High | S | #155 |
| [#162](https://github.com/atishay-kasliwal/Atriveo/issues/162) `V3-08` | Implement local password strength analysis | M16 | Medium | M | #155, #143 |
| [#163](https://github.com/atishay-kasliwal/Atriveo/issues/163) `V3-09` | Detect duplicate and reused passwords | M16 | Medium | S | #155 |
| [#164](https://github.com/atishay-kasliwal/Atriveo/issues/164) `V3-10` | Detect login forms automatically in the browser extension | M17 | High | L | #172 |
| [#165](https://github.com/atishay-kasliwal/Atriveo/issues/165) `V3-11` | Prompt to save and update credentials with user permission | M17 | High | M | #164, #173, #174, #156 |
| [#166](https://github.com/atishay-kasliwal/Atriveo/issues/166) `V3-12` | Implement browser password autofill | M17 | High | L | #164, #173, #174, #175, #156 |
| [#167](https://github.com/atishay-kasliwal/Atriveo/issues/167) `V3-13` | Add passkey support | M17 | Medium | XL | #166, #141 |
| [#168](https://github.com/atishay-kasliwal/Atriveo/issues/168) `V3-14` | Import passwords from Chrome | M20 | Medium | S | #217 |
| [#169](https://github.com/atishay-kasliwal/Atriveo/issues/169) `V3-15` | Import passwords from Firefox | M20 | Medium | S | #217 |
| [#170](https://github.com/atishay-kasliwal/Atriveo/issues/170) `V3-16` | Import vault data from Bitwarden | M20 | Medium | M | #217 |

Reused existing issues: Encrypted backup and restoration are tracked in Epic 9 (V9-01, V9-02) and scheduled in M16. Optional encrypted device sync is tracked in Epic 9 (V9-05 to V9-07).

### VE4: Browser extension ([#130](https://github.com/atishay-kasliwal/Atriveo/issues/130))

Build a companion browser extension that talks securely to the desktop app, which stays responsible for vault management. Cover browser compatibility, the extension platform, pairing, strict origin validation, the extension UI, optional API key detection during explicit user actions, store distribution and hardening.

| Issue | Title | Milestone | Priority | Size | Blocked by |
|---|---|---|---|---|---|
| [#171](https://github.com/atishay-kasliwal/Atriveo/issues/171) `V4-01` | Evaluate browser compatibility for Chrome, Edge, Brave, Firefox and Safari | M17 | High | M | #96 |
| [#172](https://github.com/atishay-kasliwal/Atriveo/issues/172) `V4-02` | Create the browser extension project and build pipeline | M17 | High | M | #171, #143 |
| [#173](https://github.com/atishay-kasliwal/Atriveo/issues/173) `V4-03` | Implement secure desktop pairing and native messaging for the extension | M17 | Critical | L | #172, #149 |
| [#174](https://github.com/atishay-kasliwal/Atriveo/issues/174) `V4-04` | Enforce strict browser origin validation and URI matching | M17 | Critical | M | #172 |
| [#175](https://github.com/atishay-kasliwal/Atriveo/issues/175) `V4-05` | Build the extension popup and inline credential menu | M17 | High | M | #173, #204 |
| [#176](https://github.com/atishay-kasliwal/Atriveo/issues/176) `V4-06` | Detect API keys in the browser during explicit user actions | M17 | Low | M | #173, #180, #181 |
| [#177](https://github.com/atishay-kasliwal/Atriveo/issues/177) `V4-07` | Prepare extension store distribution and signing | M17 | Medium | M | #172 |
| [#178](https://github.com/atishay-kasliwal/Atriveo/issues/178) `V4-08` | Harden the browser extension against malicious pages | M17 | Critical | M | #172 |

Reused existing issues: #96 is the architecture and permission plan this epic depends on. Form detection, save/update, autofill and passkeys are password features tracked in Epic 3 (V3-10 to V3-13) and scheduled in M17.

### VE5: Developer secrets manager ([#131](https://github.com/atishay-kasliwal/Atriveo/issues/131))

Deliver encrypted API key storage, local detection of keys and tokens with Gitleaks-derived rules, provider identification, a save prompt for detected credentials, organization by provider, project and environment, .env import and export, secure copying, expiry tracking, rotation reminders, duplicate detection and optional provider validation.

| Issue | Title | Milestone | Priority | Size | Blocked by |
|---|---|---|---|---|---|
| [#179](https://github.com/atishay-kasliwal/Atriveo/issues/179) `V5-01` | Implement encrypted API key and developer secret items | M18 | Critical | M | #144, #145, #204 |
| [#180](https://github.com/atishay-kasliwal/Atriveo/issues/180) `V5-02` | Build local credential detection engine with Gitleaks-derived rules | M18 | High | L | #138 |
| [#181](https://github.com/atishay-kasliwal/Atriveo/issues/181) `V5-03` | Identify providers for detected and stored credentials | M18 | High | M | #180 |
| [#182](https://github.com/atishay-kasliwal/Atriveo/issues/182) `V5-04` | Prompt users to securely save detected credentials | M18 | High | M | #180, #181, #179, #150, #60 |
| [#183](https://github.com/atishay-kasliwal/Atriveo/issues/183) `V5-05` | Organize secrets by provider, project and environment | M18 | High | M | #179 |
| [#184](https://github.com/atishay-kasliwal/Atriveo/issues/184) `V5-06` | Support development, testing, staging and production environments | M18 | High | M | #183 |
| [#185](https://github.com/atishay-kasliwal/Atriveo/issues/185) `V5-07` | Import and export environment files | M18 | High | M | #184, #217 |
| [#186](https://github.com/atishay-kasliwal/Atriveo/issues/186) `V5-08` | Provide secure copy actions for developer secrets | M18 | High | S | #150, #179 |
| [#187](https://github.com/atishay-kasliwal/Atriveo/issues/187) `V5-09` | Track API key expiration | M18 | Medium | S | #179 |
| [#188](https://github.com/atishay-kasliwal/Atriveo/issues/188) `V5-10` | Add credential rotation reminders | M18 | Medium | S | #187 |
| [#189](https://github.com/atishay-kasliwal/Atriveo/issues/189) `V5-11` | Detect duplicate secrets | M18 | Medium | S | #179 |
| [#190](https://github.com/atishay-kasliwal/Atriveo/issues/190) `V5-12` | Add optional provider-specific credential validation | M18 | Low | M | #181, #154 |

Reused existing issues: #60 stays the v1 owner of excluding secrets from ordinary history. The detection engine here must not block #60. Secure copy and clipboard clearing reuse the shared mechanism in V2-08.

### VE6: Developer integrations ([#132](https://github.com/atishay-kasliwal/Atriveo/issues/132))

Connect developer secrets to the places developers work: a CLI, shell integration, secure injection into authorized processes, VS Code and Cursor, and controlled access for Codex, Claude Code and other MCP clients.

| Issue | Title | Milestone | Priority | Size | Blocked by |
|---|---|---|---|---|---|
| [#191](https://github.com/atishay-kasliwal/Atriveo/issues/191) `V6-01` | Build the Atriveo CLI for terminal access to developer secrets | M19 | High | L | #149, #183 |
| [#192](https://github.com/atishay-kasliwal/Atriveo/issues/192) `V6-02` | Inject secrets securely into authorized processes | M19 | Critical | L | #191, #184 |
| [#193](https://github.com/atishay-kasliwal/Atriveo/issues/193) `V6-03` | Add shell integration for zsh, bash, fish and PowerShell | M19 | Medium | M | #191 |
| [#194](https://github.com/atishay-kasliwal/Atriveo/issues/194) `V6-04` | Build VS Code and Cursor integration | M19 | Medium | L | #149, #184, #192 |
| [#195](https://github.com/atishay-kasliwal/Atriveo/issues/195) `V6-05` | Provide controlled secret access for Codex, Claude Code and other AI coding agents | M19 | Medium | L | #192, #196, #97 |
| [#196](https://github.com/atishay-kasliwal/Atriveo/issues/196) `V6-06` | Build local MCP server for authorized credential operations | M19 | Medium | L | #149, #97, #207 |

Reused existing issues: #97 (selected-content MCP plan) is a blocking dependency for agent and MCP work.

### VE7: User interface and experience ([#133](https://github.com/atishay-kasliwal/Atriveo/issues/133))

Integrate both modules into the approved Pearl light / Smoked dark workspace: the vault category, lock states, unlock and recovery flows, item details, save and authorization prompts, developer secrets navigation and a security health view. Design approval comes before any production UI.

| Issue | Title | Milestone | Priority | Size | Blocked by |
|---|---|---|---|---|---|
| [#197](https://github.com/atishay-kasliwal/Atriveo/issues/197) `V7-01` | Design vault integration into the workspace | M13 | High | M | #140 |
| [#198](https://github.com/atishay-kasliwal/Atriveo/issues/198) `V7-02` | Design unlock, setup and recovery flows | M13 | High | M | #140 |
| [#199](https://github.com/atishay-kasliwal/Atriveo/issues/199) `V7-03` | Design item details, generator and secure notes UI | M13 | High | M | #140 |
| [#200](https://github.com/atishay-kasliwal/Atriveo/issues/200) `V7-04` | Design detected-secret save prompt and access authorization dialogs | M13 | Critical | M | #140 |
| [#201](https://github.com/atishay-kasliwal/Atriveo/issues/201) `V7-05` | Design developer secrets views | M13 | High | M | #140 |
| [#202](https://github.com/atishay-kasliwal/Atriveo/issues/202) `V7-06` | Design security health view | M13 | Medium | S | #140 |
| [#203](https://github.com/atishay-kasliwal/Atriveo/issues/203) `V7-07` | Define accessibility and localization rules for credential UI | M13 | High | S | #140 |
| [#204](https://github.com/atishay-kasliwal/Atriveo/issues/204) `V7-08` | Record final credential UI design approval | M13 | Critical | S | #197, #198, #199, #200, #201, #202, #203 |
| [#205](https://github.com/atishay-kasliwal/Atriveo/issues/205) `V7-09` | Implement vault workspace integration and password manager views | M16 | High | L | #204, #155 |
| [#206](https://github.com/atishay-kasliwal/Atriveo/issues/206) `V7-10` | Implement developer secrets views | M18 | High | L | #204, #183 |

Reused existing issues: #26 explored locked vault roadmap states and is the starting point. #25 accessibility patterns apply to every credential screen.

### VE8: Security and testing ([#134](https://github.com/atishay-kasliwal/Atriveo/issues/134))

Threat-model every new surface, build automated security tests, prove there is no credential leakage, run penetration tests and obtain independent security review before any credential feature reaches users.

| Issue | Title | Milestone | Priority | Size | Blocked by |
|---|---|---|---|---|---|
| [#207](https://github.com/atishay-kasliwal/Atriveo/issues/207) `V8-01` | Extend the threat model to extension, IPC, CLI, agents and sync | M13 | Critical | L | #140 |
| [#208](https://github.com/atishay-kasliwal/Atriveo/issues/208) `V8-02` | Build automated security test suite for credential modules | M13 | Critical | L | #144, #145 |
| [#209](https://github.com/atishay-kasliwal/Atriveo/issues/209) `V8-03` | Verify credential leakage prevention across app surfaces | M16 | Critical | M | #155, #150, #151 |
| [#210](https://github.com/atishay-kasliwal/Atriveo/issues/210) `V8-04` | Security-test the browser extension against hostile pages | M17 | Critical | M | #166, #165, #174 |
| [#211](https://github.com/atishay-kasliwal/Atriveo/issues/211) `V8-05` | Security-test developer integrations, injection and agent access | M19 | Critical | M | #192, #195, #196 |
| [#212](https://github.com/atishay-kasliwal/Atriveo/issues/212) `V8-06` | Fuzz importers and file parsers | M20 | High | M | #217, #185 |
| [#213](https://github.com/atishay-kasliwal/Atriveo/issues/213) `V8-07` | Commission penetration testing before credential release | M21 | Critical | L | #209, #210, #211 |
| [#214](https://github.com/atishay-kasliwal/Atriveo/issues/214) `V8-08` | Obtain independent security sign-off for credential release | M21 | Critical | M | #213, #208 |

Reused existing issues: #90 (vault threat model review) and #91 (encryption and key lifecycle review) are the design-stage gates. #93 validates vault import/export and recovery. #64 provides the vulnerability disclosure process.

### VE9: Backup and synchronization ([#135](https://github.com/atishay-kasliwal/Atriveo/issues/135))

Encrypted vault backup and restoration, an import framework, schema migration and optional end-to-end encrypted device synchronization with no compulsory account or server.

| Issue | Title | Milestone | Priority | Size | Blocked by |
|---|---|---|---|---|---|
| [#215](https://github.com/atishay-kasliwal/Atriveo/issues/215) `V9-01` | Implement encrypted vault backup export | M16 | Critical | M | #144, #145 |
| [#216](https://github.com/atishay-kasliwal/Atriveo/issues/216) `V9-02` | Implement vault restoration with staged verification | M16 | Critical | M | #215 |
| [#217](https://github.com/atishay-kasliwal/Atriveo/issues/217) `V9-03` | Build vault import framework | M20 | High | M | #144 |
| [#218](https://github.com/atishay-kasliwal/Atriveo/issues/218) `V9-04` | Implement vault schema migration and versioning | M16 | High | M | #144 |
| [#219](https://github.com/atishay-kasliwal/Atriveo/issues/219) `V9-05` | Design optional end-to-end encrypted vault synchronization | M20 | Low | L | #94, #207 |
| [#220](https://github.com/atishay-kasliwal/Atriveo/issues/220) `V9-06` | Implement optional encrypted device synchronization | M20 | Low | XL | #219, #221 |
| [#221](https://github.com/atishay-kasliwal/Atriveo/issues/221) `V9-07` | Implement device pairing and sync key management | M20 | Low | L | #219 |

Reused existing issues: #94 (sync research) blocks sync design. #93 validates import/export and recovery. Ordinary history backups (#59) never include vault data.

## Sizes

S: up to about 3 focused days. M: about 1–2 weeks. L: about 2–4 weeks. XL: more than 4 weeks and should be split before starting. Estimates are for one experienced contributor and are not commitments.

## What the owner needs to decide

1. Accept or change the expanded scope (#124).
2. D17: allow the optional, user-confirmed save prompt for detected credentials.
3. D18: confirm the clean-room rule (Bitwarden as reference only).
4. D19–D25: release order, vault layout, launch browsers, AI agent access, sync approach, provider validation and passkey phasing.
5. Appoint independent reviewers for #90 and #91.

Research (Epic 1), the threat-model extension (V8-01) and design exploration (Epic 7) can start once the scope is accepted. Nothing else starts before the gates above.
