# Credential UI accessibility and localization rules (proposed, #203)

These rules apply to every credential board in this folder and to the future credential UI (#205, #206). They extend the general rules in [UI/UX research §12 and §16](../ui-ux-research.md#16-accessibility-and-internationalization) and #25. Where the two conflict, the stricter rule wins.

The baseline is WCAG 2.2 AA plus native platform accessibility APIs. This is a design and testing target, not a conformance claim for software that doesn't exist yet.

## 1. Secrets and assistive technology

| Rule | Detail |
|---|---|
| Masked fields announce as hidden | The accessible name is the field label. The value is announced as "hidden", never as the bullet characters and never as the real value. Example: "Password, hidden, text field". |
| Values are spoken only after reveal | After the user reveals a field, the screen reader may read it. Reveal ends after 30 seconds and on lock, and the change is announced ("Password hidden again"). |
| Hints are announced as hints | "Ends in 7 Q x" is spelled out character by character and never more than the three stored characters. |
| Copy confirmation without the value | "Password copied. Clears in 30 seconds." The value is never in the announcement, notification, tooltip or accessibility tree. |
| No secrets in notifications | System notifications, toasts and live regions never contain a value or hint beyond the stored three-character hint. Detected-secret prompts name the provider only. |
| No secrets in accessibility tree when locked | When locked, vault rows are removed from the tree, not just visually hidden. Item names are exposed only if the "show names while locked" setting is on. |
| Generator output | Generated passwords are not announced automatically. A "Read password" action spells it out on request, using phonetic names for look-alike characters if the user chooses. |
| Window titles | Titles never contain item values. Item names in titles are allowed only while unlocked. |
| Screen capture | Where the platform allows, credential windows opt out of screen capture and screen sharing while a value is revealed. Platform differences are recorded in #141. |

## 2. Keyboard flows

Every credential action is reachable without a pointer. Shortcuts are proposals that follow #25 and must be checked for conflicts on both platforms.

| Flow | Keyboard path | Focus rule |
|---|---|---|
| Unlock | Focus starts in the master password field. Enter submits. A separate button starts Touch ID or Windows Hello, and it is never triggered automatically by focus. | After unlock, focus returns to the item the user was on, or to the Vault column. |
| Copy | Enter or Cmd/Ctrl+C on a focused item copies the primary secret. Copy username is a separate command (proposed Cmd/Ctrl+Shift+C). | Countdown is announced once, not every second. |
| Reveal | Proposed Cmd/Ctrl+Option/Alt+R toggles reveal on the focused field. | Reveal state is announced. |
| Access request (agent, CLI, editor) | Deny has initial focus. Tab reaches the duration choice and Allow. Escape denies. | Prompt traps focus until answered or timed out. A timeout is announced and counts as Deny. |
| Fill approval (browser) | Same as access request. The site is spoken first ("mail.example.com wants to fill a login"). | Escape denies. |
| Pairing | Code is announced as digit groups ("4 8 2, 9 1 7"). Deny has initial focus. | — |
| Grant management | Arrow keys move between clients; each has a Revoke button reachable by Tab. Revoking asks for confirmation. | After revoke, focus moves to the next client. |
| Lock | Proposed Cmd/Ctrl+L from anywhere in the app, and from the menu bar or tray. | After lock, focus moves to the unlock field. Unsaved edits warn first. |
| Destructive actions | Delete, export and reset are never the default button and never a single-key action. | Confirmation dialogs focus Cancel. |

## 3. Visual rules

- Text contrast at least 4.5:1, large text 3:1. Focus rings and control boundaries at least 3:1 against their background.
- Status is never shown by color alone. Warnings carry an icon and words ("Expires in 6 days"), and environments carry names, not only colors. Production also carries a shield icon.
- Targets are at least 24×24 logical pixels. Icon buttons on cards (copy, more) have a larger hit area than their artwork.
- Countdowns are text, not only a progress bar, and respect reduced-motion settings.
- Masked dots use a fixed count, so the length of the secret doesn't show.
- Boards must remain usable at 200% text size. Long labels wrap; they don't truncate secret names in a way that makes two items look identical.

### Static contrast check

Measured on the board colors with the WCAG relative-luminance formula. Translucent surfaces were approximated by their flat color, so this check must be repeated on the built UI over real backgrounds, with reduced transparency and in high-contrast modes.

| Pair | Light | Dark |
|---|---|---|
| Body text on window | 13.2 | 12.8 |
| Secondary text on window | 5.4 | 7.3 |
| Secondary text on chip | 5.1 | 5.9 |
| Warning text on chip | 4.6 | 5.5 |
| Success text on window | 5.1 | 7.4 |
| Danger text on dialog | 5.6 | 6.8 |
| Link text on window | 5.5 | 7.5 |
| Primary button label | 5.0 | 8.0 |
| Focus ring on window (non-text, needs 3:1) | 4.47 | 7.5 |

The faint color (3.3 light, 3.8 dark) is used only for decorative icons, never for text.

## 4. Localization

- Every string is a template with named placeholders, for example `"{provider} key copied. Clears in {seconds} seconds."`. Values and hints are never part of a template or a translation file.
- Translations never see real data. Translation memory and screenshots for translators use the synthetic data on these boards.
- Platform wording is a separate string per platform ("Touch ID" or "Windows Hello"), not string concatenation.
- Plurals and durations use the platform's plural and duration formatting.
- Key names, environment variable names, URLs and code stay left-to-right inside right-to-left layouts.
- Provider names are not translated. Environment names (Development, Testing, Staging, Production) are translated, but the stored identifier stays fixed.
- Layouts allow 40% text expansion without hiding actions.

## 5. Applying the rules to the boards

| Board | Rules it demonstrates |
|---|---|
| 01–03 | Masked values never on cards; lock state in text and icon; locked state hides names |
| 04–05 | Platform wording table; biometric button not auto-triggered; consequences in words |
| 06–07 | Reveal timeout; copy countdown in text; fixed-length masks; dropdown items with descriptions |
| 08–09 | Deny as default focus; timeout counts as deny; outcome stated in words |
| 10–11 | Environment names plus icon, not color alone; plaintext export warning; Production off by default |
| 12 | Counts paired with labels; one action per problem |

Screen-reader output, keyboard order and text scaling can't be verified on static boards. Those checks become acceptance criteria for #205 and #206, tested with VoiceOver on macOS and NVDA and Narrator on Windows.
