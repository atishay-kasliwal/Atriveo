# Clipboard competitor research

Research date: 2026-12-10. Desk research from primary product pages/repositories, not hands-on application testing. Vendor statements are claims, not security audit evidence. No proprietary assets copied. Absence from a page does not prove absence from a product.

| Product | Evidence-based observation | Implication for Atriveo |
|---|---|---|
| Copy Haste | Advertises categorized clipboard content, search, previews and pins; macOS product with free/premium tiers | Categorization is established; differentiate through user-controlled columns/dock, equal Windows support and free core, rather than claiming invention |
| Paste | Presents a visual clipboard timeline, search, reusable pinboards and Apple-device sync; offers paid plans | Visual retrieval is established; an offline cross-platform workspace can serve a different need without compulsory payment |
| Maccy | Official repository describes a lightweight native, keyboard-first, free/open-source macOS manager with pinning and ignore controls | Treat fast summon and keyboard use as baseline quality; avoid utility sprawl that degrades speed |
| CopyQ | Official site documents customizable tabs, editing, filtering, shortcuts, scripting and Windows/macOS/Linux support | Open-source cross-platform customization already exists; prove simpler discoverability and workspace ergonomics through usability tests |
| PasteBar | Official site/repository describes free/open-source Mac/Windows support, searchable history, collections/boards, local storage and backup | Free/local/cross-platform alone is insufficient differentiation; compare workspace control, privacy comprehension and performance with evidence |

## Proposed differentiators to validate

1. One horizontal row of independently scrolling category stacks with instant minimize/restore, persistent dock and user-defined widths/order; test retrieval tasks at narrow and wide sizes.
2. A coherent seven-category launch workspace that offers safe local OCR, code/JSON utilities and color reuse without requiring AI or network access.
3. Privacy states users understand: pre-storage exclusion, visible pause/private session, clear retention and scoped optional requests; test users' predictions of what is saved or sent.
4. Equal macOS/Windows attention with documented differences and measured responsiveness rather than unsupported parity promises.
5. A future vault with explicit isolation and independent review, rather than treating a protected collection as a password manager. This is a security commitment, not a launch differentiator.

These are product hypotheses. Conduct scenario-based testing with developers/designers/students/general users before claiming superiority. Compare search-to-paste time, capture reliability, keyboard steps, layout recovery, memory/CPU and privacy comprehension using equivalent synthetic histories.

## Sources

- [Copy Haste official product](https://www.copyhaste.app/): category and local-processing claims. Published pricing placeholders make exact paid price uncertain; no price quoted.
- [Paste official product](https://pasteapp.io/), [pricing](https://pasteapp.io/pricing), [privacy](https://pasteapp.io/privacy): Apple platforms, paid access, local/iCloud storage and disclosed usage analytics. Optional AI/integrations are evolving; not used to claim uniqueness.
- [Maccy official repository](https://github.com/p0deje/Maccy): source of platform, keyboard, pinning and exclusion claims; official site is maccy.app. Search surfaced impersonation/unverified domains, which were excluded from evidence.
- [CopyQ official site](https://hluk.github.io/CopyQ/), [repository](https://github.com/hluk/CopyQ): tabs, editing/scripting and supported platforms. Minimum OS versions differ between older pages; verify during future hands-on testing.
- [PasteBar official site](https://www.pastebar.app/), [repository](https://github.com/PasteBar/PasteBarApp): free/open-source, local storage and organization claims. Protected collections are not assumed equivalent to independently audited credential storage.

## Open evidence gaps

No binaries executed; no comparative benchmarks, security audits, accessibility tests or complete feature-absence claims. Verify current license texts, OS requirements and actual network behavior before copying dependencies or publishing a comparison. Product names and claims may change.

## Current-source update

The current Copy Haste support/privacy/changelog pages were retrieved directly during the UI research follow-up on 2026-12-10–11 UTC. The privacy text now describes opt-in pin/settings sync and direct website requests for metadata; earlier blanket no-sync/no-network interpretations must not be treated as current facts. [Current privacy policy](https://www.copyhaste.app/privacy). See the [end-to-end UI/UX report](../design/ui-ux-research.md) and [source register](../design/research/sources.md) for observed visuals, reported behavior, original proposals and unverified areas.
