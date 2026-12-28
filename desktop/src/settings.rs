//! User settings persisted as JSON under ~/.config/unifiedos/settings.json.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

fn default_background() -> String {
    "midnight".to_string()
}
fn default_wallpaper() -> String {
    String::new()
}
fn default_perf() -> String {
    "desktop-lite".to_string()
}
fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_background")]
    pub background: String,
    #[serde(default = "default_wallpaper")]
    pub wallpaper: String,
    #[serde(default = "default_perf")]
    pub performance_mode: String,
    #[serde(default = "default_true")]
    pub clock_24h: bool,
    #[serde(default = "default_true")]
    pub show_clock_seconds: bool,
    #[serde(default = "default_true")]
    pub dock_enabled: bool,
    #[serde(default = "default_true")]
    pub notifications_enabled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            background: default_background(),
            wallpaper: default_wallpaper(),
            performance_mode: default_perf(),
            clock_24h: true,
            show_clock_seconds: false,
            dock_enabled: true,
            notifications_enabled: true,
        }
    }
}

pub fn config_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg);
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".config")
}

pub fn settings_path() -> PathBuf {
    config_dir().join("unifiedos").join("settings.json")
}

pub fn load_from(path: &Path) -> Settings {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Settings>(&text).ok())
        .map(Settings::normalize)
        .unwrap_or_default()
}

pub fn save_to(path: &Path, settings: &Settings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(path, json + "\n").map_err(|e| format!("write {}: {e}", path.display()))
}

impl Settings {
    /// Clamp/normalise values loaded from disk so a hand-edited file with unknown
    /// palette or mode ids cannot break the shell.
    pub fn normalize(mut self) -> Self {
        if !crate::theme::PALETTES.iter().any(|p| p.id == self.background) {
            self.background = default_background();
        }
        if crate::perf::PerformanceMode::from_id(&self.performance_mode).is_none() {
            self.performance_mode = default_perf();
        }
        // A wallpaper must be an absolute path; relative or control-character
        // values fall back to the gradient palette.
        if self.wallpaper.chars().any(|c| c.is_control()) || !self.wallpaper.starts_with('/') {
            self.wallpaper = default_wallpaper();
        }
        self
    }
}

pub fn load() -> Settings {
    load_from(&settings_path())
}

pub fn save(settings: &Settings) -> Result<(), String> {
    save_to(&settings_path(), settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_roundtrip() {
        let s = Settings::default();
        let json = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(s, back);
    }

    #[test]
    fn normalises_unknown_values() {
        let s = Settings {
            background: "bogus".into(),
            performance_mode: "turbo".into(),
            ..Settings::default()
        }
        .normalize();
        assert_eq!(s.background, "midnight");
        assert_eq!(s.performance_mode, "desktop-lite");
    }

    #[test]
    fn missing_fields_get_defaults() {
        let s: Settings = serde_json::from_str("{\"background\":\"ember\"}").unwrap();
        assert_eq!(s.background, "ember");
        assert_eq!(s.performance_mode, "desktop-lite");
        assert!(s.clock_24h);
    }

    #[test]
    fn save_and_load_file() {
        let dir = std::env::temp_dir().join(format!("unified-settings-test-{}", std::process::id()));
        let path = dir.join("settings.json");
        let mut s = Settings::default();
        s.background = "aurora".into();
        s.clock_24h = false;
        save_to(&path, &s).unwrap();
        let loaded = load_from(&path);
        assert_eq!(loaded, s);
        let _ = fs::remove_dir_all(&dir);
    }
}
