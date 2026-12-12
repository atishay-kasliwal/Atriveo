# Contributor guide

A starting point for anyone who wants to work on Atriveo. It collects what is spread across the README, CONTRIBUTING.md, AGENTS.md and the architecture docs, and adds the setup details a new contributor tends to trip over. Refs #99.

This guide grants no approval. Every change still follows [CONTRIBUTING.md](../../CONTRIBUTING.md) and the approval gates in the [roadmap](../planning/roadmap.md).

## 1. Read these first

| Document | Why |
|---|---|
| [README](../../README.md) | What Atriveo is, its current status and the setup commands |
| [CONTRIBUTING.md](../../CONTRIBUTING.md) | The issue, branch, PR, review and merge cycle |
| [AGENTS.md](../../AGENTS.md) | Authorship, approval gates and privacy rules that apply to every change |
| [Flowcharts and change rule](../planning/flowchart.md) | The approved flows. A change to behavior, storage, scope or privacy boundaries updates the charts in the same PR |
| [Architecture review package](../architecture/README.md) | How the app is split between Rust and the interface, and why |

## 2. Set up locally

The commands and pinned versions are in the README under [Development setup](../../README.md#development-setup). These notes cover what the table leaves out.

- **Node and npm versions are enforced.** `.npmrc` sets `engine-strict=true`, so `npm ci` refuses any Node other than 26.10 and any npm other than 11.19. Use a version manager that reads `.node-version`, then `npm install --global npm@11.19.1 --ignore-scripts`, which is what CI does.
- **Install scripts are off.** `.npmrc` sets `ignore-scripts=true`. Do not turn it back on to make a package install.
- **Playwright needs a browser once.** Run `npx playwright install chromium-headless-shell` before the first `npm test`. On Linux, add `--with-deps` to get the system libraries.
- **Rust installs itself.** `rust-toolchain.toml` pins Rust 1.100.1 with clippy and rustfmt, and rustup downloads it on the first `cargo` command.
- **Platforms.** macOS and Windows are the targets. CI builds and tests the desktop app on macOS 15 and Windows 2025, and runs the web build, UI tests and dependency checks on Ubuntu. Linux is not a supported target, but the Rust tests do build there if the Tauri system libraries are installed. On Ubuntu 24.04 that is `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libsoup-3.0-dev`, `libjavascriptcoregtk-4.1-dev`, `librsvg2-dev` and `libayatana-appindicator3-dev`.
- **Windows needs Strawberry Perl** to build OpenSSL for SQLCipher. The README explains the `OPENSSL_SRC_PERL` setting.
- **OS key store test.** One Rust test writes a throwaway item to the macOS Keychain or Windows DPAPI. It is skipped unless `ATRIVEO_KEYSTORE_TESTS=1` is set. CI sets it. Set it locally only if you are happy for a test item to be created and removed.

Before you open a PR, run the checks that match your change:

| Change | Checks |
|---|---|
| Interface (`src/`, `tests/`) | `npm run build` and `npm test` |
| Rust (`src-tauri/`) | `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check`, `cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`, `cargo test --locked --manifest-path src-tauri/Cargo.toml` |
| Dependencies | `node scripts/check-licenses.mjs`, then follow [dependency intake](../architecture/dependency-intake.md) |
| Documentation only | Check links, diagrams and consistency with the PRD, roadmap and issues. No app tests are needed |

## 3. Use synthetic data only

Atriveo handles private clipboard content, so nothing real goes into the repository, tests, screenshots or issues.

- **Interface samples** live in `SAMPLE_ITEMS` in [`src/model.ts`](../../src/model.ts). They are bundled, invented items, and nothing is read from the clipboard or disk. Add new samples there.
- **UI tests** in [`tests/`](../../tests/) never touch the real clipboard. They replace `navigator.clipboard` with a function that fails the test if it is called, and they stand in for the native side by defining `window.__TAURI_INTERNALS__` with a small `invoke` mock. Follow the same pattern for new tests.
- **Rust tests** use invented byte strings and paths such as `/synthetic/example`, and create their files in a fresh folder under the system temp directory named after the test and process.
- **Look-alike secrets.** Do not commit strings shaped like real provider keys, even fake ones. They trip GitHub secret scanning and teach readers the wrong habit. Build them at runtime in the test if you need one.
- **Screenshots and evidence** use the sample content only. Check that no personal file names, account names or notifications are visible.

## 4. The contribution cycle in brief

The full rules are in [CONTRIBUTING.md](../../CONTRIBUTING.md). In short:

1. Find or create the tracking issue, and check its acceptance criteria, blockers and approval gates.
2. Branch from current `main` as `<type>/<issue-number>-<short-description>`, for example `docs/99-contributor-guide`.
3. Commit with author and committer `Atishay Kasliwal <katishay@gmail.com>` on branches published for the owner, and add no tool attribution or co-author trailers. The PR policy check rejects them.
4. Open a PR with the [template](../../.github/PULL_REQUEST_TEMPLATE.md). Use `Refs #n` for partial work and `Closes #n` only when the whole issue is done.
5. Record exact verification, and say which checks did not run and why.
6. Wait for the owner's review and explicit merge authorization.

## 5. Architecture decisions

| ADR | Decision | Status |
|---|---|---|
| [0001](../architecture/decisions/0001-desktop-stack.md) | Tauri 2, Rust, React with TypeScript, SQLite with FTS5 and local managed files | Accepted by owner, 2026-12-10 |
| [0002](../architecture/decisions/0002-service-boundaries.md) | Rust owns capture, privacy, storage and OS actions; the interface gets narrow, validated commands | Accepted as direction, 2026-12-10 |
| [0003](../architecture/decisions/0003-history-protection.md) | Encrypted history with keys protected by the OS, and no plaintext fallback | Accepted as direction, 2026-12-10 |
| [0004](../architecture/decisions/0004-storage-crypto-dependencies.md) | SQLCipher, XChaCha20-Poly1305 STREAM and key-store libraries, pins and the 14-day version policy | Accepted by owner, 2026-12-11 |

New ADRs go in [`docs/architecture/decisions/`](../architecture/decisions/) with the next number. Mark one proposed until the owner's approval is recorded on its issue, and add it to this table and the [architecture README](../architecture/README.md) in the same PR.

## 6. What to expect from review

- During the solo-maintainer phase GitHub requires a PR but no independent approval. The owner reviews scope, acceptance criteria, approval gates and risks, and records review and merge authorization in the PR. [CODEOWNERS](../../.github/CODEOWNERS) names the maintainer.
- Authors cannot approve their own PR, and nobody records an approval on someone else's behalf.
- Feedback is addressed with new commits on the same branch. Force pushes and history rewrites need the owner's say.
- `main` takes squash merges only, requires resolved conversations and is protected for administrators too.
- Security-sensitive vault work needs the separate independent reviews named in its issues.
- An issue closes only when all its acceptance criteria are met.

## Not covered yet

This guide is part of #99. Still open on that issue:

- A maintainer walkthrough of this setup on clean macOS and Windows machines.
- The code of conduct and a verified enforcement contact.
- Platform behavior and privacy limits for future features, which belong in each feature's own docs.
