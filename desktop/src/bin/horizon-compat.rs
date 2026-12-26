//! Compatibility Center — Windows apps via optional Wine (64-bit first), Android
//! apps via Waydroid only when the kernel exposes binder devices (never started
//! automatically), an explicitly-labelled mobile-style desktop simulation, and an
//! honest "not supported" statement for native macOS software.

use gtk4::prelude::*;
use gtk4::{
    Application, Box, FileChooserAction, FileChooserNative, Orientation, ResponseType, Stack,
};
use horizon_desktop::catalog;
use horizon_desktop::sys;
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::path::Path;

const COMPAT_CSS: &str = r#"
.phone {
  background-color: #0a1020;
  border: 2px solid #3b7cff;
  border-radius: 28px;
  padding: 14px;
}
.phone-screen {
  background-color: #111b30;
  border-radius: 20px;
  padding: 14px;
}
.phone-tile {
  background-color: #1b2b48;
  border: 1px solid #2c4066;
  border-radius: 12px;
  padding: 10px 6px;
  min-width: 64px;
}
.phone-tile:hover { border-color: #4c8dff; background-color: #223758; }
.notice {
  background-color: #2c2410;
  border: 1px solid #5c4a1c;
  border-radius: 10px;
  padding: 10px 12px;
  color: #f0d58a;
}
"#;

fn install_compat_css() {
    if let Some(display) = gtk4::gdk::Display::default() {
        let provider = gtk4::CssProvider::new();
        provider.load_from_data(COMPAT_CSS);
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION + 2,
        );
    }
}

fn pill(text: &str, class: &str) -> gtk4::Label {
    let l = ui::label(text, &["pill", class]);
    l.set_halign(gtk4::Align::Start);
    l
}

fn wine_version() -> Option<String> {
    for bin in ["/usr/bin/wine64", "/usr/bin/wine"] {
        if Path::new(bin).exists() {
            if let Some(out) = sys::run_capture(bin, &["--version"]) {
                let v = out.trim().to_string();
                if !v.is_empty() {
                    return Some(v);
                }
            }
            return Some("installed (version unknown)".to_string());
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinderStatus {
    pub device_present: bool,
    pub device_paths: Vec<String>,
    pub kernel_release: String,
    pub waydroid_installed: bool,
    pub supported: bool,
    pub explanation: String,
}

pub fn detect_binder() -> BinderStatus {
    let candidates = ["/dev/binder", "/dev/binderfs/binder", "/dev/binder-control", "/dev/binderfs/binder-control", "/dev/hwbinder", "/dev/vndbinder"];
    let found: Vec<String> = candidates.iter().filter(|p| Path::new(p).exists()).map(|p| p.to_string()).collect();
    let device_present = !found.is_empty();
    let kernel_release = sys::kernel_version();
    let waydroid_installed = ["/usr/bin/waydroid", "/usr/sbin/waydroid"].iter().any(|p| Path::new(p).exists());
    let supported = device_present && waydroid_installed;
    let explanation = if supported {
        "This kernel exposes Android binder devices and Waydroid is installed. You can start Waydroid manually from a terminal with 'waydroid session start'. It is never started automatically."
            .to_string()
    } else if device_present && !waydroid_installed {
        "This kernel exposes Android binder devices, but the Waydroid runtime is not installed in this image. Android applications cannot run until a Waydroid package compatible with this release is installed manually. Waydroid is never started automatically."
            .to_string()
    } else if waydroid_installed && !device_present {
        "Waydroid is installed but the running kernel does not expose Android binder devices. Android applications cannot run in this environment."
            .to_string()
    } else {
        format!(
            "This kernel ({kernel_release}) does not expose Android binder devices (/dev/binder, /dev/binderfs/binder, /dev/hwbinder not found) and Waydroid is not installed. In this environment Android applications cannot run. This is typical for virtual machines and for the default desktop image; UNIFIED OS does not fake Android support here."
        )
    };
    BinderStatus {
        device_present,
        device_paths: found,
        kernel_release,
        waydroid_installed,
        supported,
        explanation,
    }
}

fn install_wine_64() -> Result<String, String> {
    let output = std::process::Command::new("pkexec")
        .args([
            "/usr/bin/apt-get",
            "install",
            "-y",
            "--no-install-recommends",
            "-o",
            "Dpkg::Options::=--force-confold",
            "wine64",
            "wine",
        ])
        .env("DEBIAN_FRONTEND", "noninteractive")
        .output();
    match output {
        Ok(out) if out.status.success() => Ok("Wine 64-bit was installed. Open this page again to see the detected version; launch Windows programs with 'wine64 <program.exe>'.".to_string()),
        Ok(out) => {
            let text = format!(
                "{}\n{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            let tail: Vec<&str> = text.lines().rev().take(6).collect();
            let msg: Vec<&str> = tail.into_iter().rev().collect();
            Err(format!(
                "Wine installation did not complete (APT needs a configured package source and network access; this offline evaluation image may not have one). Last output:\n{}",
                msg.join("\n")
            ))
        }
        Err(e) => Err(format!("Could not run pkexec/apt-get: {e}")),
    }
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.Compat")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        install_compat_css();
        let window = ui::app_window(app, "Compatibility Center — UNIFIED OS", 1020, 720);

        let stack = Stack::new();
        stack.set_hexpand(true);
        stack.set_vexpand(true);

        // ---------------- Windows (Wine) ----------------
        let wine_page = ui::vbox(12);
        wine_page.set_margin_top(18);
        wine_page.set_margin_bottom(18);
        wine_page.set_margin_start(22);
        wine_page.set_margin_end(22);

        let wine_card = ui::vbox(8);
        wine_card.add_css_class("card");
        wine_card.append(&ui::label("Windows applications with Wine", &["card-title"]));
        let wine_status_row = ui::hbox(8);
        wine_status_row.append(&ui::label("Status:", &["dim"]));
        let wine_version_label = ui::wrap_label("checking…", &["accent"]);
        wine_status_row.append(&wine_version_label);
        wine_card.append(&wine_status_row);
        wine_card.append(&ui::wrap_label(
            "Wine is an optional compatibility layer for Windows programs. 64-bit Windows applications are the first target. 32-bit Windows applications need i386 multiarch support which is not enabled by default. Wine is not installed by default in the evaluation image; installing it pulls third-party packages from Debian's main archive and is a manual action. No Windows software is bundled.",
            &["small"],
        ));
        let wine_buttons = ui::hbox(8);
        let wine_install = ui::primary_button("Install Wine 64-bit via APT (requires authentication)");
        let wine_run = ui::flat_button("Run a Windows program (.exe)…");
        wine_buttons.append(&wine_install);
        wine_buttons.append(&wine_run);
        wine_card.append(&wine_buttons);
        let wine_message = ui::wrap_label("", &["small"]);
        wine_card.append(&wine_message);
        wine_page.append(&wine_card);

        let wine_notes = ui::vbox(4);
        wine_notes.add_css_class("card");
        wine_notes.append(&ui::label("What to expect", &["card-title"]));
        for line in [
            "Wine runs many 64-bit Windows GUI and console programs, but compatibility varies by application.",
            "A Wine prefix is created per user under ~/.wine the first time Wine runs. Removing it is done by deleting that folder.",
            "Wine is optional and never starts automatically. Its presence does not imply any Windows application is licensed or supported.",
            "No graphics driver passthrough is required; software rendering works in virtual machines, with lower performance.",
        ] {
            wine_notes.append(&ui::wrap_label(&format!("• {line}"), &["small"]));
        }
        wine_page.append(&wine_notes);
        stack.add_named(&wine_page, Some("wine"));

        // ---------------- Android (Waydroid) ----------------
        let binder = detect_binder();
        let android_page = ui::vbox(12);
        android_page.set_margin_top(18);
        android_page.set_margin_bottom(18);
        android_page.set_margin_start(22);
        android_page.set_margin_end(22);

        let android_card = ui::vbox(8);
        android_card.add_css_class("card");
        android_card.append(&ui::label("Android applications with Waydroid", &["card-title"]));
        let status_row = ui::hbox(8);
        status_row.append(&ui::label("Waydroid usable here:", &["dim"]));
        if binder.supported {
            status_row.append(&pill("Supported on this kernel", "pill-ok"));
        } else {
            status_row.append(&pill("Not available in this environment", "pill-danger"));
        }
        android_card.append(&status_row);
        android_card.append(&ui::kv_row("Kernel release", &binder.kernel_release));
        let binder_device_text = if binder.device_present {
            binder.device_paths.join(", ")
        } else {
            "not present".to_string()
        };
        android_card.append(&ui::kv_row("Android binder devices", &binder_device_text));
        android_card.append(&ui::kv_row(
            "Waydroid runtime",
            if binder.waydroid_installed { "installed" } else { "not installed" },
        ));
        let expl = ui::wrap_label(&binder.explanation, &["small"]);
        android_card.append(&expl);
        if binder.supported {
            let start_row = ui::hbox(8);
            let start_btn = ui::flat_button("Open a terminal to start Waydroid manually");
            start_btn.connect_clicked(|_| {
                if let Some(t) = catalog::find("terminal") {
                    catalog::launch_app(t);
                }
            });
            start_row.append(&start_btn);
            android_card.append(&start_row);
        }
        android_card.append(&ui::wrap_label(
            "Rules for this center: Waydroid is only offered when the running kernel exposes Android binder devices; it is never enabled at boot or auto-started; no Android runtime is faked inside virtual machines; and no generic ARM64 phone support is claimed by this amd64 desktop image.",
            &["small"],
        ));
        android_page.append(&android_card);
        stack.add_named(&android_page, Some("android"));

        // ---------------- Mobile preview (desktop simulation) ----------------
        let mobile_page = ui::vbox(12);
        mobile_page.set_margin_top(18);
        mobile_page.set_margin_bottom(18);
        mobile_page.set_margin_start(22);
        mobile_page.set_margin_end(22);

        let notice = ui::wrap_label(
            "DESKTOP SIMULATION ONLY — This is a visual preview of how a mobile-style UNIFIED OS interface could look. It is not Android, not Waydroid, not a mobile operating system and not a phone build. Buttons below do nothing except show a message. No mobile reference-device support is claimed.",
            &["notice"],
        );
        mobile_page.append(&notice);

        let preview_row = ui::hbox(20);
        let phone = ui::vbox(10);
        phone.add_css_class("phone");
        phone.set_size_request(300, -1);
        phone.set_valign(gtk4::Align::Start);
        let screen = ui::vbox(10);
        screen.add_css_class("phone-screen");
        screen.append(&ui::label("UNIFIED OS · mobile preview (simulated)", &["small", "accent"]));
        let clock = ui::label("--:--", &["h1"]);
        screen.append(&clock);
        let msg = ui::wrap_label("Tap a simulated app icon.", &["small"]);
        let grid = gtk4::Grid::new();
        grid.set_column_spacing(8);
        grid.set_row_spacing(8);
        let tiles = [
            ("Phone", "call-start-symbolic"),
            ("Messages", "mail-message-new-symbolic"),
            ("Camera", "camera-photo-symbolic"),
            ("Files", "system-file-manager-symbolic"),
            ("Browser", "web-browser-symbolic"),
            ("Settings", "emblem-system-symbolic"),
        ];
        for (i, (name, icon)) in tiles.iter().enumerate() {
            let tile = gtk4::Button::new();
            tile.add_css_class("phone-tile");
            let inner = ui::vbox(4);
            let img = gtk4::Image::from_icon_name(icon);
            img.set_pixel_size(24);
            inner.append(&img);
            let l = ui::label(name, &["small"]);
            l.set_halign(gtk4::Align::Center);
            inner.append(&l);
            tile.set_child(Some(&inner));
            let msg_c = msg.clone();
            let name_s = name.to_string();
            tile.connect_clicked(move |_| {
                msg_c.set_text(&format!(
                    "'{name_s}' is a simulated icon: this preview does not launch any mobile app or runtime."
                ));
            });
            grid.attach(&tile, (i % 3) as i32, (i / 3) as i32, 1, 1);
        }
        screen.append(&grid);
        screen.append(&msg);
        let fake_nav = ui::hbox(8);
        for label in ["◀ Back", "● Home", "■ Recent"] {
            fake_nav.append(&ui::label(label, &["small", "dim"]));
        }
        screen.append(&fake_nav);
        phone.append(&screen);
        preview_row.append(&phone);

        let mobile_text = ui::vbox(8);
        mobile_text.set_hexpand(true);
        mobile_text.append(&ui::label("Why this is only a simulation", &["card-title"]));
        for line in [
            "This amd64 desktop evaluation image does not contain a mobile device port, a phone kernel, a touch-optimised system image or telephony support.",
            "The panel above is rendered by the same GTK4 desktop toolkit as the rest of this window. It does no networking, launches no Android runtime and stores no data.",
            "Choosing a reference mobile device and building a real mobile edition is a separate future project and has been deferred.",
        ] {
            mobile_text.append(&ui::wrap_label(&format!("• {line}"), &["small"]));
        }
        preview_row.append(&mobile_text);
        mobile_page.append(&preview_row);
        stack.add_named(&mobile_page, Some("mobile"));

        // ---------------- macOS ----------------
        let mac_page = ui::vbox(12);
        mac_page.set_margin_top(18);
        mac_page.set_margin_bottom(18);
        mac_page.set_margin_start(22);
        mac_page.set_margin_end(22);
        let mac_card = ui::vbox(8);
        mac_card.add_css_class("card");
        mac_card.append(&ui::label("macOS applications", &["card-title"]));
        mac_card.append(&pill("Not supported", "pill-danger"));
        mac_card.append(&ui::wrap_label(
            "Native macOS applications cannot run on UNIFIED OS. No macOS compatibility layer, emulator or runtime is included, and none is claimed. If you need a specific macOS-only tool, use a supported platform for it.",
            &["small"],
        ));
        mac_page.append(&mac_card);
        stack.add_named(&mac_page, Some("macos"));

        // ---------------- Live actions ----------------
        {
            let wine_version_label = wine_version_label.clone();
            let wine_message = wine_message.clone();
            wine_install.connect_clicked(move |_| {
                if wine_version().is_some() {
                    wine_message.set_text("Wine is already installed on this system.");
                    return;
                }
                wine_message.set_text("Requesting installation through pkexec/APT… approve the polkit prompt if one appears. This can take a while.");
                match install_wine_64() {
                    Ok(msg) => {
                        wine_message.set_text(&msg);
                        wine_message.add_css_class("ok");
                        wine_version_label.set_text(&wine_version().unwrap_or_else(|| "installed".to_string()));
                    }
                    Err(msg) => {
                        wine_message.set_text(&msg);
                        wine_message.add_css_class("danger");
                    }
                }
            });
        }
        {
            let wine_message = wine_message.clone();
            let wine_version_label = wine_version_label.clone();
            wine_run.connect_clicked({
                let window = window.clone();
                move |_| {
                    let current = wine_version();
                    let bin = if Path::new("/usr/bin/wine64").exists() {
                        "/usr/bin/wine64"
                    } else if Path::new("/usr/bin/wine").exists() {
                        "/usr/bin/wine"
                    } else {
                        ""
                    };
                    if current.is_none() || bin.is_empty() {
                        wine_message.set_text("Wine is not installed yet. Install Wine 64-bit first.");
                        return;
                    }
                    let dlg = FileChooserNative::new(
                        Some("Choose a Windows program (.exe)"),
                        Some(&window),
                        FileChooserAction::Open,
                        Some("Run with Wine"),
                        Some("Cancel"),
                    );
                    let wine_message_c = wine_message.clone();
                    let wine_version_label_c = wine_version_label.clone();
                    dlg.connect_response(move |d, resp| {
                        if resp == ResponseType::Accept {
                            if let Some(file) = d.file() {
                                if let Some(path) = file.path() {
                                    let p = path.to_string_lossy().to_string();
                                    if p.to_lowercase().ends_with(".exe") {
                                        if catalog::launch_command(&format!("{bin} '{p}'")) {
                                            wine_message_c.set_text(&format!("Asked Wine to run {p}"));
                                            wine_version_label_c.set_text(&wine_version().unwrap_or_else(|| "installed".to_string()));
                                        } else {
                                            wine_message_c.set_text("Could not start Wine.");
                                        }
                                    } else {
                                        wine_message_c.set_text("Please choose a Windows .exe file.");
                                    }
                                }
                            }
                        }
                        d.destroy();
                    });
                    dlg.show();
                }
            });
        }
        wine_version_label.set_text(&match wine_version() {
            Some(v) => format!("Installed — {v}"),
            None => "Not installed (optional component)".to_string(),
        });
        if wine_version().is_some() {
            wine_install.set_label("Wine is already installed");
            wine_install.set_sensitive(false);
        }

        // ---------------- Sidebar / shell ----------------
        let sidebar = ui::vbox(4);
        sidebar.add_css_class("sidebar");
        sidebar.set_size_request(190, -1);
        sidebar.append(&ui::label("Compatibility", &["eyebrow"]));
        let items = [
            ("Windows apps (Wine)", "wine"),
            ("Android apps (Waydroid)", "android"),
            ("Mobile preview (simulated)", "mobile"),
            ("macOS apps (not supported)", "macos"),
        ];
        let mut buttons: Vec<(gtk4::Button, &str)> = Vec::new();
        for (label, key) in items {
            let b = ui::button(label, &["nav-btn"]);
            b.set_halign(gtk4::Align::Fill);
            sidebar.append(&b);
            buttons.push((b, key));
        }
        for (b, key) in &buttons {
            let stack_c = stack.clone();
            let key_s = key.to_string();
            let all: Vec<gtk4::Button> = buttons.iter().map(|(b, _)| b.clone()).collect();
            let this = b.clone();
            b.connect_clicked(move |_| {
                stack_c.set_visible_child_name(&key_s);
                for other in &all {
                    other.remove_css_class("nav-btn-active");
                }
                this.add_css_class("nav-btn-active");
            });
        }
        if let Some((first, _)) = buttons.first() {
            first.add_css_class("nav-btn-active");
        }

        // Simulated phone clock ticks once per second.
        gtk4::glib::timeout_add_seconds_local(1, move || {
            let now = gtk4::glib::DateTime::now_local().ok();
            if let Some(dt) = now {
                let text = dt.format("%H:%M").map(|s| s.to_string()).unwrap_or_else(|_| "--:--".into());
                clock.set_text(&text);
            }
            gtk4::glib::ControlFlow::Continue
        });

        let body = ui::hbox(0);
        body.set_hexpand(true);
        body.set_vexpand(true);
        body.append(&sidebar);
        body.append(&stack);

        let (bar, _) = ui::statusbar("Wine is optional and manual. Waydroid requires kernel binder support and is never auto-started. Mobile preview is a desktop simulation. No macOS compatibility is claimed.");

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&body);
        root.append(&bar);
        window.set_child(Some(&root));
        window.present();
    });

    horizon_desktop::run_app(&app);
}
