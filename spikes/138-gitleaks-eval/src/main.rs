//! Scratch evaluation for V1-03 (#138). Not part of Atriveo.
//! Reads a Gitleaks config as data and measures Rust regex compatibility,
//! rule shape, scan latency and false positives on synthetic text only.
use aho_corasick::{AhoCorasick, MatchKind};
use regex::bytes::{Regex as BRegex, RegexBuilder as BBuilder};
use regex::RegexBuilder;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::time::Instant;

#[derive(Deserialize)]
struct Config { rules: Vec<Rule>, #[serde(default)] allowlist: Allow }

#[derive(Deserialize, Clone)]
struct Rule {
    id: String,
    regex: Option<String>,
    path: Option<String>,
    entropy: Option<f64>,
    #[serde(default)]
    keywords: Vec<String>,
    #[serde(rename = "secretGroup")]
    secret_group: Option<usize>,
    #[serde(default)]
    allowlists: Vec<Allow>,
}

#[derive(Deserialize, Clone, Default)]
struct Allow {
    #[serde(default)]
    regexes: Vec<String>,
    #[serde(rename = "regexTarget")]
    regex_target: Option<String>,
    condition: Option<String>,
    #[serde(default)]
    paths: Vec<String>,
    #[serde(default)]
    stopwords: Vec<String>,
}

struct Compiled {
    rule: Rule,
    re: BRegex,
    /// (target, regex): target is "secret", "match" or "line".
    allow: Vec<(String, BRegex)>,
}
static mut GLOBAL_ALLOW: Vec<BRegex> = Vec::new();
static mut GLOBAL_STOP: Vec<String> = Vec::new();

fn entropy(b: &[u8]) -> f64 {
    if b.is_empty() { return 0.0; }
    let mut c = [0usize; 256];
    for &x in b { c[x as usize] += 1; }
    let n = b.len() as f64;
    c.iter().filter(|&&k| k > 0).map(|&k| { let p = k as f64 / n; -p * p.log2() }).sum()
}

/// Deterministic PRNG so every run uses the same synthetic text.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 { self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); self.0 >> 33 }
    fn pick(&mut self, s: &[u8]) -> u8 { s[(self.next() as usize) % s.len()] }
    fn string(&mut self, alphabet: &[u8], n: usize) -> String { (0..n).map(|_| self.pick(alphabet) as char).collect() }
}

const ALNUM: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
const URLSAFE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-";
const HEX: &[u8] = b"0123456789abcdef";
const UPPER32: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// Is this a "semi-generic" rule that needs a keyword and an assignment before the secret?
fn context_dependent(re: &str) -> bool { re.contains("(?:=|>|:{1,3}=|\\|\\||:|=>|\\?=|,)") }

/// Returns (rule id, secret) for matches that pass entropy and allowlists.
fn scan(text: &[u8], rules: &[Compiled], ac: &AhoCorasick, kw_rule: &[Vec<usize>], always: &[usize], prefilter: bool) -> Vec<(String, String)> {
    let mut cand: Vec<usize> = always.to_vec();
    if prefilter {
        let lower = text.to_ascii_lowercase();
        let mut seen = vec![false; rules.len()];
        for m in ac.find_overlapping_iter(&lower) {
            for &r in &kw_rule[m.pattern().as_usize()] { if !seen[r] { seen[r] = true; cand.push(r); } }
        }
    } else {
        cand = (0..rules.len()).collect();
    }
    let mut out = Vec::new();
    for &i in &cand {
        let c = &rules[i];
        for caps in c.re.captures_iter(text) {
            let secret = match c.rule.secret_group {
                Some(g) => caps.get(g).map(|m| m.as_bytes()),
                None => (1..caps.len()).filter_map(|g| caps.get(g)).map(|m| m.as_bytes()).find(|b| !b.is_empty())
                    .or_else(|| caps.get(0).map(|m| m.as_bytes())),
            }.unwrap_or_default();
            if let Some(min) = c.rule.entropy { if entropy(secret) < min { continue; } }
            let whole = caps.get(0).unwrap().as_bytes();
            if c.allow.iter().any(|(t, a)| match t.as_str() { "match" => a.is_match(whole), "line" => a.is_match(text), _ => a.is_match(secret) }) { continue; }
            let s = String::from_utf8_lossy(secret).to_lowercase();
            if c.rule.allowlists.iter().any(|a| a.stopwords.iter().any(|w| s.contains(&w.to_lowercase()))) { continue; }
            #[allow(static_mut_refs)]
            unsafe {
                if GLOBAL_ALLOW.iter().any(|a| a.is_match(secret)) { continue; }
                if GLOBAL_STOP.iter().any(|w| s.contains(w.as_str())) { continue; }
            }
            out.push((c.rule.id.clone(), String::from_utf8_lossy(secret).into_owned()));
        }
    }
    out
}

fn pct(mut v: Vec<f64>, p: f64) -> f64 { v.sort_by(|a, b| a.partial_cmp(b).unwrap()); v[((v.len() as f64 - 1.0) * p).round() as usize] }

fn main() {
    let path = std::env::args().nth(1).expect("config path");
    let cfg: Config = toml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let total = cfg.rules.len();
    #[allow(static_mut_refs)]
    unsafe {
        GLOBAL_ALLOW = cfg.allowlist.regexes.iter().filter_map(|x| BBuilder::new(x).unicode(false).build().ok()).collect();
        GLOBAL_STOP = cfg.allowlist.stopwords.iter().map(|w| w.to_lowercase()).collect();
        println!("global_allow_regexes={} global_stopwords={}", GLOBAL_ALLOW.len(), GLOBAL_STOP.len());
    }
    let regex_rules: Vec<&Rule> = cfg.rules.iter().filter(|r| r.regex.is_some()).collect();
    println!("rules_total={total} with_regex={} path_only={}", regex_rules.len(), cfg.rules.iter().filter(|r| r.regex.is_none() && r.path.is_some()).count());

    // 1. Compatibility under three modes.
    let mut fail_unicode = Vec::new();
    let mut fail_ascii = Vec::new();
    let mut fail_default_size = Vec::new();
    let mut compiled = Vec::new();
    for r in &regex_rules {
        let src = r.regex.as_ref().unwrap();
        if let Err(e) = RegexBuilder::new(src).build() {
            let msg = e.to_string();
            if msg.contains("exceeds size limit") { fail_default_size.push(r.id.clone()); }
            fail_unicode.push((r.id.clone(), msg.lines().last().unwrap_or("").to_string()));
        }
        // Go RE2 classes (\w, \d, \s, \b) are ASCII-only, so mirror that with Unicode off on bytes.
        match BBuilder::new(src).unicode(false).size_limit(64 << 20).build() {
            Ok(re) => {
                // Clipboard text has no file path: path-only allowlists never apply, and an
                // AND allowlist that needs a path cannot match either.
                let allow = r.allowlists.iter()
                    .filter(|a| !(a.condition.as_deref() == Some("AND") && !a.paths.is_empty()))
                    .flat_map(|a| a.regexes.iter().map(move |x| (a.regex_target.clone().unwrap_or("secret".into()), x)))
                    .filter_map(|(t, x)| BBuilder::new(x).unicode(false).build().ok().map(|re| (t, re))).collect();
                compiled.push(Compiled { rule: (*r).clone(), re, allow });
            }
            Err(e) => fail_ascii.push((r.id.clone(), e.to_string().lines().last().unwrap_or("").to_string())),
        }
    }
    println!("compile_unicode_default_fail={} (size-limit: {})", fail_unicode.len(), fail_default_size.len());
    for (id, m) in &fail_unicode { println!("  unicode_fail {id}: {m}"); }
    println!("compile_ascii_bytes_fail={}", fail_ascii.len());
    for (id, m) in &fail_ascii { println!("  ascii_fail {id}: {m}"); }

    let ctx = compiled.iter().filter(|c| context_dependent(c.rule.regex.as_ref().unwrap())).count();
    let nokw = compiled.iter().filter(|c| c.rule.keywords.is_empty()).count();
    println!("context_dependent={ctx} self_identifying={} no_keywords={nokw}", compiled.len() - ctx);
    for p in ["openai", "anthropic", "github", "aws", "stripe", "cloudflare"] {
        let ids: Vec<String> = compiled.iter().filter(|c| c.rule.id.starts_with(p))
            .map(|c| format!("{}{}", c.rule.id, if context_dependent(c.rule.regex.as_ref().unwrap()) { "(ctx)" } else { "" })).collect();
        println!("provider {p}: {}", ids.join(", "));
    }

    // Keyword prefilter (Gitleaks lowercases the fragment and matches keywords).
    let mut kw_index: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut always = Vec::new();
    for (i, c) in compiled.iter().enumerate() {
        if c.rule.keywords.is_empty() { always.push(i); }
        for k in &c.rule.keywords { kw_index.entry(k.to_lowercase()).or_default().push(i); }
    }
    let kws: Vec<String> = kw_index.keys().cloned().collect();
    let kw_rule: Vec<Vec<usize>> = kws.iter().map(|k| kw_index[k].clone()).collect();
    let ac = AhoCorasick::builder().match_kind(MatchKind::Standard).build(&kws).unwrap();
    println!("keywords={}", kws.len());

    // 2. Detection of synthetic, format-valid fake keys: bare and with context.
    let mut g = Lcg(0x5eed_a771_e0);
    let fakes: Vec<(&str, String)> = vec![
        ("OpenAI project key", format!("sk-proj-{}T3BlbkFJ{}", g.string(URLSAFE, 74), g.string(URLSAFE, 74))),
        ("Anthropic API key", format!("sk-ant-api03-{}AA", g.string(URLSAFE, 93))),
        ("GitHub classic PAT", format!("ghp_{}", g.string(ALNUM, 36))),
        ("GitHub fine-grained PAT", format!("github_pat_{}_{}", g.string(ALNUM, 22), g.string(ALNUM, 59))),
        ("AWS access key ID", format!("AKIA{}", g.string(UPPER32, 16))),
        ("Stripe secret key", format!("sk_live_{}", g.string(ALNUM, 24))),
        ("Cloudflare API token", g.string(URLSAFE, 40)),
        ("Cloudflare global key", g.string(HEX, 37)),
    ];
    println!("detection (bare | in KEY=value context):");
    for (name, key) in &fakes {
        let ctx_line = format!("CLOUDFLARE_API_KEY={key}");
        let ctx_line = if name.starts_with("Cloudflare") { ctx_line } else { format!("export API_KEY={key}") };
        let bare = scan(key.as_bytes(), &compiled, &ac, &kw_rule, &always, true);
        let inctx = scan(ctx_line.as_bytes(), &compiled, &ac, &kw_rule, &always, true);
        let ids = |v: &Vec<(String, String)>| { let mut x: Vec<String> = v.iter().map(|m| m.0.clone()).collect(); x.sort(); x.dedup(); if x.is_empty() { "-".into() } else { x.join("+") } };
        println!("  {name}: {} | {}", ids(&bare), ids(&inctx));
    }

    // 3. False positives on a synthetic negative corpus of developer-like text.
    let words = ["the", "build", "commit", "merge", "function", "return", "value", "config", "user", "release", "error", "fixed", "clipboard", "column", "theme", "search"];
    let mut negs = Vec::new();
    for i in 0..20000 {
        let s = match i % 10 {
            0 => (0..12).map(|_| words[(g.next() as usize) % words.len()]).collect::<Vec<_>>().join(" "),
            1 => g.string(HEX, 40),                                   // git SHA
            2 => { let h = g.string(HEX, 32); format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32]) } // UUID
            3 => g.string(HEX, 64),                                   // SHA-256
            4 => format!("https://example.com/{}/{}?id={}", g.string(ALNUM, 8), g.string(ALNUM, 12), g.next()),
            5 => g.string(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/", 120), // base64 blob
            6 => format!("let {} = {}({});", g.string(b"abcdefghij", 6), g.string(b"abcdefghij", 8), g.next() % 1000),
            7 => format!("#{} rgb({}, {}, {})", g.string(HEX, 6), g.next() % 256, g.next() % 256, g.next() % 256),
            8 => format!("token = \"{}\"", g.string(b"abcdefghijklmnop", 10)),
            _ => g.string(ALNUM, 32),                                 // random alnum id
        };
        negs.push(s);
    }
    let mut fp: BTreeMap<String, usize> = BTreeMap::new();
    let mut fp_lines = 0;
    for s in &negs {
        let m = scan(s.as_bytes(), &compiled, &ac, &kw_rule, &always, true);
        if !m.is_empty() { fp_lines += 1; }
        for (id, _) in m { *fp.entry(id).or_default() += 1; }
    }
    println!("false_positive_lines={fp_lines}/{} ({:.2}%)", negs.len(), 100.0 * fp_lines as f64 / negs.len() as f64);
    for (id, n) in &fp { println!("  fp {id}: {n}"); }

    // 3b. Hard negatives: assignment-shaped lines that are not secrets.
    let names = ["api_key", "API_TOKEN", "secret", "auth_token", "access_key", "password", "client_secret", "STRIPE_KEY", "cloudflare_zone"];
    let mut hard = Vec::new();
    for i in 0..20000 {
        let n = names[i % names.len()];
        let s = match (i / names.len()) % 8 {
            0 => format!("{n} = \"${{{}}}\"", n.to_uppercase()),
            1 => format!("{n}: \"<your-{}-here>\"", n.replace('_', "-")),
            2 => format!("{n}_name = \"prod-{}-{}-primary\"", words[(g.next() as usize) % words.len()], words[(g.next() as usize) % words.len()]),
            3 => format!("{n}_url = \"https://auth.example.com/{}/{}\"", words[(g.next() as usize) % words.len()], g.string(b"abcdefghijklmnopqrstuvwxyz", 10)),
            4 => format!("{n}_id = \"{}\"", { let h = g.string(HEX, 32); format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32]) }),
            5 => format!("{n}_sha = \"{}\"", g.string(HEX, 40)),
            6 => format!("// rotate the {n} before the {} release", words[(g.next() as usize) % words.len()]),
            _ => format!("{n} = os.environ[\"{}\"]", n.to_uppercase()),
        };
        hard.push(s);
    }
    let mut hfp: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_tpl = [0usize; 8];
    let mut hard_lines = 0;
    for (i, s) in hard.iter().enumerate() {
        let m = scan(s.as_bytes(), &compiled, &ac, &kw_rule, &always, true);
        if !m.is_empty() { hard_lines += 1; by_tpl[(i / names.len()) % 8] += 1; }
        for (id, _) in m { *hfp.entry(id).or_default() += 1; }
    }
    println!("hard_negative_fp_lines={hard_lines}/{} ({:.2}%) by_template={:?}", hard.len(), 100.0 * hard_lines as f64 / hard.len() as f64, by_tpl);
    for (id, n) in &hfp { println!("  hard_fp {id}: {n}"); }

    // 4. Latency, prefilter versus all rules.
    for &size in &[64usize, 1024, 16 * 1024, 256 * 1024] {
        for &pre in &[true, false] {
            let iters = if size >= 256 * 1024 { 20 } else if size >= 16 * 1024 { 100 } else { 500 };
            let mut times = Vec::new();
            for k in 0..iters {
                let mut t = String::new();
                while t.len() < size { t.push_str(&negs[(k * 7 + t.len()) % negs.len()]); t.push('\n'); }
                t.truncate(size);
                let st = Instant::now();
                std::hint::black_box(scan(t.as_bytes(), &compiled, &ac, &kw_rule, &always, pre));
                times.push(st.elapsed().as_secs_f64() * 1000.0);
            }
            println!("latency size={size} prefilter={pre} p50={:.3}ms p95={:.3}ms", pct(times.clone(), 0.5), pct(times, 0.95));
        }
    }
    let st = Instant::now();
    for r in &regex_rules { let _ = BBuilder::new(r.regex.as_ref().unwrap()).unicode(false).size_limit(64 << 20).build(); }
    println!("compile_all_ms={:.1}", st.elapsed().as_secs_f64() * 1000.0);
}
