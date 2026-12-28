//! Pure helpers for the ON-DEMAND GleamOS-inspired features added to UNIFIED OS:
//! Spotlight calculator, Web App launcher generation, clipboard history parsing and
//! hardware tier classification. No GTK and no I/O, so every function is unit-tested
//! and adds 0 MB idle RAM.

/// Token for the small arithmetic evaluator.
#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Op(char),
    LParen,
    RParen,
}

fn tokenize(input: &str) -> Option<Vec<Tok>> {
    let mut out = Vec::new();
    let mut chars = input.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let mut s = String::new();
            while let Some(&d) = chars.peek() {
                if d.is_ascii_digit() || d == '.' {
                    s.push(d);
                    chars.next();
                } else {
                    break;
                }
            }
            let n: f64 = s.parse().ok()?;
            out.push(Tok::Num(n));
            continue;
        }
        match c {
            '+' | '-' | '*' | '/' | '%' => {
                out.push(Tok::Op(c));
                chars.next();
            }
            '(' => {
                out.push(Tok::LParen);
                chars.next();
            }
            ')' => {
                out.push(Tok::RParen);
                chars.next();
            }
            _ => return None,
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }
    fn expr(&mut self) -> Option<f64> {
        let mut v = self.term()?;
        while let Some(Tok::Op(op)) = self.peek().cloned() {
            if op != '+' && op != '-' {
                break;
            }
            self.next();
            let r = self.term()?;
            v = if op == '+' { v + r } else { v - r };
        }
        Some(v)
    }
    fn term(&mut self) -> Option<f64> {
        let mut v = self.factor()?;
        while let Some(Tok::Op(op)) = self.peek().cloned() {
            if op != '*' && op != '/' && op != '%' {
                break;
            }
            self.next();
            let r = self.factor()?;
            if (op == '/' || op == '%') && r == 0.0 {
                return None;
            }
            v = match op {
                '*' => v * r,
                '/' => v / r,
                _ => v % r,
            };
        }
        Some(v)
    }
    fn factor(&mut self) -> Option<f64> {
        match self.next()? {
            Tok::Num(n) => Some(n),
            Tok::Op('-') => Some(-self.factor()?),
            Tok::Op('+') => self.factor(),
            Tok::LParen => {
                let v = self.expr()?;
                match self.next() {
                    Some(Tok::RParen) => Some(v),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

/// Evaluate a simple arithmetic expression: numbers, `+ - * / %`, parentheses,
/// unary sign. Returns `None` for anything that is not a valid expression.
pub fn eval_calc(input: &str) -> Option<String> {
    let toks = tokenize(input)?;
    let mut p = Parser { toks, pos: 0 };
    let v = p.expr()?;
    if p.pos != p.toks.len() || !v.is_finite() {
        return None;
    }
    if (v - v.round()).abs() < 1e-9 {
        Some(format!("{}", v.round() as i64))
    } else {
        let mut s = format!("{:.6}", v);
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
        Some(s)
    }
}

/// True when a Spotlight query looks like a calculation (contains a digit and an
/// operator or parenthesis).
pub fn looks_like_calc(q: &str) -> bool {
    let has_digit = q.chars().any(|c| c.is_ascii_digit());
    let has_op = q.chars().any(|c| matches!(c, '+' | '-' | '*' | '/' | '%' | '(' | ')'));
    has_digit && has_op
}

/// Sanitize a clipboard entry into a single line (max 2000 characters).
pub fn sanitize_clip_entry(raw: &str) -> Option<String> {
    let cleaned: String = raw
        .replace('\r', " ")
        .replace('\n', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned.chars().take(2000).collect())
    }
}

/// Parse a clipboard history file (one sanitized entry per line), newest first.
pub fn parse_clip_history(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| sanitize_clip_entry(l))
        .collect()
}

/// Turn a web app display name into a safe slug/id.
pub fn slugify(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "webapp".to_string()
    } else {
        trimmed.chars().take(48).collect()
    }
}

/// Normalize a user-supplied URL. Only http(s) URLs are accepted.
pub fn normalize_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let lower = candidate.to_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return None;
    }
    let rest = candidate.splitn(2, "://").nth(1)?;
    if rest.trim().is_empty() || rest.chars().any(|c| c.is_whitespace()) {
        return None;
    }
    Some(candidate)
}

/// Build the `.desktop` Exec line for a standalone web app using Firefox ESR with
/// its own profile directory (no Electron and no resident daemon).
pub fn webapp_exec(url: &str, slug: &str) -> String {
    format!(
        "firefox-esr --profile /home/%u/.local/share/unifiedos/webapps/{slug} --no-remote {url}"
    )
}

/// Classify hardware into a tuning tier from total RAM (KiB), VM flag and legacy
/// GPU flag. Mirrors the documented tiers without needing any daemon.
pub fn detect_tier(total_kb: u64, is_vm: bool, legacy_gpu: bool) -> &'static str {
    if legacy_gpu {
        "legacy-gpu"
    } else if is_vm {
        "vm-fast"
    } else if total_kb <= 1_700_000 {
        "feather"
    } else if total_kb <= 6_500_000 {
        "balanced"
    } else {
        "ultra"
    }
}

/// Whether a file name is an archive handled by the Archive Manager.
pub fn is_archive_name(name: &str) -> bool {
    let n = name.to_lowercase();
    [
        ".zip", ".7z", ".rar", ".tar", ".tar.gz", ".tgz", ".tar.xz", ".txz",
        ".tar.zst", ".tar.bz2", ".iso", ".cab",
    ]
    .iter()
    .any(|e| n.ends_with(e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculator_handles_precedence_and_parentheses() {
        assert_eq!(eval_calc("2+3*4").as_deref(), Some("14"));
        assert_eq!(eval_calc("(2+3)*4").as_deref(), Some("20"));
        assert_eq!(eval_calc("10/4").as_deref(), Some("2.5"));
        assert_eq!(eval_calc("-3+10%4").as_deref(), Some("-1"));
        assert_eq!(eval_calc("1/0"), None);
        assert_eq!(eval_calc("2+"), None);
        assert_eq!(eval_calc("abc"), None);
        assert!(looks_like_calc("2+2"));
        assert!(!looks_like_calc("firefox"));
    }

    #[test]
    fn clipboard_history_sanitizes_entries() {
        assert_eq!(sanitize_clip_entry("  hello\nworld  ").as_deref(), Some("hello world"));
        assert_eq!(sanitize_clip_entry("   \n "), None);
        let items = parse_clip_history("first entry\nsecond entry\n\n");
        assert_eq!(items, vec!["first entry".to_string(), "second entry".to_string()]);
    }

    #[test]
    fn webapp_slug_and_url_are_safe() {
        assert_eq!(slugify("Chat GPT!"), "chat-gpt");
        assert_eq!(slugify("!!!"), "webapp");
        assert_eq!(normalize_url("chatgpt.com").as_deref(), Some("https://chatgpt.com"));
        assert_eq!(normalize_url("https://example.com/a").as_deref(), Some("https://example.com/a"));
        assert_eq!(normalize_url("ftp://example.com"), None);
        assert_eq!(normalize_url("  "), None);
        assert!(webapp_exec("https://example.com", "example").contains("--profile"));
    }

    #[test]
    fn tiers_and_archives() {
        assert_eq!(detect_tier(2_048_000, false, false), "balanced");
        assert_eq!(detect_tier(1_500_000, false, false), "feather");
        assert_eq!(detect_tier(8_000_000, false, false), "ultra");
        assert_eq!(detect_tier(8_000_000, true, false), "vm-fast");
        assert_eq!(detect_tier(8_000_000, false, true), "legacy-gpu");
        assert!(is_archive_name("photo.ZIP"));
        assert!(is_archive_name("backup.tar.zst"));
        assert!(!is_archive_name("notes.txt"));
    }
}
