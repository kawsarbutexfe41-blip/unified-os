//! Browser — UNIFIED OS browser start page and address launcher.
//! Web pages are rendered by Firefox ESR, the system web engine; this application
//! provides the start page, URL validation and launch integration.

use gtk4::prelude::*;
use gtk4::{Application, Box, Entry, Orientation};
use horizon_desktop::catalog;
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::path::Path;

/// Validate and normalise user input into an http(s) URL. Rejects other schemes
/// (javascript:, data:, file:, etc.) to avoid launching unexpected handlers.
pub fn normalize_url(input: &str) -> Result<String, String> {
    let s = input.trim();
    if s.is_empty() {
        return Err("Enter an address or search term.".to_string());
    }
    if s.chars().any(|c| c.is_whitespace()) {
        return Err("Addresses must not contain spaces. Use a full URL such as https://example.org".to_string());
    }
    // Only URL-safe characters are accepted; this also guarantees the URL can be
    // passed safely in a quoted command line when handed to the web engine.
    let safe = |c: char| c.is_ascii_alphanumeric() || "-._~:/?#[]@!&()*+,;=%".contains(c);
    if !s.chars().all(safe) {
        return Err("URL contains characters that are not allowed (quotes, spaces, backslashes and shell characters are rejected).".to_string());
    }
    let lower = s.to_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        let rest = s.splitn(2, "://").nth(1).unwrap_or("");
        if rest.is_empty() || rest.starts_with('/') || !rest.contains('.') {
            return Err("URL is missing a valid host name.".to_string());
        }
        return Ok(s.to_string());
    }
    if let Some((scheme, _)) = s.split_once("://") {
        return Err(format!("Unsupported URL scheme '{scheme}': only http and https are allowed."));
    }
    if s.contains(':') && !s.contains('.') && !s.contains('/') {
        return Err("Unsupported URL scheme: only http and https are allowed.".to_string());
    }
    if s.contains('.') {
        return Ok(format!("https://{s}"));
    }
    Err("Enter a full URL such as https://example.org".to_string())
}

fn firefox_available() -> Option<&'static str> {
    let candidates = ["/usr/bin/firefox-esr", "/usr/bin/firefox"];
    candidates.iter().find(|p| Path::new(p).exists()).copied()
}

fn firefox_version() -> String {
    match std::process::Command::new("firefox-esr").arg("--version").output() {
        Ok(out) => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        Err(_) => "firefox-esr not found".to_string(),
    }
}

fn open_external(url: &str) -> bool {
    if let Some(ff) = firefox_available() {
        return catalog::launch_command(&format!("{ff} --new-window '{url}'"));
    }
    catalog::launch_command(&format!("xdg-open '{url}'"))
}

fn submit_address(entry: &Entry, message: &gtk4::Label) {
    match normalize_url(&entry.text()) {
        Ok(url) => {
            if open_external(&url) {
                message.set_text(&format!("Asked Firefox to open {url}"));
                message.remove_css_class("danger");
                message.add_css_class("ok");
            } else {
                message.set_text("Could not start the web engine. Ensure firefox-esr is installed.");
                message.remove_css_class("ok");
                message.add_css_class("danger");
            }
        }
        Err(e) => {
            message.set_text(&e);
            message.remove_css_class("ok");
            message.add_css_class("danger");
        }
    }
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.Browser")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let window = ui::app_window(app, "Browser — UNIFIED OS", 860, 600);

        let content = ui::vbox(16);

        // Start page hero
        let hero = ui::vbox(6);
        hero.append(&ui::label("UNIFIED OS", &["eyebrow"]));
        hero.append(&ui::h1("Browser"));
        hero.append(&ui::subtitle(
            "Start page for Firefox ESR, the Debian web engine shipped with this image. Enter an http(s) address below; it opens in a Firefox window. The browser itself is not embedded in this window.",
        ));
        content.append(&hero);

        // Address row
        let addr_row = ui::hbox(8);
        let entry = Entry::new();
        entry.add_css_class("entry-field");
        entry.set_hexpand(true);
        entry.set_placeholder_text(Some("https://example.org"));
        let go = ui::primary_button("Open in Firefox");
        addr_row.append(&entry);
        addr_row.append(&go);
        content.append(&addr_row);

        let message = ui::wrap_label("", &["small"]);
        content.append(&message);

        // Quick links
        let quick = ui::card(&{
            let b = ui::vbox(8);
            b.append(&ui::label("Quick links", &["card-title"]));
            let row = ui::hbox(8);
            for (label, url) in [
                ("Debian documentation", "https://www.debian.org/doc/"),
                ("Wayland", "https://wayland.freedesktop.org/"),
                ("Firefox", "https://www.mozilla.org/firefox/"),
            ] {
                let btn = ui::flat_button(label);
                let entry_c = entry.clone();
                let message_c = message.clone();
                btn.connect_clicked(move |_| {
                    entry_c.set_text(url);
                    submit_address(&entry_c, &message_c);
                });
                row.append(&btn);
            }
            b.append(&row);
            b
        });
        content.append(&quick);

        // Engine info
        let engine = ui::card(&{
            let b = ui::vbox(4);
            b.append(&ui::label("Web engine", &["card-title"]));
            match firefox_available() {
                Some(path) => b.append(&ui::label(&format!("Firefox ESR is available at {path}. {}", firefox_version()), &["small"])),
                None => b.append(&ui::label("Firefox ESR was not found at /usr/bin/firefox-esr. Install firefox-esr with the Application Center.", &["warn"])),
            }
            b.append(&ui::label("Privacy note: this start page does not contact any server or collect telemetry.", &["small"]));
            b
        });
        content.append(&engine);

        {
            let entry = entry.clone();
            let message = message.clone();
            go.connect_clicked(move |_| submit_address(&entry, &message));
        }
        {
            let entry_c = entry.clone();
            let message_c = message.clone();
            entry.connect_activate(move |_| submit_address(&entry_c, &message_c));
        }

        let (bar, _status) = ui::statusbar("Rendering engine: Firefox ESR (Wayland). This window is the UNIFIED OS start page and launcher.");

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&{
            let holder = ui::vbox(0);
            holder.set_margin_top(24);
            holder.set_margin_start(28);
            holder.set_margin_end(28);
            holder.append(&content);
            let sw = gtk4::ScrolledWindow::new();
            sw.set_hexpand(true);
            sw.set_vexpand(true);
            sw.set_child(Some(&holder));
            sw
        });
        root.append(&bar);
        window.set_child(Some(&root));
        gtk4::prelude::GtkWindowExt::set_focus(&window, Some(&entry));
        window.present();
    });

    horizon_desktop::run_app(&app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_http_and_https() {
        assert_eq!(normalize_url("https://example.org/path?q=1").unwrap(), "https://example.org/path?q=1");
        assert_eq!(normalize_url("http://example.org").unwrap(), "http://example.org");
    }

    #[test]
    fn adds_https_for_bare_hosts() {
        assert_eq!(normalize_url("example.org").unwrap(), "https://example.org");
        assert_eq!(normalize_url("  docs.debian.org/releases  ").unwrap(), "https://docs.debian.org/releases");
    }

    #[test]
    fn rejects_dangerous_schemes_and_garbage() {
        assert!(normalize_url("javascript:alert(1)").is_err());
        assert!(normalize_url("file:///etc/shadow").is_err());
        assert!(normalize_url("data:text/html,hi").is_err());
        assert!(normalize_url("").is_err());
        assert!(normalize_url("not a url").is_err());
        assert!(normalize_url("https://").is_err());
        assert!(normalize_url("hello").is_err());
        assert!(normalize_url("https://example.org/' ; rm -rf /").is_err());
        assert!(normalize_url("https://localhost").is_err());
    }
}
