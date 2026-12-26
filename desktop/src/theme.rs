//! Visual theme for the UNIFIED OS desktop: a dark, high-contrast blue/slate
//! identity shared by the shell and every first-party application.

use gtk4::gdk;
use gtk4::prelude::*;

pub const ACCENT: &str = "#3b7cff";
pub const OK: &str = "#4cd98a";
pub const WARN: &str = "#f0b429";
pub const DANGER: &str = "#ff6b78";

pub const APP_CSS: &str = r#"
* {
  font-family: "Inter", "DejaVu Sans", sans-serif;
}
window, window.background {
  background-color: #0d1220;
  color: #e8eef8;
}
button {
  font-family: "Inter", "DejaVu Sans", sans-serif;
}
entry {
  caret-color: #eef3fb;
}
.eyebrow { font-size: 11px; font-weight: 700; color: #6ea8ff; }
.h1 { font-size: 22px; font-weight: 700; color: #f2f6fc; }
.h2 { font-size: 16px; font-weight: 700; color: #eef3fb; }
.subtitle { font-size: 13px; color: #9fb0cb; }
.dim { color: #9fb0cb; }
.small { font-size: 11px; color: #8fa1bd; }
.mono { font-family: "JetBrains Mono", "DejaVu Sans Mono", monospace; font-size: 12px; }
.ok { color: #4cd98a; }
.warn { color: #f0b429; }
.danger { color: #ff6b78; }
.accent { color: #6ea8ff; }
.page-header { padding: 18px 20px 8px 20px; }
.card {
  background-color: #141d30;
  border: 1px solid #22304b;
  border-radius: 14px;
  padding: 14px 16px;
}
.card-title { font-size: 14px; font-weight: 700; color: #eef3fb; }
.row { padding: 7px 2px; }
.pill {
  background-color: #1f3152;
  border-radius: 999px;
  padding: 2px 10px;
  font-size: 11px;
  color: #bcd0f0;
}
.pill-ok { background-color: #143a2a; color: #6fe3a4; }
.pill-warn { background-color: #3d3113; color: #f3c65a; }
.pill-danger { background-color: #451a22; color: #ff8a95; }
.primary-btn {
  background-color: #3b7cff;
  color: #ffffff;
  border: none;
  border-radius: 10px;
  padding: 8px 16px;
  font-weight: 600;
}
.primary-btn:hover { background-color: #5a92ff; }
.primary-btn:disabled { background-color: #24334f; color: #7a8aa3; }
.danger-btn {
  background-color: #b33443;
  color: #ffffff;
  border: none;
  border-radius: 10px;
  padding: 8px 16px;
  font-weight: 600;
}
.danger-btn:hover { background-color: #cc4354; }
.danger-btn:disabled { background-color: #3a2630; color: #806a73; }
.flat-btn {
  background-color: #1a2740;
  color: #dce6f5;
  border: 1px solid #2a3c5d;
  border-radius: 10px;
  padding: 6px 12px;
}
.flat-btn:hover { background-color: #233757; }
.flat-btn:disabled { color: #6c7c96; background-color: #121a2b; }
.text-btn {
  background: transparent;
  border: none;
  box-shadow: none;
  padding: 6px 10px;
  border-radius: 8px;
  color: #cfd9ea;
}
.text-btn:hover { background-color: #1e2c46; }
.entry-field {
  background-color: #0d1524;
  border: 1px solid #2c3e60;
  border-radius: 10px;
  padding: 8px 11px;
  color: #eef3fb;
}
.entry-field:focus { border-color: #4c8dff; }
.text-area {
  background-color: #0b1220;
  color: #e6edf8;
  border-radius: 10px;
}
.sidebar {
  background-color: #101827;
  border-right: 1px solid #22304b;
  padding: 10px;
}
.nav-btn {
  background: transparent;
  border: none;
  box-shadow: none;
  padding: 8px 12px;
  border-radius: 9px;
  color: #c9d5e8;
}
.nav-btn:hover { background-color: #1c2b46; }
.nav-btn-active { background-color: #1f3760; color: #ffffff; font-weight: 600; }
.statusbar {
  background-color: #0b1322;
  border-top: 1px solid #22304b;
  padding: 6px 12px;
}
.check-list row { padding: 6px 4px; border-bottom: 1px solid #1a2740; }
.check-list row:selected { background-color: #1f3760; }
tooltip { background-color: #101a2c; color: #e8eef8; }
popover > contents {
  background-color: #121c30;
  color: #e8eef8;
  border: 1px solid #2a3c5d;
  border-radius: 12px;
  padding: 8px;
}
"#;

pub const SHELL_CSS: &str = r#"
window.shell-layer { background-color: transparent; }
.panel {
  background-color: rgba(11, 17, 30, 0.94);
  border-bottom: 1px solid #22304b;
  padding: 0 10px;
  min-height: 36px;
}
.panel-brand { font-weight: 700; font-size: 12px; color: #f2f6fc; }
.panel-btn {
  background: transparent;
  border: none;
  box-shadow: none;
  padding: 5px 10px;
  border-radius: 8px;
  color: #cfd9ea;
  font-size: 12px;
}
.panel-btn:hover { background-color: #1e2c46; }
.clock { font-weight: 600; font-size: 13px; color: #eef3fb; }
.dock {
  background-color: rgba(12, 19, 33, 0.9);
  border: 1px solid #263450;
  border-radius: 16px;
  padding: 8px 6px;
}
.dock-btn {
  background: transparent;
  border: none;
  box-shadow: none;
  padding: 6px 4px;
  border-radius: 12px;
  min-width: 58px;
}
.dock-btn:hover { background-color: #1f3050; }
.dock-label { font-size: 10px; color: #b9c6dc; }
.launcher {
  background-color: rgba(14, 21, 36, 0.98);
  border: 1px solid #2d3f63;
  border-radius: 20px;
  padding: 20px;
}
.launcher-title { font-size: 20px; font-weight: 700; color: #f2f6fc; }
.search-entry {
  background-color: #0b1322;
  border: 1px solid #2c3e60;
  border-radius: 12px;
  padding: 9px 13px;
  color: #eef3fb;
  font-size: 15px;
}
.search-entry:focus { border-color: #4c8dff; }
.app-tile {
  background-color: #17243b;
  border: 1px solid #243654;
  border-radius: 14px;
  padding: 12px 8px;
  min-width: 132px;
}
.app-tile:hover { background-color: #213553; border-color: #4c8dff; }
.app-name { font-weight: 600; font-size: 13px; color: #eef3fb; }
.app-desc { font-size: 11px; color: #9fb0cb; }
.menu-title { font-weight: 700; font-size: 13px; color: #eef3fb; }
.notif-item {
  background-color: #16233a;
  border-radius: 10px;
  padding: 10px;
  border: 1px solid #243654;
}
.bg-status { color: #a9b9d4; font-size: 12px; }
.backdrop { background-color: rgba(4, 8, 16, 0.62); }
"#;

/// Install the shared application CSS on the default display.
pub fn install_app_css() {
    if let Some(display) = gdk::Display::default() {
        let provider = gtk4::CssProvider::new();
        provider.load_from_data(APP_CSS);
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

/// Install the shell/layer CSS on the default display.
pub fn install_shell_css() {
    if let Some(display) = gdk::Display::default() {
        let provider = gtk4::CssProvider::new();
        provider.load_from_data(APP_CSS);
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        let shell = gtk4::CssProvider::new();
        shell.load_from_data(SHELL_CSS);
        gtk4::style_context_add_provider_for_display(
            &display,
            &shell,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
        );
    }
}

/// Background palettes selectable in Settings. Each returns the gradient stops and
/// decorative orb colours for the desktop background DrawingArea.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub id: &'static str,
    pub label: &'static str,
    pub top: (f64, f64, f64),
    pub bottom: (f64, f64, f64),
    pub orb_a: (f64, f64, f64),
    pub orb_b: (f64, f64, f64),
}

pub static PALETTES: &[Palette] = &[
    Palette {
        id: "midnight",
        label: "Midnight",
        top: (0.043, 0.078, 0.149),
        bottom: (0.075, 0.125, 0.243),
        orb_a: (0.231, 0.486, 1.0),
        orb_b: (0.204, 0.82, 0.749),
    },
    Palette {
        id: "aurora",
        label: "Aurora",
        top: (0.035, 0.11, 0.14),
        bottom: (0.07, 0.08, 0.22),
        orb_a: (0.204, 0.82, 0.749),
        orb_b: (0.49, 0.36, 0.95),
    },
    Palette {
        id: "ember",
        label: "Ember",
        top: (0.12, 0.055, 0.06),
        bottom: (0.09, 0.07, 0.16),
        orb_a: (0.95, 0.45, 0.3),
        orb_b: (0.6, 0.3, 0.85),
    },
    Palette {
        id: "slate",
        label: "Slate",
        top: (0.09, 0.11, 0.14),
        bottom: (0.16, 0.19, 0.24),
        orb_a: (0.45, 0.58, 0.78),
        orb_b: (0.3, 0.66, 0.62),
    },
];

pub fn palette(id: &str) -> Palette {
    PALETTES.iter().copied().find(|p| p.id == id).unwrap_or(PALETTES[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_palette_falls_back_to_midnight() {
        assert_eq!(palette("does-not-exist").id, "midnight");
        assert_eq!(palette("ember").label, "Ember");
    }

    #[test]
    fn css_declares_brand_accent() {
        assert!(APP_CSS.contains("#3b7cff"));
        assert!(SHELL_CSS.contains(".panel"));
        assert!(SHELL_CSS.contains(".dock"));
    }
}
