# Security policy

Atriveo keeps clipboard history on your device, encrypted. Reports that help protect that data are welcome.

## Supported versions

Atriveo has not had a release yet. Until the first beta, only the `main` branch is supported, and fixes land there. This section will list supported releases once they exist.

## Reporting a vulnerability

**Please report privately. Don't open a public issue, discussion or pull request.**

Use GitHub's private vulnerability reporting: open the repository's **Security** tab and choose **Report a vulnerability** ([direct link](https://github.com/atishay-kasliwal/Atriveo/security/advisories/new)). Only the maintainer can see the report.

Please include:

- what an attacker could do, and what they need first (for example, local access, or a crafted file on the clipboard)
- the steps to reproduce, the Atriveo commit or version, and the OS version (macOS or Windows)
- a proof of concept if you have one

**Use synthetic data only.** Never send real clipboard contents, passwords, keys, tokens or other personal data, and don't attach a copy of your own history database.

## What happens next

Atriveo has one maintainer, so these are targets rather than guarantees:

- **Acknowledgement:** within 7 days.
- **Initial assessment** (confirmed or not, and severity): within 14 days.
- **Fix:** as soon as practical, according to severity. You'll get updates in the private advisory.
- **Disclosure:** coordinated with you. Once a fix is available, a GitHub security advisory is published and you're credited if you want to be. If no fix is ready after 90 days, we'll agree a disclosure date together.

## Scope

In scope: the Atriveo desktop app in this repository, including clipboard capture, encrypted storage, the image preview helper and the app's commands. The [threat model](docs/architecture/threat-model.md) describes what Atriveo tries to protect against.

Out of scope:

- attacks that need an already compromised user account or administrator access on the same machine
- social engineering and physical attacks
- vulnerabilities in the OS, the webview or third-party dependencies that Atriveo doesn't make worse (please report those upstream; tell us too if Atriveo is affected)
- the website (`website/`), unless the issue affects the app or its downloads
