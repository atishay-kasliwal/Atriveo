# Scratch harness for V1-03 (#138): not for merge

Evidence for `docs/planning/credential-manager/gitleaks-evaluation.md`. The branch is kept unmerged, as V1-03 requires. The harness reads a Gitleaks config as data and uses only synthetic, randomly generated text. No real credentials are stored anywhere.

Run (offline, with the repository's crate cache):

    gh api "repos/gitleaks/gitleaks/contents/config/gitleaks.toml?ref=5f6ec56cfa6f" -H 'Accept: application/vnd.github.raw' > /tmp/gl/gitleaks.toml
    CARGO_HOME=<repo>/.local-state/cargo cargo build --release --offline
    ./target/release/gl-eval /tmp/gl/gitleaks.toml
