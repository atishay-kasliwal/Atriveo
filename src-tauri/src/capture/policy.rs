//! What happens to a clipboard snapshot before anything is persisted
//! (#36, #60, #61). Every rule here runs in memory; a skipped snapshot is
//! dropped without being written, indexed or logged. Only the skip *reason*
//! (a fixed code) may be counted.
//!
//! Secret detection is defense in depth. It cannot recognise every password:
//! an unmarked, ordinary-looking secret copied from an app that sets no
//! concealed signal will be stored. Users can pause capture or exclude apps.

use super::{Signals, Snapshot};
use crate::storage::history::Category;

/// Per-event cap (system-design.md: single event 32 MiB).
pub const MAX_EVENT_BYTES: usize = 32 * 1024 * 1024;
/// Cap on text indexed for search per item.
pub const MAX_SEARCH_TEXT: usize = 256 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkipReason {
    Paused,
    Concealed,
    Transient,
    ExcludedApp,
    LikelySecret,
    Empty,
    Unsupported,
    TooLarge,
}

impl SkipReason {
    pub fn code(self) -> &'static str {
        match self {
            Self::Paused => "capture.skip.paused",
            Self::Concealed => "capture.skip.concealed",
            Self::Transient => "capture.skip.transient",
            Self::ExcludedApp => "capture.skip.excluded_app",
            Self::LikelySecret => "capture.skip.likely_secret",
            Self::Empty => "capture.skip.empty",
            Self::Unsupported => "capture.skip.unsupported",
            Self::TooLarge => "capture.skip.too_large",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct CapturePolicy {
    pub paused: bool,
    /// Source app identifiers (macOS bundle ID / Windows executable name),
    /// compared case-insensitively.
    pub excluded_apps: Vec<String>,
    /// Heuristic secret screening (on by default in the app).
    pub screen_secrets: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Store {
        category: Category,
        search_text: Option<String>,
    },
    Skip(SkipReason),
}

/// Formats Atriveo stores. Anything else in a snapshot is dropped.
pub const SUPPORTED_FORMATS: &[&str] = &[
    "text/plain",
    "text/html",
    "text/rtf",
    "image/png",
    "image/tiff",
    "text/uri-list",
];

pub fn evaluate(snapshot: &Snapshot, policy: &CapturePolicy) -> Decision {
    if policy.paused {
        return Decision::Skip(SkipReason::Paused);
    }
    let Signals {
        concealed,
        transient,
    } = snapshot.signals;
    if concealed {
        return Decision::Skip(SkipReason::Concealed);
    }
    if transient {
        return Decision::Skip(SkipReason::Transient);
    }
    if let Some(app) = &snapshot.source_app
        && policy
            .excluded_apps
            .iter()
            .any(|excluded| excluded.eq_ignore_ascii_case(app))
    {
        return Decision::Skip(SkipReason::ExcludedApp);
    }
    let supported: Vec<_> = snapshot
        .representations
        .iter()
        .filter(|representation| SUPPORTED_FORMATS.contains(&representation.format.as_str()))
        .collect();
    if supported.is_empty() {
        return if snapshot.representations.is_empty() {
            Decision::Skip(SkipReason::Empty)
        } else {
            Decision::Skip(SkipReason::Unsupported)
        };
    }
    let total: usize = supported.iter().map(|r| r.data.len()).sum();
    if total > MAX_EVENT_BYTES {
        return Decision::Skip(SkipReason::TooLarge);
    }
    let text = supported
        .iter()
        .find(|r| r.format == "text/plain")
        .and_then(|r| std::str::from_utf8(&r.data).ok());
    if let Some(text) = text {
        if text.trim().is_empty() && supported.len() == 1 {
            return Decision::Skip(SkipReason::Empty);
        }
        if policy.screen_secrets && looks_like_secret(text) {
            return Decision::Skip(SkipReason::LikelySecret);
        }
    }
    let has = |format: &str| supported.iter().any(|r| r.format == format);
    let category = if has("text/uri-list") && !text.is_some_and(is_single_web_url) {
        Category::Files
    } else if has("image/png") || has("image/tiff") {
        Category::Images
    } else if let Some(text) = text {
        categorize_text(text)
    } else {
        Category::Text
    };
    let search_text = text.map(|t| truncate(t, MAX_SEARCH_TEXT).to_owned());
    Decision::Store {
        category,
        search_text,
    }
}

fn truncate(text: &str, max: usize) -> &str {
    if text.len() <= max {
        return text;
    }
    let mut end = max;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn is_single_web_url(text: &str) -> bool {
    let trimmed = text.trim();
    (trimmed.starts_with("https://") || trimmed.starts_with("http://"))
        && !trimmed.chars().any(char::is_whitespace)
        && trimmed.len() > 10
}

fn is_color(text: &str) -> bool {
    let t = text.trim();
    let hex = t.strip_prefix('#').is_some_and(|h| {
        matches!(h.len(), 3 | 4 | 6 | 8) && h.bytes().all(|b| b.is_ascii_hexdigit())
    });
    let functional = ["rgb(", "rgba(", "hsl(", "hsla(", "oklch(", "oklab("]
        .iter()
        .any(|prefix| t.to_ascii_lowercase().starts_with(prefix))
        && t.ends_with(')')
        && t.len() <= 64;
    hex || functional
}

fn looks_like_code(text: &str) -> bool {
    let lines: Vec<&str> = text.lines().collect();
    let signals = [
        text.contains("=>"),
        text.contains("();"),
        text.contains("{\n") || text.contains("{\r\n"),
        text.contains("};") || text.trim_end().ends_with('}'),
        [
            "fn ",
            "function ",
            "const ",
            "let ",
            "def ",
            "class ",
            "import ",
            "#include",
            "return ",
        ]
        .iter()
        .any(|keyword| text.contains(keyword)),
        lines
            .iter()
            .filter(|line| line.starts_with("    ") || line.starts_with('\t'))
            .count()
            >= 2,
        lines
            .iter()
            .filter(|line| line.trim_end().ends_with(';'))
            .count()
            >= 2,
    ];
    signals.iter().filter(|signal| **signal).count() >= 2
}

pub fn categorize_text(text: &str) -> Category {
    if is_color(text) {
        Category::Colors
    } else if is_single_web_url(text) {
        Category::Links
    } else if looks_like_code(text) {
        Category::Code
    } else {
        Category::Text
    }
}

/// Recognisable credential formats and password-like single tokens.
pub fn looks_like_secret(text: &str) -> bool {
    let t = text.trim();
    if t.contains("-----BEGIN") && t.contains("PRIVATE KEY-----") {
        return true;
    }
    // Multi-word text, long text and URLs are not treated as a single token.
    if t.is_empty() || t.len() > 512 || t.chars().any(char::is_whitespace) || is_single_web_url(t) {
        return false;
    }
    const PREFIXES: &[&str] = &[
        "ghp_",
        "gho_",
        "ghu_",
        "ghs_",
        "ghr_",
        "github_pat_",
        "glpat-",
        "xoxb-",
        "xoxp-",
        "xoxa-",
        "xoxs-",
        "sk-",
        "sk_live_",
        "sk_test_",
        "rk_live_",
        "pk_live_",
        "AIza",
        "ya29.",
        "npm_",
        "pypi-",
        "hf_",
        "SG.",
        "shpat_",
        "dop_v1_",
    ];
    if PREFIXES.iter().any(|prefix| t.starts_with(prefix)) && t.len() >= 20 {
        return true;
    }
    let is_aws_key_id = t.len() == 20
        && (t.starts_with("AKIA") || t.starts_with("ASIA"))
        && t.bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
    if is_aws_key_id {
        return true;
    }
    let parts: Vec<&str> = t.split('.').collect();
    if t.starts_with("eyJ") && parts.len() == 3 && parts.iter().all(|p| p.len() >= 8) {
        return true; // JSON Web Token
    }
    // A generated password: 12–128 characters, at least three character
    // classes and no long runs of letters that look like a word or name.
    if (12..=128).contains(&t.chars().count()) {
        let lower = t.chars().any(|c| c.is_lowercase());
        let upper = t.chars().any(|c| c.is_uppercase());
        let digit = t.chars().any(|c| c.is_ascii_digit());
        let symbol = t.chars().any(|c| !c.is_alphanumeric());
        let classes = [lower, upper, digit, symbol].iter().filter(|c| **c).count();
        let looks_like_identifier = t.contains("::")
            || t.contains('/')
            || t.contains('@')
            || t.starts_with('#')
            || t.contains("()");
        if classes >= 3 && !looks_like_identifier && shannon_bits_per_char(t) >= 3.0 {
            return true;
        }
    }
    false
}

fn shannon_bits_per_char(text: &str) -> f64 {
    let mut counts = std::collections::HashMap::new();
    let mut total = 0.0;
    for c in text.chars() {
        *counts.entry(c).or_insert(0.0) += 1.0;
        total += 1.0;
    }
    counts
        .values()
        .map(|count: &f64| {
            let p = count / total;
            -p * p.log2()
        })
        .sum()
}

#[cfg(test)]
pub mod tests {
    use super::super::Representation;
    use super::*;

    fn text(body: &str) -> Snapshot {
        Snapshot {
            sequence: 1,
            representations: vec![Representation {
                format: "text/plain".into(),
                data: body.as_bytes().to_vec(),
            }],
            signals: Signals::default(),
            source_app: None,
        }
    }

    fn on() -> CapturePolicy {
        CapturePolicy {
            paused: false,
            excluded_apps: vec!["com.example.PasswordManager".into()],
            screen_secrets: true,
        }
    }

    fn category(body: &str) -> Category {
        match evaluate(&text(body), &on()) {
            Decision::Store { category, .. } => category,
            other => panic!("{body:?} was {other:?}"),
        }
    }

    #[test]
    fn categorizes_ordinary_content() {
        assert_eq!(category("Remember to send the draft"), Category::Text);
        assert_eq!(category("https://example.org/review?id=4"), Category::Links);
        assert_eq!(category("#4A5061"), Category::Colors);
        assert_eq!(category("rgb(178, 154, 139)"), Category::Colors);
        assert_eq!(
            category("fn main() {\n    let x = 1;\n    println!(\"{x}\");\n}"),
            Category::Code
        );
        assert_eq!(
            category("const items = history.filter(item => !item.excluded);"),
            Category::Code
        );
    }

    #[test]
    fn privacy_signals_win_before_anything_else() {
        let mut snapshot = text("ordinary words");
        snapshot.signals.concealed = true;
        assert_eq!(
            evaluate(&snapshot, &on()),
            Decision::Skip(SkipReason::Concealed)
        );
        snapshot.signals = Signals {
            concealed: false,
            transient: true,
        };
        assert_eq!(
            evaluate(&snapshot, &on()),
            Decision::Skip(SkipReason::Transient)
        );
        snapshot.signals = Signals::default();
        snapshot.source_app = Some("COM.EXAMPLE.passwordmanager".into());
        assert_eq!(
            evaluate(&snapshot, &on()),
            Decision::Skip(SkipReason::ExcludedApp)
        );
        let paused = CapturePolicy {
            paused: true,
            ..on()
        };
        assert_eq!(
            evaluate(&text("anything"), &paused),
            Decision::Skip(SkipReason::Paused)
        );
    }

    /// Token-shaped synthetic values built from parts.
    pub fn synthetic_secrets() -> Vec<String> {
        let filler = |n: usize| "x".repeat(n);
        vec![
            ["gh", "p_", &filler(36)].concat(),
            ["github", "_pat_", &filler(50)].concat(),
            ["sk", "_live_", &filler(24)].concat(),
            ["xo", "xb-", &"1".repeat(10), "-", &filler(24)].concat(),
            ["AK", "IA", &"Z".repeat(16)].concat(),
            ["ey", "JhbGciOiJIUzI1NiJ9.", "eyJzdWIiOiJ4In0.", &filler(16)].concat(),
            [
                "-----BEGIN OPENSSH ",
                "PRIVATE KEY-----\nsynthetic\n-----END OPENSSH ",
                "PRIVATE KEY-----",
            ]
            .concat(),
            "T7#qL9$wZ2!mR4&x".to_string(),
            "correct-Horse7-battery".to_string(),
        ]
    }

    #[test]
    fn screens_recognisable_secrets() {
        // Synthetic values in real formats, assembled at runtime so the source
        // never contains a token-shaped literal (and secret scanners stay
        // quiet). None are live credentials.
        for secret in synthetic_secrets() {
            assert_eq!(
                evaluate(&text(&secret), &on()),
                Decision::Skip(SkipReason::LikelySecret),
                "{secret}"
            );
        }
    }

    #[test]
    fn does_not_screen_ordinary_text_links_or_code() {
        for ordinary in [
            "Hello there",
            "meeting at 10:30 tomorrow",
            "https://example.org/a/B9/c?d=E7",
            "Pearl",
            "#B29A8B",
            "history.filter",
            "user@example.org",
            "src/storage/history.rs",
            "std::collections::HashMap",
            "TODO",
            "1234567890",
        ] {
            assert!(
                matches!(evaluate(&text(ordinary), &on()), Decision::Store { .. }),
                "{ordinary}"
            );
        }
        let off = CapturePolicy {
            screen_secrets: false,
            ..on()
        };
        assert!(matches!(
            evaluate(&text("T7#qL9$wZ2!mR4&x"), &off),
            Decision::Store { .. }
        ));
    }

    #[test]
    fn empty_unsupported_and_oversized_snapshots_are_skipped() {
        assert_eq!(
            evaluate(&text("   \n"), &on()),
            Decision::Skip(SkipReason::Empty)
        );
        let mut nothing = text("");
        nothing.representations.clear();
        assert_eq!(evaluate(&nothing, &on()), Decision::Skip(SkipReason::Empty));
        let mut private_format = text("");
        private_format.representations[0].format = "com.example.private".into();
        assert_eq!(
            evaluate(&private_format, &on()),
            Decision::Skip(SkipReason::Unsupported)
        );
        let mut huge = text("");
        huge.representations[0] = Representation {
            format: "image/png".into(),
            data: vec![0; MAX_EVENT_BYTES + 1],
        };
        assert_eq!(evaluate(&huge, &on()), Decision::Skip(SkipReason::TooLarge));
    }

    #[test]
    fn files_and_images_are_categorized_by_format() {
        let mut files = text("");
        files.representations = vec![Representation {
            format: "text/uri-list".into(),
            data: b"file:///Users/synthetic/report.pdf".to_vec(),
        }];
        assert!(matches!(
            evaluate(&files, &on()),
            Decision::Store {
                category: Category::Files,
                ..
            }
        ));
        let mut image = text("alt");
        image.representations.push(Representation {
            format: "image/png".into(),
            data: vec![1, 2, 3],
        });
        assert!(matches!(
            evaluate(&image, &on()),
            Decision::Store {
                category: Category::Images,
                ..
            }
        ));
    }
}
