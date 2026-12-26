//! Performance modes. The mode is stored system-wide in
//! /etc/unifiedos/performance-mode (changed with the privileged helper
//! `horizon-perf-set`, normally via polkit/pkexec). Applications and the shell read
//! the mode to trade visual effects for memory and CPU.

use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerformanceMode {
    UltraLite,
    DesktopLite,
    DesktopStandard,
    Compatibility,
}

impl PerformanceMode {
    pub fn all() -> [PerformanceMode; 4] {
        [
            PerformanceMode::UltraLite,
            PerformanceMode::DesktopLite,
            PerformanceMode::DesktopStandard,
            PerformanceMode::Compatibility,
        ]
    }

    pub fn id(self) -> &'static str {
        match self {
            PerformanceMode::UltraLite => "ultra-lite",
            PerformanceMode::DesktopLite => "desktop-lite",
            PerformanceMode::DesktopStandard => "desktop-standard",
            PerformanceMode::Compatibility => "compatibility",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PerformanceMode::UltraLite => "Ultra Lite",
            PerformanceMode::DesktopLite => "Desktop Lite",
            PerformanceMode::DesktopStandard => "Desktop Standard",
            PerformanceMode::Compatibility => "Compatibility Mode",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            PerformanceMode::UltraLite => {
                "Minimum memory and CPU: no background decoration, slowest clock refresh, no shadows. Intended for 2 GB VMs and emergency use."
            }
            PerformanceMode::DesktopLite => {
                "Default. Lightweight desktop with a static background, reduced animation and conservative refresh rates for 2 GB systems."
            }
            PerformanceMode::DesktopStandard => {
                "Full visual experience: decorative background orbs, live CPU and memory sampling, fastest clock refresh."
            }
            PerformanceMode::Compatibility => {
                "Keeps the desktop responsive while reserving headroom for Wine and other compatibility layers; no extra compatibility services start automatically."
            }
        }
    }

    pub fn from_id(id: &str) -> Option<PerformanceMode> {
        PerformanceMode::all().into_iter().find(|m| m.id() == id.trim())
    }

    /// How often the shell refreshes its clock/status widget.
    pub fn shell_refresh_secs(self) -> u32 {
        match self {
            PerformanceMode::UltraLite => 30,
            PerformanceMode::DesktopLite => 10,
            PerformanceMode::DesktopStandard => 1,
            PerformanceMode::Compatibility => 10,
        }
    }

    /// Whether the shell draws decorative background orbs.
    pub fn background_effects(self) -> bool {
        matches!(self, PerformanceMode::DesktopStandard | PerformanceMode::Compatibility)
    }

    /// Whether task manager refreshes its live table automatically.
    pub fn live_sampling(self) -> bool {
        !matches!(self, PerformanceMode::UltraLite)
    }

    /// Suggested idle wait displayed in Settings and reports (not enforced).
    pub fn compat_services_enabled(self) -> bool {
        matches!(self, PerformanceMode::Compatibility)
    }
}

pub fn mode_file() -> PathBuf {
    match std::env::var("UNIFIEDOS_PERF_FILE") {
        Ok(v) if !v.trim().is_empty() => PathBuf::from(v),
        _ => PathBuf::from("/etc/unifiedos/performance-mode"),
    }
}

/// Read the active performance mode. Missing or invalid files fall back to the
/// documented default, Desktop Lite.
pub fn read_current() -> PerformanceMode {
    fs::read_to_string(mode_file())
        .ok()
        .and_then(|s| PerformanceMode::from_id(&s))
        .unwrap_or(PerformanceMode::DesktopLite)
}

/// Persist the mode. Called by the privileged `horizon-perf-set` helper.
pub fn write_current(mode: PerformanceMode) -> Result<PathBuf, String> {
    let path = mode_file();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(&path, format!("{}\n", mode.id())).map_err(|e| format!("write {}: {e}", path.display()))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_modes_have_unique_ids_and_roundtrip() {
        let mut ids: Vec<&str> = PerformanceMode::all().iter().map(|m| m.id()).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n);
        for m in PerformanceMode::all() {
            assert_eq!(PerformanceMode::from_id(m.id()), Some(m));
            assert!(!m.label().is_empty());
            assert!(!m.description().is_empty());
        }
        assert_eq!(PerformanceMode::from_id("bogus"), None);
    }

    #[test]
    fn default_mode_is_desktop_lite() {
        let mode = PerformanceMode::from_id("desktop-lite").unwrap();
        assert_eq!(mode, PerformanceMode::DesktopLite);
        assert_eq!(mode.shell_refresh_secs(), 10);
        assert!(!mode.background_effects());
        assert!(PerformanceMode::UltraLite.shell_refresh_secs() > mode.shell_refresh_secs());
        assert!(PerformanceMode::DesktopStandard.background_effects());
    }

    #[test]
    fn write_and_read_use_env_override() {
        let path = std::env::temp_dir().join(format!("unified-perf-test-{}", std::process::id()));
        std::env::set_var("UNIFIEDOS_PERF_FILE", &path);
        assert_eq!(read_current(), PerformanceMode::DesktopLite);
        write_current(PerformanceMode::UltraLite).unwrap();
        assert_eq!(read_current(), PerformanceMode::UltraLite);
        fs::write(&path, "garbage\n").unwrap();
        assert_eq!(read_current(), PerformanceMode::DesktopLite);
        let _ = fs::remove_file(&path);
        std::env::remove_var("UNIFIEDOS_PERF_FILE");
    }
}
