# Website and contributor flows

Tracking #117/#118; related #99/#64. Website work is isolated from the desktop app, its source and its build pipeline. This chart does not authorize production publication or app feature work.

```mermaid
flowchart TD
    A[Visitor reads the product and honest development status] --> B{How would they like to help?}
    B --> C[Search existing GitHub issues]
    C --> D{Existing issue covers the work?}
    D -->|Yes| E[Discuss scope and dependencies]
    D -->|No| F[Use the matching issue template with synthetic examples]
    F --> E
    E --> G[Issue branch and draft PR]
    G --> H[CLI policy checks and relevant tests]
    H --> I[Maintainer review and corrections]
    I --> J{Explicit owner merge authorization?}
    J -->|No| I
    J -->|Yes| K[Protected PR merge and follow-up]
```

```mermaid
flowchart TD
    A[Website loads bundled assets] --> B{Production host and valid GA ID?}
    B -->|No| C[No analytics tag or network request]
    B -->|Yes| D{Valid saved opt-in?}
    D -->|No choice| E[Offer equally usable accept and decline actions]
    D -->|Denied| C
    E -->|Decline| C
    E -->|Allow| F[Load GA4 with advertising consent denied]
    D -->|Granted| F
    F --> G[Allowlisted routes and event values only]
    G --> H{Visitor withdraws consent?}
    H -->|Yes| I[Disable collection, remove accessible GA cookies and reload without tag]
    H -->|No| G
```

Website analytics is separate from desktop clipboard processing. The implementation strips URL queries/fragments/referrers and rejects unknown route/action strings. It cannot recall already sent requests or certify Google's whole service. Consent expires after 90 days. The personal portfolio is untouched; a shared GA stream can be separated by hostname.

```mermaid
flowchart TD
    A[Website-only PR or branch push] --> B[Unit, policy, static and build checks]
    B --> C[Browser consent, navigation and accessibility checks]
    C --> D[Review artifacts and owner-authorized merge]
    D --> E[Manual production workflow from main]
    E --> F[Required reviewer and no admin bypass]
    F --> G[Validate immutable main-history SHA and deployment secrets]
    G --> H[Build and deploy separate Cloudflare website project]
    H --> I[Verify actual URL and analytics consent behavior]
```

No automatic public deployment on PRs. A missing credential, reviewer gate or valid source stops production. No wildcard subdomain routes, old-project deletion or personal-domain replacement is part of this flow. Update this document with any change to visitor behavior, event payloads, deployment gates or contributor policy.

## Inspecting the design study

The study is an approved visual direction, not a functional app. Its status is visible above the image. The desktop workspace remains one row in the illustration.

```mermaid
flowchart LR
    A[Open homepage] --> B[Read design-study status]
    B --> C{Screen width}
    C -->|Wide| D[View full workspace and dock]
    C -->|Narrow| E[Scroll preview horizontally by touch or keyboard]
    E --> D
    D --> F[Switch light or dark study]
    F --> G[Open matching full-size SVG if desired]
```

This review refinement changes only website presentation. It does not change the approved app layout, storage boundaries, roadmap dependencies or application approval gates.

## Product-site exploration revision

Tracking #117. The owner requested wider product imagery, a laptop presentation and less document-like homepage copy. The page now introduces the product visually before the contribution paths. App behavior, storage, launch categories and release approval gates do not change.

```mermaid
flowchart LR
    A[See labeled laptop product visualization] --> B[Explore seven planned category examples]
    B --> C[Select category by click or arrow keys]
    C --> D[Read matching synthetic example and planned behavior]
    D --> E[Inspect real approved light or dark design study]
    E --> F[Follow roadmap, open an issue or read PR guidance]
```

Examples are illustrative, not a working clipboard or credential vault. Images are bundled locally. No clipboard read, account requirement, analytics event type or external request is added. The same explicit consent and protected publication flows remain in force. Without JavaScript the first example, category inventory, design image and contribution links remain readable; reduced motion removes category transitions.

## Revised art-direction selection

The owner rejected the published visual direction as a whole. Review three full-page concepts in [art-direction-review.md](art-direction-review.md) before another website rebuild. These are design artworks, not functional websites or released-app screenshots.

```mermaid
flowchart LR
    A[Review three original website concepts] --> B[Owner selects visual direction]
    B --> C[Implement real responsive HTML and interactions]
    C --> D[Build, browser, accessibility and visual review]
    D --> E[Explicit owner merge authorization]
    E --> F[Existing protected release workflow]
```

Application scope, storage/security boundaries, category requirements, analytics consent and existing release protections are unchanged. Artwork cannot substitute for implementation, accessibility testing or approval.
