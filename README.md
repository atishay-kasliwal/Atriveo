# Atriveo

A proposed free, open source, privacy-focused clipboard workspace for macOS and Windows.

**Status: application foundation in development. There is no installer and no clipboard capture yet.** Product, selected visual design, stack and architecture direction are owner approved. Development is authorized only for the foundation slice (#33/#34). Atriveo uses Apache-2.0.

The planned workspace combines text, code, links, images, colors, files and permanent snippets in customizable horizontal columns with a minimized category dock. Core workflows will operate offline without compulsory accounts, subscriptions, AI or cloud services. A separately reviewed credential vault is future scope and is not functional.

Start with the [planning index](docs/planning/README.md), [product requirements](docs/planning/prd.md), [competitor research](docs/planning/competitor-research.md) and [roadmap](docs/planning/roadmap.md).

A [password manager and developer secrets manager plan](docs/planning/credential-manager/README.md) is proposed for owner review. It is not functional and not authorized for development.

Work beyond the foundation slice, such as clipboard capture, encrypted history and the vault, needs its own recorded approval first.

[Roadmap Project](https://github.com/users/atishay-kasliwal/projects/1) · [All issue links and verified planning report](docs/planning/operation-report.md)

Start with the [plain-language flowcharts and change rule](docs/planning/flowchart.md).

All changes follow the [issue, branch, PR, review and merge rules](CONTRIBUTING.md).

Review the [end-to-end UI/UX research and original concepts](docs/design/README.md). Product and selected visual design are approved; interactive/platform validation and development readiness remain tracked.

Review the [development readiness report](docs/planning/readiness-review.md) and [refined implementation backlog](docs/planning/implementation-backlog.md).

## Development setup

The foundation runs entirely offline with synthetic sample content. It never reads your clipboard.

**Prerequisites** (pinned in the repository):

- Node.js 26.10 (`.node-version`) and npm 11.19.1
- Rust 1.100.1 (`rust-toolchain.toml`, installed automatically by rustup)
- macOS: Xcode Command Line Tools. Windows: Microsoft C++ Build Tools, the WebView2 runtime (preinstalled on Windows 11) and [Strawberry Perl](https://strawberryperl.com/), which builds OpenSSL for SQLCipher. If another Perl comes first on `PATH`, for example Git Bash's, set `OPENSSL_SRC_PERL` to Strawberry Perl's `perl.exe`. NASM is optional.

**Commands**

| Command | What it does |
|---|---|
| `npm ci` | Install exact JavaScript dependencies. Install scripts are disabled by `.npmrc` |
| `npm run dev` | Browser-only workspace preview at http://127.0.0.1:1420 |
| `npm run desktop:dev` | Run the desktop app with live reload |
| `npm run build` | Type check, boundary check and production web build |
| `npm test` | Playwright UI tests. Run `npx playwright install chromium-headless-shell` once first |
| `npm run desktop:build` | Release desktop build without an installer |
| `cargo test --manifest-path src-tauri/Cargo.toml` | Rust unit tests |
| `node scripts/check-licenses.mjs` | Check every dependency license against the allowlist |

CI runs the same checks on Ubuntu, macOS 15 and Windows 2025, plus license, advisory and PR-policy checks. See [dependency policy](docs/architecture/dependency-intake.md) before adding a dependency.

Preferences are stored in the app's local data directory. See [application lifecycle](docs/architecture/application-lifecycle.md) for platform paths and behavior.

License: [Apache-2.0](LICENSE). Third-party components retain their own licenses and required notices.

## Security

Please report vulnerabilities privately; see [SECURITY.md](SECURITY.md).
