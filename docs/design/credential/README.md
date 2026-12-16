# Credential UI studies (proposed)

Static design studies for the credential manager (Epic 7, #133): vault, password manager and developer secrets. They use the approved Pearl Glass (light) and Smoked Glass (dark) direction from [selected](../selected/README.md) and the integrated footer rail.

**Status: proposed.** These boards are not final design approval. Final credential UI approval is recorded under #204. There is no production UI, and nothing here authorizes implementation (#205, #206). The architecture they assume is [ADR 0005](../../architecture/decisions/0005-credential-manager-architecture.md), which is also still proposed.

All names, sites, usernames, key names and hints are synthetic. Recovery keys appear only as `XXXXX` placeholders. No real or real-looking credential appears on any board.

## Overview

![Light overview of the twelve credential boards](overview-light.png)

[Dark overview](overview-dark.png)

## Boards

Each board has a light and a dark SVG. The SVGs are the editable source.

| # | Board | Light | Dark | Issue |
|---|---|---|---|---|
| 01 | Vault in the workspace, option A (recommended) | [SVG](01-vault-workspace-option-a-light.svg) | [SVG](01-vault-workspace-option-a-dark.svg) | #197 |
| 02 | Vault in the workspace, option B (comparison) | [SVG](02-vault-workspace-option-b-light.svg) | [SVG](02-vault-workspace-option-b-dark.svg) | #197 |
| 03 | Vault column states: locked, first run, empty, biometrics unavailable, about to lock | [SVG](03-vault-states-light.svg) | [SVG](03-vault-states-dark.svg) | #197 |
| 04 | Set up, unlock and recover (macOS) | [SVG](04-setup-unlock-recovery-macos-light.svg) | [SVG](04-setup-unlock-recovery-macos-dark.svg) | #198 |
| 05 | Windows wording, Windows Hello unlock and the emergency kit | [SVG](05-windows-wording-emergency-kit-light.svg) | [SVG](05-windows-wording-emergency-kit-dark.svg) | #198 |
| 06 | Login details and password generator | [SVG](06-item-detail-generator-light.svg) | [SVG](06-item-detail-generator-dark.svg) | #199 |
| 07 | Login editor (match rules, custom fields) and secure note | [SVG](07-login-editor-secure-note-light.svg) | [SVG](07-login-editor-secure-note-dark.svg) | #199 |
| 08 | Detected-secret save prompt, agent access request, pairing, connected clients | [SVG](08-save-prompt-access-requests-light.svg) | [SVG](08-save-prompt-access-requests-dark.svg) | #200 |
| 09 | Denied, expired and locked requests in the app, terminal, extension and editor | [SVG](09-denied-expired-locked-light.svg) | [SVG](09-denied-expired-locked-dark.svg) | #200 |
| 10 | Developer secrets: projects, environments, providers | [SVG](10-developer-secrets-light.svg) | [SVG](10-developer-secrets-dark.svg) | #201 |
| 11 | Expiry and rotation, `.env` import and export | [SVG](11-expiry-env-import-export-light.svg) | [SVG](11-expiry-env-import-export-dark.svg) | #201 |
| 12 | Security health | [SVG](12-security-health-light.svg) | [SVG](12-security-health-dark.svg) | #202 |

Accessibility and localization rules for all boards: [accessibility.md](accessibility.md) (#203).

## Decisions requested from the owner

| Decision | Recommendation | Board |
|---|---|---|
| D20: column structure | **Option A.** One Vault category with Logins, Notes and Keys views. It keeps eight categories, has one lock and one place to look. Option B (separate Passwords and Secrets columns) adds a ninth category that competes for width, while one lock still controls both columns. | 01, 02 |
| Lock state placement | In the footer rail, independent of column order, width and presets, so a hidden Vault column never hides the lock state. | 01, 03 |
| Locked state shows item names? | No by default. A setting may allow names while locked; values never show. | 03 |
| Biometric unlock wording | Touch ID on macOS and Windows Hello on Windows. If biometrics are unavailable, say why and offer only the master password, never a weaker fallback. | 03, 04, 05 |
| Default focus on access requests | Deny. Timeouts deny. Production secrets ask for biometrics every time. | 08, 09 |
| `.env` export | Never a quick action. Always warn about plaintext; owner-only file permissions and `.gitignore` on by default; Production excluded by default. | 11 |

## Design rules shown on the boards

- Cards never show secret values. Copy uses the concealed clipboard type and clears after a countdown, and only if the clipboard still holds Atriveo's value.
- Reveal hides itself after 30 seconds and on lock.
- Masked hints show at most the last three characters, chosen when the item is saved.
- Provider names are plain text labels. No third-party logos.
- Every refusal or timeout says that nothing was shared. A client can show a request's outcome but can never answer the request.
- Destructive or irreversible actions are never the default focus and never a single-key action.
- Windows boards use Windows window controls and wording in both themes.

## Review status

| Check | Status |
|---|---|
| Boards for every requirement in #197–#202 | Drafted, light and dark |
| Contrast of text and controls (static, flat colors) | Checked; see [accessibility.md](accessibility.md) |
| SVG structure | Each file parses as XML; checked |
| Owner review | Pending |
| Screen reader, keyboard and 200% text testing | Not possible on static boards; carried into #205/#206 acceptance criteria |
| Final credential UI approval (#204) | Pending |

The boards were generated as plain SVG with no external assets or fonts; edit the SVGs directly. The PNG overviews were rendered on macOS with Quick Look for reviewers who can't open SVG.
