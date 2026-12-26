//! Settings — appearance, performance modes, system actions and about page.

use gtk4::prelude::*;
use gtk4::{Application, Box, ComboBoxText, Orientation, Stack};
use horizon_desktop::branding;
use horizon_desktop::catalog;
use horizon_desktop::perf::{self, PerformanceMode};
use horizon_desktop::settings::{self, Settings};
use horizon_desktop::sys;
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::cell::RefCell;
use std::rc::Rc;

fn apply_perf_mode(mode: PerformanceMode) -> Result<String, String> {
    // Prefer pkexec so the helper runs with the caller's desktop session and polkit
    // authentication. This is the only privileged action in Settings.
    let output = std::process::Command::new("pkexec")
        .arg("/usr/bin/horizon-perf-set")
        .arg(mode.id())
        .output();
    match output {
        Ok(out) if out.status.success() => Ok(format!("Performance mode is now {} ({}).", mode.label(), mode.id())),
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            // pkexec exits 126/127 when authentication is cancelled or no agent exists.
            let detail = if err.is_empty() {
                format!("pkexec exited with status {:?}", out.status.code())
            } else {
                err
            };
            Err(format!(
                "Could not switch performance mode: {detail}. If authentication was cancelled, try again and approve the polkit prompt."
            ))
        }
        Err(e) => Err(format!("Could not run pkexec: {e}")),
    }
}

fn page_scrolled(content: &impl IsA<gtk4::Widget>) -> gtk4::ScrolledWindow {
    let holder = ui::vbox(12);
    holder.set_margin_top(18);
    holder.set_margin_bottom(18);
    holder.set_margin_start(22);
    holder.set_margin_end(22);
    holder.append(content);
    let sw = gtk4::ScrolledWindow::new();
    sw.set_hexpand(true);
    sw.set_vexpand(true);
    sw.set_child(Some(&holder));
    sw
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.Settings")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let brand = branding::load_branding();
        let window = ui::app_window(app, "Settings — UNIFIED OS", 980, 680);

        let current: Rc<RefCell<Settings>> = Rc::new(RefCell::new(settings::load()));
        let stack = Stack::new();
        stack.set_hexpand(true);
        stack.set_vexpand(true);

        // ---------- Appearance page ----------
        let look = ui::vbox(12);

        let bg_card = ui::vbox(8);
        bg_card.add_css_class("card");
        bg_card.append(&ui::label("Desktop background", &["card-title"]));
        bg_card.append(&ui::wrap_label("Choose the gradient used by the desktop background. The shell reads this setting when the session starts.", &["small"]));
        let bg_combo = ComboBoxText::new();
        for p in theme::PALETTES {
            bg_combo.append(Some(p.id), p.label);
        }
        bg_combo.set_active_id(Some(&current.borrow().background));
        bg_card.append(&bg_combo);
        look.append(&bg_card);

        let clock_card = ui::vbox(8);
        clock_card.add_css_class("card");
        clock_card.append(&ui::label("Panel clock", &["card-title"]));
        let clock24 = gtk4::CheckButton::with_label("Use 24-hour clock");
        clock24.set_active(current.borrow().clock_24h);
        let seconds = gtk4::CheckButton::with_label("Show seconds (can increase idle wakeups)");
        seconds.set_active(current.borrow().show_clock_seconds);
        clock_card.append(&clock24);
        clock_card.append(&seconds);
        look.append(&clock_card);

        let desktop_card = ui::vbox(8);
        desktop_card.add_css_class("card");
        desktop_card.append(&ui::label("Desktop shell and notifications", &["card-title"]));
        let dock = gtk4::CheckButton::with_label("Show application dock");
        dock.set_active(current.borrow().dock_enabled);
        let notif = gtk4::CheckButton::with_label("Enable desktop notifications");
        notif.set_active(current.borrow().notifications_enabled);
        desktop_card.append(&dock);
        desktop_card.append(&notif);
        desktop_card.append(&ui::wrap_label("Shell layout changes take effect at the next login (log out and sign in again).", &["small"]));
        look.append(&desktop_card);

        let look_actions = ui::hbox(8);
        let save_look = ui::primary_button("Save appearance");
        let reset_look = ui::flat_button("Reset to defaults");
        look_actions.append(&save_look);
        look_actions.append(&reset_look);
        look.append(&look_actions);

        let look_status = ui::wrap_label("", &["small"]);
        look.append(&look_status);

        bg_combo.connect_changed({
            let current = current.clone();
            let bg_combo = bg_combo.clone();
            move |_| {
                if let Some(id) = bg_combo.active_id() {
                    current.borrow_mut().background = id.to_string();
                }
            }
        });
        clock24.connect_toggled({
            let current = current.clone();
            move |c| current.borrow_mut().clock_24h = c.is_active()
        });
        seconds.connect_toggled({
            let current = current.clone();
            move |c| current.borrow_mut().show_clock_seconds = c.is_active()
        });
        dock.connect_toggled({
            let current = current.clone();
            move |c| current.borrow_mut().dock_enabled = c.is_active()
        });
        notif.connect_toggled({
            let current = current.clone();
            move |c| current.borrow_mut().notifications_enabled = c.is_active()
        });
        save_look.connect_clicked({
            let current = current.clone();
            let look_status = look_status.clone();
            move |_| match settings::save(&current.borrow()) {
                Ok(_) => {
                    look_status.set_text("Appearance saved. Log out and sign back in to apply shell changes.");
                    look_status.remove_css_class("danger");
                    look_status.add_css_class("ok");
                }
                Err(e) => {
                    look_status.set_text(&format!("Could not save settings: {e}"));
                    look_status.remove_css_class("ok");
                    look_status.add_css_class("danger");
                }
            }
        });
        reset_look.connect_clicked({
            let current = current.clone();
            let bg_combo = bg_combo.clone();
            let clock24 = clock24.clone();
            let seconds = seconds.clone();
            let dock = dock.clone();
            let notif = notif.clone();
            let look_status = look_status.clone();
            move |_| {
                let mut s = current.borrow().clone();
                let d = Settings::default();
                s.background = d.background.clone();
                s.clock_24h = d.clock_24h;
                s.show_clock_seconds = d.show_clock_seconds;
                s.dock_enabled = d.dock_enabled;
                s.notifications_enabled = d.notifications_enabled;
                *current.borrow_mut() = s.clone();
                bg_combo.set_active_id(Some(&s.background));
                clock24.set_active(s.clock_24h);
                seconds.set_active(s.show_clock_seconds);
                dock.set_active(s.dock_enabled);
                notif.set_active(s.notifications_enabled);
                look_status.set_text("Reset to defaults (not saved yet).");
            }
        });
        stack.add_named(&page_scrolled(&look), Some("appearance"));

        // ---------- Performance page ----------
        let perf_page = ui::vbox(12);
        let perf_card = ui::vbox(8);
        perf_card.add_css_class("card");
        perf_card.append(&ui::label("Active performance mode", &["card-title"]));
        let active_label = ui::wrap_label("", &["accent"]);
        perf_card.append(&active_label);
        perf_page.append(&perf_card);

        let perf_combo = ComboBoxText::new();
        for m in PerformanceMode::all() {
            perf_combo.append(Some(m.id()), &format!("{} — {}", m.label(), m.id()));
        }
        let initial_mode = perf::read_current();
        perf_combo.set_active_id(Some(initial_mode.id()));

        let modes_card = ui::vbox(8);
        modes_card.add_css_class("card");
        modes_card.append(&ui::label("Choose a mode", &["card-title"]));
        modes_card.append(&perf_combo);
        let mode_desc = ui::wrap_label(initial_mode.description(), &["small"]);
        modes_card.append(&mode_desc);

        let apply_perf = ui::primary_button("Apply performance mode (requires authentication)");
        modes_card.append(&apply_perf);
        modes_card.append(&ui::wrap_label(
            "Changing the mode runs the privileged helper /usr/bin/horizon-perf-set through polkit. It writes /etc/unifiedos/performance-mode. The shell and first-party apps read the mode to reduce visual effects and sampling rates. No compatibility service is started automatically.",
            &["small"],
        ));
        let perf_status = ui::wrap_label("", &["small"]);
        modes_card.append(&perf_status);
        perf_page.append(&modes_card);

        // Mode comparison table
        let table_card = ui::vbox(4);
        table_card.add_css_class("card");
        table_card.append(&ui::label("What each mode changes", &["card-title"]));
        for m in PerformanceMode::all() {
            table_card.append(&ui::wrap_label(
                &format!(
                    "{}: shell refresh {} s, decorative background: {}, live task sampling: {}, compatibility services: {} (never auto-started).",
                    m.label(),
                    m.shell_refresh_secs(),
                    if m.background_effects() { "on" } else { "off" },
                    if m.live_sampling() { "on by default" } else { "off by default" },
                    if m.compat_services_enabled() { "available for manual use" } else { "available for manual use" }
                ),
                &["small"],
            ));
        }
        perf_page.append(&table_card);

        perf_combo.connect_changed({
            let mode_desc = mode_desc.clone();
            move |c| {
                if let Some(id) = c.active_id() {
                    if let Some(m) = PerformanceMode::from_id(&id) {
                        mode_desc.set_text(m.description());
                    }
                }
            }
        });
        apply_perf.connect_clicked({
            let perf_combo = perf_combo.clone();
            let perf_status = perf_status.clone();
            let active_label = active_label.clone();
            let current = current.clone();
            move |_| {
                let id = perf_combo.active_id().unwrap_or_default().to_string();
                let mode = match PerformanceMode::from_id(&id) {
                    Some(m) => m,
                    None => {
                        perf_status.set_text("Select a valid performance mode first.");
                        return;
                    }
                };
                match apply_perf_mode(mode) {
                    Ok(msg) => {
                        perf_status.set_text(&msg);
                        perf_status.remove_css_class("danger");
                        perf_status.add_css_class("ok");
                        current.borrow_mut().performance_mode = mode.id().to_string();
                        let _ = settings::save(&current.borrow());
                        active_label.set_text(&format!("{} ({})", mode.label(), mode.id()));
                    }
                    Err(msg) => {
                        perf_status.set_text(&msg);
                        perf_status.remove_css_class("ok");
                        perf_status.add_css_class("danger");
                    }
                }
            }
        });
        stack.add_named(&page_scrolled(&perf_page), Some("performance"));

        // ---------- System page ----------
        let sys_page = ui::vbox(12);
        let actions_card = ui::vbox(8);
        actions_card.add_css_class("card");
        actions_card.append(&ui::label("Applications", &["card-title"]));
        let app_row = ui::hbox(8);
        for (label, id) in [
            ("System Information", "sysinfo"),
            ("Diagnostics Center", "diagnostics"),
            ("Application Center", "appcenter"),
            ("Compatibility Center", "compat"),
            ("Install UNIFIED OS", "installer"),
        ] {
            let b = ui::flat_button(label);
            let launch_id = id.to_string();
            b.connect_clicked(move |_| {
                if let Some(a) = catalog::find(&launch_id) {
                    catalog::launch_app(a);
                }
            });
            app_row.append(&b);
        }
        actions_card.append(&app_row);
        sys_page.append(&actions_card);

        let power_card = ui::vbox(8);
        power_card.add_css_class("card");
        power_card.append(&ui::label("Session and power", &["card-title"]));
        power_card.append(&ui::wrap_label("Logging out ends the desktop session. Reboot and power off ask the system's logind service (polkit may request authentication).", &["small"]));
        let power_row = ui::hbox(8);
        let logout = ui::flat_button("Log Out");
        let reboot = ui::flat_button("Restart");
        let poweroff = ui::danger_button("Power Off");
        power_row.append(&logout);
        power_row.append(&reboot);
        power_row.append(&poweroff);
        power_card.append(&power_row);
        let power_status = ui::wrap_label("", &["small"]);
        power_card.append(&power_status);
        logout.connect_clicked(|_| {
            catalog::launch_command("labwc --exit");
        });
        {
            let power_status = power_status.clone();
            reboot.connect_clicked(move |_| {
                let ok = std::process::Command::new("systemctl").arg("reboot").status().map(|s| s.success()).unwrap_or(false);
                if !ok {
                    power_status.set_text("Restart request failed. You can also close the session and use the power menu.");
                }
            });
        }
        {
            let power_status = power_status.clone();
            poweroff.connect_clicked(move |_| {
                let ok = std::process::Command::new("systemctl").arg("poweroff").status().map(|s| s.success()).unwrap_or(false);
                if !ok {
                    power_status.set_text("Power off request failed. You can also close the session and use the power menu.");
                }
            });
        }
        sys_page.append(&power_card);

        let detail_card = ui::vbox(2);
        detail_card.add_css_class("card");
        detail_card.append(&ui::label("This system", &["card-title"]));
        detail_card.append(&ui::kv_row("Hostname", &sys::hostname()));
        detail_card.append(&ui::kv_row("Kernel", &sys::kernel_version()));
        detail_card.append(&ui::kv_row("Firmware", sys::firmware_mode()));
        detail_card.append(&ui::kv_row("Uptime", &ui::human_duration(sys::uptime_secs())));
        detail_card.append(&ui::kv_row("Settings file", &settings::settings_path().display().to_string()));
        sys_page.append(&detail_card);
        stack.add_named(&page_scrolled(&sys_page), Some("system"));

        // ---------- About page ----------
        let about = ui::vbox(12);
        let about_card = ui::vbox(4);
        about_card.add_css_class("card");
        about_card.append(&ui::label(&brand.name, &["eyebrow"]));
        about_card.append(&ui::h1(&format!("{} {}", brand.version_line(), "")));
        about_card.append(&ui::wrap_label(&brand.tagline, &["subtitle"]));
        about_card.append(&ui::kv_row("Edition", &brand.edition));
        about_card.append(&ui::kv_row("Version", &brand.version));
        about_card.append(&ui::kv_row("Debian base codename", &brand.codename));
        about_card.append(&ui::kv_row("First-party license", &format!("{} (see /usr/share/doc/unified-os/copyright and LICENSE)", brand.license)));
        about_card.append(&ui::kv_row("Third-party components", "Each package keeps its own license; see THIRD_PARTY_NOTICES.txt and /usr/share/doc/<package>/copyright on the image."));
        about_card.append(&ui::kv_row("Firmware profile", "Free-only by default: main + contrib, no non-free firmware packages."));
        about_card.append(&ui::kv_row("Name status", "UNIFIED OS is a provisional product name."));
        about_card.append(&ui::kv_row("Compatibility", "Wine (64-bit first) is optional; Waydroid / Android apps are not claimed on this image; no native macOS compatibility is claimed."));
        about.append(&about_card);
        stack.add_named(&page_scrolled(&about), Some("about"));

        // ---------- Sidebar + root ----------
        let sidebar = ui::vbox(4);
        sidebar.add_css_class("sidebar");
        sidebar.set_size_request(190, -1);
        sidebar.append(&ui::label("Settings", &["eyebrow"]));
        let nav_items = [
            ("Appearance", "appearance"),
            ("Performance", "performance"),
            ("System", "system"),
            ("About", "about"),
        ];
        let mut nav_buttons: Vec<(gtk4::Button, &str)> = Vec::new();
        for (label, key) in nav_items {
            let b = ui::button(label, &["nav-btn"]);
            b.set_halign(gtk4::Align::Fill);
            sidebar.append(&b);
            nav_buttons.push((b, key));
        }
        for (b, key) in &nav_buttons {
            let stack_c = stack.clone();
            let key = key.to_string();
            let all: Vec<gtk4::Button> = nav_buttons.iter().map(|(b, _)| b.clone()).collect();
            let this = b.clone();
            b.connect_clicked(move |_| {
                stack_c.set_visible_child_name(&key);
                for other in &all {
                    other.remove_css_class("nav-btn-active");
                }
                this.add_css_class("nav-btn-active");
            });
        }
        if let Some((first, _)) = nav_buttons.first() {
            first.add_css_class("nav-btn-active");
        }
        active_label.set_text(&format!("{} ({})", initial_mode.label(), initial_mode.id()));

        let body = ui::hbox(0);
        body.set_hexpand(true);
        body.set_vexpand(true);
        body.append(&sidebar);
        body.append(&stack);

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&body);
        let (bar, _) = ui::statusbar(&format!(
            "{} — settings are stored per-user in ~/.config/unifiedos/settings.json; performance mode is system-wide in /etc/unifiedos/performance-mode",
            brand.version_line()
        ));
        root.append(&bar);
        window.set_child(Some(&root));
        window.present();
    });

    horizon_desktop::run_app(&app);
}
