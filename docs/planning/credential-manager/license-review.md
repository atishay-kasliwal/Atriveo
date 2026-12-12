# Licensing review for the credential modules

Status: **planning research, not legal advice.** Refs #124 and V1-04. Atriveo is licensed under Apache-2.0 ([LICENSE](../../../LICENSE)). License texts were read directly from each upstream repository on 2026-12-11. Commits are listed in [reference-research.md](reference-research.md).

## Summary

| Source | License | May Atriveo copy code? | How we use it |
|---|---|---|---|
| bitwarden/clients | GPL-3.0 by default. Bitwarden License v1.0 in `bitwarden_license/` | **No.** GPL-3.0 code cannot be added to an Apache-2.0 project without making the combined work GPL-3.0. The Bitwarden License is source-available and not open source | Functional and architectural reference only. Clean-room rule below |
| bitwarden/sdk-internal | GPL-3.0 **or** Bitwarden SDK License v2.0. `bitwarden_license/` is SDK License only | **No.** The SDK License limits use to "Compatible Applications" that work with Bitwarden's servers. The GPL option has the same problem as above | Reference only |
| Bitwarden trademarks | No trademark grant | No use as branding | Name appears only as a factual import source ("Import from Bitwarden") |
| Infisical and Infisical CLI | MIT outside `ee/`. `ee/` uses a separate commercial license | Yes for MIT parts, with the copyright and permission notice. **Never** from `ee/` | Mostly a functional reference. Any adapted snippet keeps its MIT notice |
| Gitleaks | MIT | Yes, with the copyright and permission notice | Rule pack adapted into a Rust rule set, with attribution in `NOTICE` and the rule file header |

Apache-2.0 and MIT are compatible: MIT-licensed material can be included in an Apache-2.0 project if the MIT notice is kept.

## Candidate data and libraries to confirm in V1-08

| Candidate | Expected license | Note |
|---|---|---|
| zxcvbn (password strength, Rust port) | MIT | Confirm the port's license and its bundled frequency lists |
| EFF diceware word lists | CC BY 3.0 US | Attribution required in the app and `NOTICE` |
| Public Suffix List | MPL-2.0 | Data file. Keep the MPL notice and source link. MPL is file-level copyleft, so changes to the list file itself stay MPL |
| Argon2id (RustCrypto `argon2`) | Apache-2.0 OR MIT | Fits the existing allowlist |
| `chacha20poly1305`, `zeroize`, `getrandom` | Apache-2.0 OR MIT | Already approved in ADR 0004 |
| WebAuthn/CTAP library | To be found | Some candidates are MPL-2.0 or GPL. Check before choosing |

None of these is added by this plan. Each goes through [dependency intake](../../architecture/dependency-intake.md) and the license check (`scripts/check-licenses.mjs`).

## Interoperability is allowed

Reading documented export formats (Chrome and Firefox password CSV, Bitwarden JSON and encrypted JSON, `.env` files) is interoperability. Atriveo implements these readers from format documentation and synthetic samples, not from Bitwarden or Infisical code.

## Clean-room rule (approved by the owner as D18, 2026-12-11)

1. Do not copy, translate line by line or paste code, tests or comments from GPL-licensed, Bitwarden-licensed or other source-available projects into Atriveo.
2. Contributors may read those projects to understand behavior. Write designs in our own words first, then implement from the design.
3. MIT or Apache-2.0 material may be adapted only with its notice kept, and only after the dependency intake review.
4. Add a checkbox to the PR template for credential-module PRs: "No code was copied from GPL or source-available projects."
5. If copied code is found, remove it and re-implement from the design. Record what happened in the PR.

## Open questions for the owner

- Confirm the clean-room rule.
- Confirm that "Import from Bitwarden" and provider names (OpenAI, Anthropic, GitHub, AWS, Stripe, Cloudflare) are used only as plain text labels, with no logos.
