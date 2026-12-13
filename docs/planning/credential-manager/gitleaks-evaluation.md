# Gitleaks rules for local credential detection: evaluation

Status: **planning research for V1-03 ([#138](https://github.com/atishay-kasliwal/Atriveo/issues/138)), proposal only.** It adds no dependency and no product code. Measured on 2026-12-11 on an Apple M3 laptop running macOS 27.2.1, using Rust 1.100.1 with `regex` 1.13.2, `aho-corasick` 1.1.5 and `toml` 1.2.3 from the offline crate cache. The Gitleaks config is [`config/gitleaks.toml` at `5f6ec56cfa6f`](https://github.com/gitleaks/gitleaks/blob/5f6ec56cfa6f/config/gitleaks.toml) (MIT). All test text was generated randomly at run time. No real credentials were used, and no generated key is stored. Harness: branch [`test/138-gitleaks-eval-harness`](https://github.com/atishay-kasliwal/Atriveo/tree/test/138-gitleaks-eval-harness/spikes/138-gitleaks-eval) at `27ca37a`, kept unmerged as the issue requires.

## Results

### 1. Regex compatibility

| Mode | Rules compiled | Notes |
|---|---|---|
| Rust `regex` defaults (Unicode on, 10 MiB size limit) | 218 of 221 | `generic-api-key`, `pypi-upload-token` and `vault-batch-token` exceed the default size limit. Unicode `\w` is far larger than ASCII `\w` |
| `regex::bytes` with Unicode off (ASCII `\w`, `\d`, `\s`, `\b`, as in Go RE2) | **221 of 221** | One rule has only a file path pattern and does not apply to clipboard text. Compiling all rules takes about 15 ms |

**Recommendation:** use `regex::bytes::RegexBuilder` with `unicode(false)`. This matches Go's ASCII character classes, so rules behave as their authors intended, and every rule compiles with no rewriting. A successful compile does not prove identical behavior. Before shipping, run a differential test against the Gitleaks binary on the same synthetic corpus.

### 2. Rule shape matters for clipboard use

- **120 self-identifying rules** recognize a token by its own format, for example `ghp_`, `sk-ant-api03-`, `AKIA` or `sk_live_`. They work on a bare copied token.
- **101 context-dependent rules** need a keyword and an assignment before the value, as in `CLOUDFLARE_API_KEY=...`. A bare copied token does not match them.
- Every rule has keywords, so a keyword prefilter can skip most rules.

Detection of synthetic, format-valid fake keys:

| Fake key format | Bare token copied | Copied as `KEY=value` |
|---|---|---|
| OpenAI project key | openai-api-key | openai-api-key |
| Anthropic API key | anthropic-api-key | anthropic-api-key |
| GitHub classic PAT | github-pat | github-pat, generic-api-key |
| GitHub fine-grained PAT | github-fine-grained-pat | github-fine-grained-pat |
| AWS access key ID | aws-access-token | aws-access-token |
| Stripe secret key | stripe-access-token | stripe-access-token, generic-api-key |
| Cloudflare API token | **not detected** | cloudflare-api-key, generic-api-key |
| Cloudflare global API key | **not detected** | cloudflare-global-api-key, generic-api-key |

Cloudflare API tokens and global keys have no distinctive format, so a bare copy cannot be recognized. Users will need the manual save action and the existing privacy controls (#61) for them.

### 3. False positives

The harness applies Gitleaks' allowlist semantics: rule allowlists with `secret`, `match` and `line` targets, rule stopwords, and global allowlist regexes and stopwords. Path allowlists are skipped because clipboard text has no file path.

| Synthetic negative set (20,000 lines each) | Lines flagged | Rules responsible |
|---|---|---|
| Developer-like text: prose, git SHAs, UUIDs, SHA-256 values, URLs, base64 blobs, code, colors, random IDs, low-entropy `token = "..."` | **0 (0.00%)** | None |
| Hard negatives: assignment-shaped non-secrets such as `api_key = "${API_KEY}"`, placeholders, `*_name`, `*_url`, `*_id = <uuid>`, `*_sha = <hex>`, comments and `os.environ[...]` | **3,713 (18.57%)** | `generic-api-key` 3,431, `cloudflare-api-key` 278, `hashicorp-tf-password` 4. All are context-dependent rules |

No self-identifying rule produced a false positive in either set. Almost all hard-negative hits were UUIDs or hex hashes assigned to names containing `key`, `secret`, `token` or `password`. The other templates (placeholders, environment lookups, URLs, comments) were allowlisted or had too little entropy.

### 4. Latency (keyword prefilter versus running every rule)

| Input size | Prefilter p50 / p95 | All rules p50 / p95 |
|---|---|---|
| 64 B | 0.000 / 0.009 ms | 0.066 / 0.678 ms |
| 1 KiB | 0.004 / 0.015 ms | 0.234 / 0.646 ms |
| 16 KiB | 0.082 / 0.314 ms | 2.445 / 4.684 ms |
| 256 KiB | 1.809 / 1.988 ms | 38.1 / 40.6 ms |

With the prefilter, scanning fits easily inside the draft 100 ms capture-to-available budget, even for large text copies. These timings are from one M3 laptop. They still need to be measured on the reference machines for each OS (#70).

## Recommendations for V5-02 and #60

1. **Port the rule pack into a bundled, versioned Rust rule set.** Compile with ASCII semantics, keep the MIT notice and record the upstream commit. Never download rules at runtime.
2. **Use two confidence tiers.**
   - **High confidence (self-identifying rules):** exclude from ordinary history and, if the user turned it on, offer the save prompt with the provider name (V5-04).
   - **Low confidence (context-dependent rules, including `generic-api-key`):** do not offer the save prompt. Whether these values are kept out of history is a product decision for #60 (decision D06). Excluding them protects more secrets but would drop some legitimate copies, such as `*_id = <uuid>` lines.
3. **Add Atriveo allowlists for clipboard use**, for example UUID-shaped and pure-hex values in the low tier. Measure them against the same corpus so recall on the provider fixtures does not drop.
4. **Use the keyword prefilter** with Aho-Corasick on lowercased text. Bound input size, and scan large copies only up to a documented limit.
5. **Build a differential test against Gitleaks** on synthetic fixtures before release, so rule updates cannot silently change behavior.
6. **Be honest in the UI.** Some providers, such as bare Cloudflare tokens, cannot be detected by format alone.

## Limits of this evaluation

- The harness approximates Gitleaks matching. It does not split text into fragments, decode base64 or percent-encoding, or apply path allowlists.
- The corpora are synthetic. Real clipboard text will produce different rates. The numbers compare rule tiers; they are not product accuracy claims.
- Go and Rust behavior was compared by compile result and spot checks only. A differential test is still needed.
