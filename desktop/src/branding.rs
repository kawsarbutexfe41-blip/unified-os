//! Product branding loaded from /etc/unifiedos/branding.toml with safe defaults.
//! The parser is deliberately tiny (key = "value" lines, [section] headers) so the
//! binary has no TOML crate dependency.

use std::collections::HashMap;
use std::path::Path;

pub const PRODUCT: &str = "UNIFIED OS";
pub const EDITION: &str = "Desktop Evaluation";
pub const VERSION: &str = "1.0";
pub const TAGLINE: &str = "One consistent operating system";
pub const LIVE_USER: &str = "user";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Branding {
    pub name: String,
    pub edition: String,
    pub version: String,
    pub codename: String,
    pub tagline: String,
    pub license: String,
}

impl Default for Branding {
    fn default() -> Self {
        Self {
            name: PRODUCT.to_string(),
            edition: EDITION.to_string(),
            version: VERSION.to_string(),
            codename: "trixie".to_string(),
            tagline: TAGLINE.to_string(),
            license: "GPL-3.0-or-later".to_string(),
        }
    }
}

/// Parse a very small subset of TOML: `[section]` headers and `key = "value"`.
/// Used for /etc/unifiedos/branding.toml. Values are stored as "section.key".
pub fn parse_branding(text: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let mut section = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim();
            let mut val = v.trim().to_string();
            if val.len() >= 2 && val.starts_with('"') && val.ends_with('"') {
                val = val[1..val.len() - 1].to_string();
            }
            let full = if section.is_empty() {
                key.to_string()
            } else {
                format!("{section}.{key}")
            };
            out.insert(full, val);
        }
    }
    out
}

pub fn load_branding() -> Branding {
    let mut b = Branding::default();
    let path = std::env::var("UNIFIEDOS_BRANDING_FILE")
        .unwrap_or_else(|_| "/etc/unifiedos/branding.toml".to_string());
    if let Ok(text) = std::fs::read_to_string(Path::new(&path)) {
        let kv = parse_branding(&text);
        if let Some(v) = kv.get("product.name") {
            b.name = v.clone();
        }
        if let Some(v) = kv.get("product.edition") {
            b.edition = v.clone();
        }
        if let Some(v) = kv.get("product.version") {
            b.version = v.clone();
        }
        if let Some(v) = kv.get("product.codename") {
            b.codename = v.clone();
        }
        if let Some(v) = kv.get("product.tagline") {
            b.tagline = v.clone();
        }
        if let Some(v) = kv.get("policy.license") {
            b.license = v.clone();
        }
    }
    b
}

impl Branding {
    pub fn version_line(&self) -> String {
        format!("{} {} ({})", self.name, self.version, self.edition)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sections_and_strings() {
        let kv = parse_branding("[product]\nname = \"UNIFIED OS\"\nversion = \"1.0\"\n# comment\n[policy]\nlicense = \"GPL-3.0-or-later\"\n");
        assert_eq!(kv.get("product.name").map(String::as_str), Some("UNIFIED OS"));
        assert_eq!(kv.get("product.version").map(String::as_str), Some("1.0"));
        assert_eq!(kv.get("policy.license").map(String::as_str), Some("GPL-3.0-or-later"));
    }

    #[test]
    fn default_branding_is_sane() {
        let b = Branding::default();
        assert!(b.version_line().contains("UNIFIED OS 1.0"));
        assert_eq!(b.license, "GPL-3.0-or-later");
    }
}
