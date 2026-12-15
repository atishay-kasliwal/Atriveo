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


## Product-first website with actual interface captures

The owner rejected the generated hardware scenes and all three generated art directions. This revision uses only captures of the actual application browser-preview build with bundled synthetic samples. It does not change desktop application code or native security/storage behavior.

```mermaid
flowchart LR
    A[Read product purpose and development status] --> B[Inspect actual light or dark browser-preview capture]
    A -->|Try sample search| D[Try local search over bundled sample entries]
    B --> D
    D --> E{Matching examples?}
    E -->|Yes| F[Show matching static samples and count]
    E -->|No| G[Show empty state and clear/search suggestions]
    F --> C[Read copy, find and reuse workflow]
    G --> C
    C --> H[Inspect real dock detail and privacy principles]
    H --> I[Roadmap, issue or pull request guidance]
```

Visitors can jump straight to the sample search from the introduction or scroll past the preview to reach it. The workflow explanation follows the examples. Sample search is a website-only explanatory feature. It reads no clipboard, makes no external request, persists no query and adds no analytics event. Queries are bounded to 200 characters, matched as plain text and never injected into HTML. Without JavaScript all six sample entries remain visible and the input is disabled. Captures retain development/clipboard-off indicators; synthetic browser-preview evidence is not a native-platform or release-readiness claim. The owner-authorized PR/review/protected-release flow stays unchanged.
