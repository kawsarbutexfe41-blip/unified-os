//! horizon-shell — the UNIFIED OS desktop shell.
//!
//! Runs as a Wayland layer-shell client under labwc and provides:
//!   * desktop background (gradient + optional decorative orbs) with right-click menu
//!   * top panel with launcher, quick actions, notifications, control center and clock
//!   * application dock
//!   * full-screen application launcher with live search
//!   * overview (all applications + shortcut reference)
//!   * notification history popover (via dunstctl when dunst is running)
//!   * control center popover (performance mode, Do Not Disturb, power actions)
//!
//! Keyboard shortcuts (configured in /etc/xdg/labwc/rc.xml) run
//! `horizon-shell --toggle-launcher`, `--toggle-overview`, etc. A second
//! invocation forwards its command over a Unix socket in $XDG_RUNTIME_DIR and
//! exits, so the running shell stays the single instance.

use gtk4::prelude::*;
use gtk4::{Align, Application, ApplicationWindow, Box, Button, DrawingArea, Entry, FlowBox, GestureClick, Label, Orientation, Popover};
use gtk4::{gdk, glib};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use horizon_desktop::branding::{self, Branding};
use horizon_desktop::catalog;
use horizon_desktop::perf;
use horizon_desktop::settings::{self, Settings};
use horizon_desktop::sys;
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

// ---------------------------------------------------------------------------
// IPC with other invocations (keyboard shortcuts, launcher re-invocation)
// ---------------------------------------------------------------------------

fn socket_path() -> String {
    let dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
    format!("{dir}/unifiedos-shell.sock")
}

fn arg_to_command(arg: &str) -> Option<&'static str> {
    match arg {
        "--toggle-launcher" | "--launcher" => Some("toggle-launcher"),
        "--toggle-overview" | "--overview" => Some("toggle-overview"),
        "--control-center" => Some("control-center"),
        "--notifications" => Some("notifications"),
        "--context-menu" | "--menu" => Some("context-menu"),
        "--close-overlays" => Some("close-overlays"),
        "--logout" => Some("logout"),
        "--reboot" => Some("reboot"),
        "--poweroff" => Some("poweroff"),
        _ => None,
    }
}

fn send_command(commands: &[String]) -> bool {
    use std::io::Write;
    use std::os::unix::net::UnixStream;
    match UnixStream::connect(socket_path()) {
        Ok(mut stream) => {
            let payload = commands.join("\n");
            stream.write_all(payload.as_bytes()).is_ok() && stream.write_all(b"\n").is_ok()
        }
        Err(_) => false,
    }
}

fn spawn_listener(tx: std::sync::mpsc::Sender<String>) {
    use std::io::{BufRead, BufReader};
    use std::os::unix::net::UnixListener;
    let path = socket_path();
    let _ = std::fs::remove_file(&path);
    let listener = match UnixListener::bind(&path) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("[horizon-shell] could not listen on {path}: {e}");
            return;
        }
    };
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let reader = BufReader::new(stream);
            for line in reader.lines().map_while(Result::ok) {
                let line = line.trim().to_string();
                if !line.is_empty() {
                    let _ = tx.send(line);
                }
            }
        }
    });
}

// ---------------------------------------------------------------------------
// Pure helpers
// ---------------------------------------------------------------------------

/// Extract (title, body) pairs from `dunstctl history` JSON. The format is
/// `{"type":"a(susssssss)","data":[[{"appname":{"type":"string","data":".."},
/// "summary":{"type":"string","data":".."},"body":{...},...}, ...], ...]}`.
/// We walk the document tolerantly and collect every object that carries a
/// string `summary.data` field, so minor dunst version differences do not break
/// the display.
fn parse_dunst_history(json: &str) -> Vec<(String, String)> {
    fn walk(v: &serde_json::Value, out: &mut Vec<(String, String)>) {
        match v {
            serde_json::Value::Object(map) => {
                if let Some(summary) = map
                    .get("summary")
                    .and_then(|s| s.get("data"))
                    .and_then(|d| d.as_str())
                {
                    let body = map
                        .get("body")
                        .and_then(|s| s.get("data"))
                        .and_then(|d| d.as_str())
                        .unwrap_or("");
                    let app = map
                        .get("appname")
                        .and_then(|s| s.get("data"))
                        .and_then(|d| d.as_str())
                        .unwrap_or("");
                    let title = if app.is_empty() {
                        summary.to_string()
                    } else {
                        format!("{app}: {summary}")
                    };
                    out.push((title, body.to_string()));
                }
                for val in map.values() {
                    walk(val, out);
                }
            }
            serde_json::Value::Array(arr) => {
                for val in arr {
                    walk(val, out);
                }
            }
            _ => {}
        }
    }
    let value: serde_json::Value = match serde_json::from_str(json) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    walk(&value, &mut out);
    out.truncate(8);
    out
}

fn clock_text(show_seconds: bool) -> String {
    match glib::DateTime::now_local() {
        Ok(dt) => {
            let fmt = if show_seconds { "%H:%M:%S" } else { "%H:%M" };
            dt.format(fmt).map(|s| s.to_string()).unwrap_or_else(|_| "--:--".into())
        }
        Err(_) => "--:--".into(),
    }
}

fn clock_tooltip() -> String {
    match glib::DateTime::now_local() {
        Ok(dt) => dt
            .format("%A, %d %B %Y")
            .map(|s| s.to_string())
            .unwrap_or_default(),
        Err(_) => String::new(),
    }
}

fn dunstctl_available() -> bool {
    ["/usr/bin/dunstctl", "/usr/local/bin/dunstctl"]
        .iter()
        .any(|p| std::path::Path::new(p).exists())
        || sys::run_capture("dunstctl", &["is-paused"]).is_some()
}

fn notifications_paused() -> bool {
    sys::run_capture("dunstctl", &["is-paused"])
        .map(|s| s.trim() == "true")
        .unwrap_or(false)
}

fn set_notifications_paused(paused: bool) {
    let _ = std::process::Command::new("dunstctl")
        .args(["set-paused", if paused { "true" } else { "false" }])
        .output();
}

fn clear_notifications() {
    let _ = std::process::Command::new("dunstctl").arg("history-clear").output();
    let _ = std::process::Command::new("dunstctl").arg("close-all").output();
}

fn logout() {
    // labwc --exit asks the running compositor to terminate; the greetd session
    // ends when labwc exits and greetd starts the greeter again.
    if !catalog::launch_command("labwc --exit") {
        eprintln!("[horizon-shell] could not run 'labwc --exit'");
    }
}

fn power(action: &str) {
    catalog::launch_command(&format!("systemctl {action}"));
}

// ---------------------------------------------------------------------------
// Widgets
// ---------------------------------------------------------------------------

fn layer_window(app: &Application, layer: Layer, namespace: &str) -> ApplicationWindow {
    let win = ApplicationWindow::new(app);
    win.add_css_class("shell-layer");
    win.init_layer_shell();
    win.set_layer(layer);
    win.set_namespace(namespace);
    win
}

fn fill_app_flow(
    flow: &FlowBox,
    apps: &[&'static catalog::AppEntry],
    columns: u32,
    close: &Rc<dyn Fn()>,
) {
    while let Some(child) = flow.first_child() {
        flow.remove(&child);
    }
    flow.set_max_children_per_line(columns);
    flow.set_min_children_per_line(columns);
    for app in apps {
        let tile = Button::new();
        tile.add_css_class("app-tile");
        tile.set_tooltip_text(Some(&format!("{} — {}", app.name, app.description)));

        let inner = ui::vbox(4);
        let img = gtk4::Image::from_icon_name(app.icon);
        img.set_pixel_size(34);
        img.set_halign(Align::Center);
        inner.append(&img);
        let name = ui::label(app.name, &["app-name"]);
        name.set_halign(Align::Center);
        name.set_xalign(0.5);
        inner.append(&name);
        let desc = ui::label(app.description, &["app-desc"]);
        desc.set_halign(Align::Center);
        desc.set_xalign(0.5);
        desc.set_max_width_chars(22);
        desc.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        inner.append(&desc);
        tile.set_child(Some(&inner));

        let command = app.command;
        let close = close.clone();
        tile.connect_clicked(move |_| {
            if !catalog::launch_command(command) {
                eprintln!("[horizon-shell] failed to launch {command}");
            }
            close();
        });
        flow.insert(&tile, -1);
    }
}

fn menu_button(label: &str, pop: &Popover, action: Rc<dyn Fn()>) -> Button {
    let b = ui::button(label, &["nav-btn"]);
    b.set_halign(Align::Fill);
    let pop = pop.clone();
    b.connect_clicked(move |_| {
        pop.popdown();
        action();
    });
    b
}

fn draw_background(cr: &gtk4::cairo::Context, w: i32, h: i32, pal: theme::Palette, effects: bool) {
    let wf = w as f64;
    let hf = h as f64;
    let grad = gtk4::cairo::LinearGradient::new(0.0, 0.0, 0.0, hf);
    grad.add_color_stop_rgb(0.0, pal.top.0, pal.top.1, pal.top.2);
    grad.add_color_stop_rgb(1.0, pal.bottom.0, pal.bottom.1, pal.bottom.2);
    let _ = cr.set_source(&grad);
    cr.rectangle(0.0, 0.0, wf, hf);
    let _ = cr.fill();

    if effects && wf > 0.0 && hf > 0.0 {
        let minwh = wf.min(hf);
        let orbs = [
            (wf * 0.24, hf * 0.30, minwh * 0.55, pal.orb_a),
            (wf * 0.78, hf * 0.72, minwh * 0.50, pal.orb_b),
        ];
        for (cx, cy, radius, color) in orbs {
            let rg = gtk4::cairo::RadialGradient::new(cx, cy, 0.0, cx, cy, radius);
            rg.add_color_stop_rgba(0.0, color.0, color.1, color.2, 0.36);
            rg.add_color_stop_rgba(1.0, color.0, color.1, color.2, 0.0);
            let _ = cr.set_source(&rg);
            cr.new_sub_path();
            cr.arc(cx, cy, radius, 0.0, std::f64::consts::TAU);
            cr.close_path();
            let _ = cr.fill();
        }
    }
}

fn refresh_notifications(container: &Box, settings: &Settings) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
    if !settings.notifications_enabled {
        container.append(&ui::wrap_label(
            "Desktop notifications are turned off in Settings → Appearance → Desktop shell and notifications.",
            &["small"],
        ));
        return;
    }
    if !dunstctl_available() {
        container.append(&ui::wrap_label(
            "No notification daemon is reachable (dunst/dunstctl not available). Notifications from applications will not be shown on the desktop.",
            &["small"],
        ));
        return;
    }
    if notifications_paused() {
        container.append(&ui::wrap_label(
            "Do Not Disturb is on. New notifications are held back until it is switched off in the Control Center.",
            &["small", "warn"],
        ));
    }
    let history = sys::run_capture("dunstctl", &["history"]).unwrap_or_default();
    let items = parse_dunst_history(&history);
    if items.is_empty() {
        container.append(&ui::wrap_label("No notifications in the history.", &["small"]));
        return;
    }
    for (title, body) in items {
        let item = ui::vbox(2);
        item.add_css_class("notif-item");
        let t = ui::wrap_label(&title, &["card-title"]);
        item.append(&t);
        if !body.trim().is_empty() {
            let mut short: String = body.chars().take(240).collect();
            if body.chars().count() > 240 {
                short.push('…');
            }
            item.append(&ui::wrap_label(&short, &["small"]));
        }
        container.append(&item);
    }
}

fn confirm_dialog(parent: &ApplicationWindow, text: &str, on_yes: impl Fn() + 'static) {
    let dialog = gtk4::MessageDialog::new(
        Some(parent),
        gtk4::DialogFlags::MODAL,
        gtk4::MessageType::Question,
        gtk4::ButtonsType::YesNo,
        text,
    );
    dialog.connect_response(move |d, resp| {
        if resp == gtk4::ResponseType::Yes {
            on_yes();
        }
        d.close();
    });
    dialog.present();
}

// ---------------------------------------------------------------------------
// Shell handle (used by the IPC dispatcher)
// ---------------------------------------------------------------------------

struct Handles {
    launcher: ApplicationWindow,
    overview: ApplicationWindow,
    search: Entry,
    control_pop: Popover,
    notif_pop: Popover,
    ctx_pop: Popover,
    refresh_notif: Rc<dyn Fn()>,
}

fn show_launcher(h: &Handles) {
    h.overview.set_visible(false);
    h.control_pop.popdown();
    h.notif_pop.popdown();
    h.ctx_pop.popdown();
    h.search.set_text("");
    h.launcher.present();
    let search = h.search.clone();
    glib::timeout_add_local_once(Duration::from_millis(80), move || {
        search.grab_focus();
    });
}

fn show_overview(h: &Handles) {
    h.launcher.set_visible(false);
    h.control_pop.popdown();
    h.notif_pop.popdown();
    h.ctx_pop.popdown();
    h.overview.present();
}

fn toggle_launcher(h: &Handles) {
    if h.launcher.is_visible() {
        h.launcher.set_visible(false);
    } else {
        show_launcher(h);
    }
}

fn toggle_overview(h: &Handles) {
    if h.overview.is_visible() {
        h.overview.set_visible(false);
    } else {
        show_overview(h);
    }
}

fn open_control_center(h: &Handles) {
    h.notif_pop.popdown();
    h.launcher.set_visible(false);
    h.overview.set_visible(false);
    h.control_pop.popup();
}

fn open_notifications(h: &Handles) {
    h.control_pop.popdown();
    h.launcher.set_visible(false);
    h.overview.set_visible(false);
    (h.refresh_notif)();
    h.notif_pop.popup();
}

fn close_overlays(h: &Handles) {
    h.launcher.set_visible(false);
    h.overview.set_visible(false);
    h.control_pop.popdown();
    h.notif_pop.popdown();
    h.ctx_pop.popdown();
}

fn handle_command(cmd: &str, h: &Handles) {
    match cmd.trim() {
        "toggle-launcher" | "launcher" => toggle_launcher(h),
        "toggle-overview" | "overview" => toggle_overview(h),
        "control-center" => open_control_center(h),
        "notifications" => open_notifications(h),
        "context-menu" => {
            h.ctx_pop.set_pointing_to(Some(&gdk::Rectangle::new(120, 120, 1, 1)));
            h.ctx_pop.popup();
        }
        "close-overlays" => close_overlays(h),
        "logout" => logout(),
        "reboot" => power("reboot"),
        "poweroff" => power("poweroff"),
        other => eprintln!("[horizon-shell] unknown command: {other}"),
    }
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut commands: Vec<String> = args.iter().filter_map(|a| arg_to_command(a)).map(String::from).collect();
    // A second invocation (or a shortcut) is forwarded to the running shell.
    if commands.is_empty() && !args.iter().any(|a| a == "--help" || a == "-h") {
        commands.push("toggle-launcher".to_string());
    }
    if !commands.is_empty() && send_command(&commands) {
        return;
    }

    let (tx, rx) = std::sync::mpsc::channel::<String>();
    spawn_listener(tx);
    let rx = Rc::new(RefCell::new(rx));
    // If this is the first instance, any commands passed on its command line are
    // applied once the UI is built (normally there are none from autostart).
    let pending: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(commands));

    let app = Application::builder()
        .application_id("org.unifiedos.Shell")
        .build();

    app.connect_activate(move |app| {
        theme::install_shell_css();
        let brand: Branding = branding::load_branding();
        let settings_now = settings::load();
        let mode_now = perf::read_current();

        // ---------------- Background window ----------------
        let bg_win = layer_window(app, Layer::Background, "unified-background");
        for e in [Edge::Top, Edge::Right, Edge::Bottom, Edge::Left] {
            bg_win.set_anchor(e, true);
        }
        bg_win.set_exclusive_zone(-1);
        bg_win.set_keyboard_mode(KeyboardMode::None);
        let bg_area = DrawingArea::new();
        bg_area.set_hexpand(true);
        bg_area.set_vexpand(true);
        let wp_path = std::path::PathBuf::from(settings_now.wallpaper.trim());
        if !settings_now.wallpaper.trim().is_empty() && wp_path.is_file() {
            // User-selected wallpaper image (from Wallpaper Studio), behind the
            // transparent bg_area used for desktop clicks and the context menu.
            let overlay = gtk4::Overlay::new();
            let pic = gtk4::Picture::new();
            pic.set_hexpand(true);
            pic.set_vexpand(true);
            pic.set_file(Some(&gtk4::gio::File::for_path(&wp_path)));
            overlay.set_child(Some(&pic));
            overlay.add_overlay(&bg_area);
            bg_win.set_child(Some(&overlay));
        } else {
            let palette = theme::palette(&settings_now.background);
            let effects = mode_now.background_effects();
            bg_area.set_draw_func(move |_area, cr, w, h| draw_background(cr, w, h, palette, effects));
            bg_win.set_child(Some(&bg_area));
        }

        // ---------------- Launcher window ----------------
        let launcher_win = layer_window(app, Layer::Overlay, "unified-launcher");
        for e in [Edge::Top, Edge::Right, Edge::Bottom, Edge::Left] {
            launcher_win.set_anchor(e, true);
        }
        launcher_win.set_exclusive_zone(-1);
        launcher_win.set_keyboard_mode(KeyboardMode::Exclusive);

        // ---------------- Overview window ----------------
        let overview_win = layer_window(app, Layer::Overlay, "unified-overview");
        for e in [Edge::Top, Edge::Right, Edge::Bottom, Edge::Left] {
            overview_win.set_anchor(e, true);
        }
        overview_win.set_exclusive_zone(-1);
        overview_win.set_keyboard_mode(KeyboardMode::Exclusive);

        let close_overlays_rc: Rc<dyn Fn()> = Rc::new({
            let l = launcher_win.clone();
            let o = overview_win.clone();
            move || {
                l.set_visible(false);
                o.set_visible(false);
            }
        });

        // Launcher content
        let launcher_search = Entry::new();
        launcher_search.add_css_class("search-entry");
        launcher_search.set_placeholder_text(Some("Search applications…"));
        launcher_search.set_hexpand(true);
        let launcher_count = ui::label("", &["small"]);
        let launcher_flow = FlowBox::new();
        launcher_flow.set_selection_mode(gtk4::SelectionMode::None);
        launcher_flow.set_homogeneous(true);
        launcher_flow.set_row_spacing(10);
        launcher_flow.set_column_spacing(10);
        launcher_flow.set_valign(Align::Start);
        launcher_flow.set_halign(Align::Fill);
        fill_app_flow(&launcher_flow, &catalog::search(""), 4, &close_overlays_rc);
        launcher_count.set_text(&format!("{} applications", catalog::APPS.len()));

        {
            let flow = launcher_flow.clone();
            let count = launcher_count.clone();
            let close = close_overlays_rc.clone();
            launcher_search.connect_changed(move |entry| {
                let q = entry.text().to_string();
                let apps = catalog::search(&q);
                fill_app_flow(&flow, &apps, 4, &close);
                if apps.is_empty() {
                    count.set_text(&format!("No application matches '{}'.", q.trim()));
                } else {
                    count.set_text(&format!(
                        "{} application(s) — press Enter to open '{}'",
                        apps.len(),
                        apps[0].name
                    ));
                }
            });
        }
        {
            let close = close_overlays_rc.clone();
            let search = launcher_search.clone();
            launcher_search.connect_activate(move |entry| {
                let apps = catalog::search(&entry.text());
                if let Some(first) = apps.first() {
                    catalog::launch_command(first.command);
                    close();
                }
            });
        }

        let launcher_header = ui::hbox(8);
        let launcher_title = ui::label(&format!("{} — Applications", brand.name), &["launcher-title"]);
        launcher_title.set_hexpand(true);
        launcher_header.append(&launcher_title);
        launcher_header.append(&ui::label("Esc to close", &["small"]));

        let launcher_scroll = gtk4::ScrolledWindow::new();
        launcher_scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
        launcher_scroll.set_min_content_height(360);
        launcher_scroll.set_hexpand(true);
        launcher_scroll.set_child(Some(&launcher_flow));

        let launcher_card = Box::new(Orientation::Vertical, 10);
        launcher_card.add_css_class("launcher");
        launcher_card.set_halign(Align::Center);
        launcher_card.set_valign(Align::Center);
        launcher_card.set_size_request(840, -1);
        launcher_card.append(&launcher_header);
        launcher_card.append(&ui::label(
            "Start typing to filter. Click a tile or press Enter to open the first match.",
            &["small"],
        ));
        launcher_card.append(&launcher_search);
        launcher_card.append(&launcher_count);
        launcher_card.append(&launcher_scroll);
        launcher_card.append(&ui::label(
            "Ctrl+Alt+Space toggles this launcher · Ctrl+Alt+O opens the overview · Esc closes",
            &["small"],
        ));

        let launcher_backdrop = Box::new(Orientation::Vertical, 0);
        launcher_backdrop.add_css_class("backdrop");
        launcher_backdrop.set_hexpand(true);
        launcher_backdrop.set_vexpand(true);
        launcher_backdrop.append(&launcher_card);
        launcher_win.set_child(Some(&launcher_backdrop));
        {
            let key = gtk4::EventControllerKey::new();
            let close = close_overlays_rc.clone();
            key.connect_key_pressed(move |_, keyval, _keycode, _state| {
                if keyval == gdk::Key::Escape {
                    close();
                    glib::Propagation::Stop
                } else {
                    glib::Propagation::Proceed
                }
            });
            launcher_win.add_controller(key);
        }
        // Clicking the dimmed backdrop outside the card closes the launcher.
        {
            let click = GestureClick::new();
            click.set_button(1);
            let win = launcher_win.clone();
            let card = launcher_card.clone();
            click.connect_pressed(move |_gesture, _n, x, y| {
                let ok = card.compute_bounds(&win);
                if let Some(rect) = ok {
                    let inside = x >= rect.x() as f64
                        && x <= (rect.x() + rect.width()) as f64
                        && y >= rect.y() as f64
                        && y <= (rect.y() + rect.height()) as f64;
                    if !inside {
                        win.set_visible(false);
                    }
                }
            });
            launcher_backdrop.add_controller(click);
        }

        // Overview content
        let overview_flow = FlowBox::new();
        overview_flow.set_selection_mode(gtk4::SelectionMode::None);
        overview_flow.set_homogeneous(true);
        overview_flow.set_row_spacing(10);
        overview_flow.set_column_spacing(10);
        overview_flow.set_valign(Align::Start);
        overview_flow.set_halign(Align::Fill);
        fill_app_flow(&overview_flow, &catalog::search(""), 5, &close_overlays_rc);

        let shortcuts = ui::card(&{
            let b = ui::vbox(4);
            b.append(&ui::label("Keyboard shortcuts", &["card-title"]));
            for (keys, action) in [
                ("Ctrl+Alt+Space", "Open / close the application launcher"),
                ("Ctrl+Alt+O", "Open / close this overview"),
                ("Ctrl+Alt+N", "Open the notification list"),
                ("Ctrl+Alt+C", "Open the control center"),
                ("Super+Return", "Open Terminal"),
                ("Super+E", "Open Files"),
                ("Super+I", "Open Settings"),
                ("Alt+Tab / Super+Tab", "Switch between windows"),
                ("Super+Left / Right / Up / Down", "Snap / maximize the active window"),
                ("Super+A", "Toggle maximize for the active window"),
                ("Super+X", "Close the active window"),
                ("Super+M", "Minimise (iconify) the active window"),
                ("Escape", "Close launcher, overview or menus"),
            ] {
                let row = ui::hbox(12);
                let k = ui::label(keys, &["mono", "accent"]);
                k.set_size_request(230, -1);
                row.append(&k);
                row.append(&ui::label(action, &["small"]));
                b.append(&row);
            }
            b
        });

        let overview_header = ui::hbox(8);
        let overview_title = ui::label(&format!("{} — Overview", brand.name), &["launcher-title"]);
        overview_title.set_hexpand(true);
        overview_header.append(&overview_title);
        overview_header.append(&ui::label("Esc to close", &["small"]));

        let overview_content = Box::new(Orientation::Vertical, 10);
        overview_content.append(&overview_header);
        overview_content.append(&ui::label("Applications", &["card-title"]));
        overview_content.append(&overview_flow);
        overview_content.append(&shortcuts);
        let overview_scroll = gtk4::ScrolledWindow::new();
        overview_scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
        overview_scroll.set_hexpand(true);
        overview_scroll.set_vexpand(true);
        overview_scroll.set_child(Some(&overview_content));

        let overview_card = Box::new(Orientation::Vertical, 10);
        overview_card.add_css_class("launcher");
        overview_card.set_halign(Align::Center);
        overview_card.set_valign(Align::Center);
        overview_card.set_size_request(880, 600);
        overview_card.append(&overview_scroll);

        let overview_backdrop = Box::new(Orientation::Vertical, 0);
        overview_backdrop.add_css_class("backdrop");
        overview_backdrop.set_hexpand(true);
        overview_backdrop.set_vexpand(true);
        overview_backdrop.append(&overview_card);
        overview_win.set_child(Some(&overview_backdrop));
        {
            let key = gtk4::EventControllerKey::new();
            let close = close_overlays_rc.clone();
            key.connect_key_pressed(move |_, keyval, _keycode, _state| {
                if keyval == gdk::Key::Escape {
                    close();
                    glib::Propagation::Stop
                } else {
                    glib::Propagation::Proceed
                }
            });
            overview_win.add_controller(key);
        }

        // ---------------- Panel window ----------------
        let panel_win = layer_window(app, Layer::Top, "unified-panel");
        panel_win.set_anchor(Edge::Top, true);
        panel_win.set_anchor(Edge::Left, true);
        panel_win.set_anchor(Edge::Right, true);
        panel_win.set_exclusive_zone(40);
        panel_win.set_keyboard_mode(KeyboardMode::None);

        let panel = Box::new(Orientation::Horizontal, 4);
        panel.add_css_class("panel");
        panel.set_size_request(-1, 40);

        let brand_btn = ui::button(&brand.name, &["panel-btn", "panel-brand"]);
        brand_btn.set_tooltip_text(Some("Open the application launcher (Ctrl+Alt+Space)"));
        let apps_btn = ui::button("Applications", &["panel-btn"]);
        apps_btn.set_tooltip_text(Some("Open the application launcher"));
        let overview_btn = ui::button("Overview", &["panel-btn"]);
        overview_btn.set_tooltip_text(Some("Show all applications and shortcuts (Ctrl+Alt+O)"));
        let files_btn = ui::button("Files", &["panel-btn"]);
        let terminal_btn = ui::button("Terminal", &["panel-btn"]);
        let spacer = Box::new(Orientation::Horizontal, 0);
        spacer.set_hexpand(true);
        let mode_label = mode_now.label();
        let mode_btn = ui::button(mode_label, &["panel-btn"]);
        mode_btn.set_tooltip_text(Some("Performance mode — open the Control Center"));
        let notif_btn = ui::button("Notifications", &["panel-btn"]);
        notif_btn.set_tooltip_text(Some("Recent notifications (Ctrl+Alt+N)"));
        let control_btn = ui::button("System", &["panel-btn"]);
        control_btn.set_tooltip_text(Some("Control Center: performance mode, power and quick actions (Ctrl+Alt+C)"));
        let clock_label = ui::label("--:--", &["clock"]);
        clock_label.set_margin_start(8);
        clock_label.set_margin_end(8);

        panel.append(&brand_btn);
        panel.append(&apps_btn);
        panel.append(&overview_btn);
        panel.append(&files_btn);
        panel.append(&terminal_btn);
        panel.append(&spacer);
        panel.append(&mode_btn);
        panel.append(&notif_btn);
        panel.append(&control_btn);
        panel.append(&clock_label);
        panel_win.set_child(Some(&panel));

        // Launcher / overview buttons
        brand_btn.connect_clicked({
            let l = launcher_win.clone();
            let o = overview_win.clone();
            let s = launcher_search.clone();
            move |_| {
                s.set_text("");
                o.set_visible(false);
                l.present();
                let s2 = s.clone();
                glib::timeout_add_local_once(Duration::from_millis(80), move || {
                    s2.grab_focus();
                });
            }
        });
        apps_btn.connect_clicked({
            let l = launcher_win.clone();
            let o = overview_win.clone();
            let s = launcher_search.clone();
            move |_| {
                s.set_text("");
                o.set_visible(false);
                l.present();
                let s2 = s.clone();
                glib::timeout_add_local_once(Duration::from_millis(80), move || {
                    s2.grab_focus();
                });
            }
        });
        overview_btn.connect_clicked({
            let l = launcher_win.clone();
            let o = overview_win.clone();
            move |_| {
                l.set_visible(false);
                o.present();
            }
        });
        files_btn.connect_clicked(|_| {
            catalog::launch_command("/usr/bin/horizon-files");
        });
        terminal_btn.connect_clicked(|_| {
            catalog::launch_command("/usr/bin/horizon-terminal");
        });

        // ---------------- Control center popover ----------------
        let control_pop = Popover::new();
        control_pop.set_parent(&control_btn);
        control_pop.set_has_arrow(true);
        let control_box = ui::vbox(8);
        control_box.set_size_request(300, -1);
        control_box.set_margin_top(4);
        control_box.set_margin_bottom(4);
        control_box.set_margin_start(4);
        control_box.set_margin_end(4);
        control_box.append(&ui::label("Control Center", &["menu-title"]));
        control_box.append(&ui::label(
            &format!("Performance mode: {} ({})", mode_now.label(), mode_now.id()),
            &["small"],
        ));
        let mem = sys::meminfo();
        control_box.append(&ui::label(
            &format!(
                "Memory: {} available of {} · uptime {}",
                ui::human_kib(mem.available_kb),
                ui::human_kib(mem.total_kb),
                ui::human_duration(sys::uptime_secs())
            ),
            &["small"],
        ));
        if let Some(b) = sys::batteries().first() {
            control_box.append(&ui::label(&format!("Battery ({}): {}% ({})", b.name, b.capacity, b.status), &["small"]));
        }
        let dnd = gtk4::CheckButton::with_label("Do Not Disturb (pause notifications)");
        let dunst_ok = dunstctl_available();
        if dunst_ok {
            dnd.set_active(notifications_paused());
            dnd.connect_toggled(|c| set_notifications_paused(c.is_active()));
        } else {
            dnd.set_sensitive(false);
            dnd.set_tooltip_text(Some("dunstctl is not available on this system"));
        }
        control_box.append(&dnd);
        control_box.append(&ui::label("Performance mode changes are applied in Settings (requires authentication).", &["small"]));

        let quick_row = ui::hbox(6);
        let settings_btn = ui::flat_button("Settings");
        let diag_btn = ui::flat_button("Diagnostics");
        let about_btn = ui::flat_button("System Info");
        quick_row.append(&settings_btn);
        quick_row.append(&diag_btn);
        quick_row.append(&about_btn);
        control_box.append(&quick_row);

        let power_row = ui::hbox(6);
        let logout_btn = ui::flat_button("Log Out");
        let reboot_btn = ui::flat_button("Restart");
        let poweroff_btn = ui::danger_button("Power Off");
        power_row.append(&logout_btn);
        power_row.append(&reboot_btn);
        power_row.append(&poweroff_btn);
        control_box.append(&power_row);
        control_box.append(&ui::label(
            &format!("{} — {} — {}", brand.version_line(), sys::hostname(), sys::firmware_mode()),
            &["small"],
        ));
        control_pop.set_child(Some(&control_box));

        {
            let pop = control_pop.clone();
            settings_btn.connect_clicked(move |_| {
                pop.popdown();
                catalog::launch_command("/usr/bin/horizon-settings");
            });
        }
        {
            let pop = control_pop.clone();
            diag_btn.connect_clicked(move |_| {
                pop.popdown();
                catalog::launch_command("/usr/bin/horizon-diagnostics");
            });
        }
        {
            let pop = control_pop.clone();
            about_btn.connect_clicked(move |_| {
                pop.popdown();
                catalog::launch_command("/usr/bin/horizon-sysinfo");
            });
        }
        {
            let pop = control_pop.clone();
            logout_btn.connect_clicked(move |_| {
                pop.popdown();
                logout();
            });
        }
        {
            let pop = control_pop.clone();
            let parent = panel_win.clone();
            reboot_btn.connect_clicked(move |_| {
                pop.popdown();
                confirm_dialog(
                    &parent,
                    "Restart the computer now?\n\nUnsaved work in open applications will be lost.",
                    || power("reboot"),
                );
            });
        }
        {
            let pop = control_pop.clone();
            let parent = panel_win.clone();
            poweroff_btn.connect_clicked(move |_| {
                pop.popdown();
                confirm_dialog(
                    &parent,
                    "Power off the computer now?\n\nUnsaved work in open applications will be lost.",
                    || power("poweroff"),
                );
            });
        }

        // ---------------- Notifications popover ----------------
        let notif_pop = Popover::new();
        notif_pop.set_parent(&notif_btn);
        notif_pop.set_has_arrow(true);
        let notif_outer = ui::vbox(8);
        notif_outer.set_size_request(330, -1);
        notif_outer.set_margin_top(4);
        notif_outer.set_margin_bottom(4);
        notif_outer.set_margin_start(4);
        notif_outer.set_margin_end(4);
        notif_outer.append(&ui::label("Notifications", &["menu-title"]));
        let notif_list = ui::vbox(6);
        notif_outer.append(&notif_list);
        let notif_buttons = ui::hbox(6);
        let clear_btn = ui::flat_button("Clear");
        let close_all_btn = ui::flat_button("Dismiss popups");
        notif_buttons.append(&clear_btn);
        notif_buttons.append(&close_all_btn);
        notif_outer.append(&notif_buttons);
        notif_pop.set_child(Some(&notif_outer));

        let notif_settings = settings_now.clone();
        let refresh_notif: Rc<dyn Fn()> = Rc::new({
            let list = notif_list.clone();
            let s = notif_settings.clone();
            move || refresh_notifications(&list, &s)
        });
        refresh_notif();
        {
            let refresh = refresh_notif.clone();
            clear_btn.connect_clicked(move |_| {
                clear_notifications();
                refresh();
            });
        }
        close_all_btn.connect_clicked(|_| clear_notifications());

        // ---------------- Desktop context menu ----------------
        let ctx_pop = Popover::new();
        ctx_pop.set_parent(&bg_area);
        ctx_pop.set_has_arrow(false);
        let ctx_box = ui::vbox(4);
        ctx_box.set_size_request(240, -1);
        ctx_box.set_margin_top(6);
        ctx_box.set_margin_bottom(6);
        ctx_box.set_margin_start(6);
        ctx_box.set_margin_end(6);
        ctx_box.append(&ui::label("Desktop", &["menu-title"]));

        {
            let l = launcher_win.clone();
            let o = overview_win.clone();
            let s = launcher_search.clone();
            ctx_box.append(&menu_button(
                "Show Applications",
                &ctx_pop,
                Rc::new(move || {
                    s.set_text("");
                    o.set_visible(false);
                    l.present();
                    let s2 = s.clone();
                    glib::timeout_add_local_once(Duration::from_millis(80), move || {
                        s2.grab_focus();
                    });
                }),
            ));
        }
        {
            let l = launcher_win.clone();
            let o = overview_win.clone();
            ctx_box.append(&menu_button(
                "Overview",
                &ctx_pop,
                Rc::new(move || {
                    l.set_visible(false);
                    o.present();
                }),
            ));
        }
        ctx_box.append(&menu_button(
            "Open Terminal",
            &ctx_pop,
            Rc::new(|| {
                catalog::launch_command("/usr/bin/horizon-terminal");
            }),
        ));
        ctx_box.append(&menu_button(
            "Open Files",
            &ctx_pop,
            Rc::new(|| {
                catalog::launch_command("/usr/bin/horizon-files");
            }),
        ));
        ctx_box.append(&menu_button(
            "Control Center",
            &ctx_pop,
            Rc::new({
                let pop = control_pop.clone();
                move || {
                    pop.popup();
                }
            }),
        ));
        ctx_box.append(&menu_button(
            "Change Background…",
            &ctx_pop,
            Rc::new(|| {
                catalog::launch_command("/usr/bin/horizon-settings");
            }),
        ));
        ctx_box.append(&menu_button(
            "System Information",
            &ctx_pop,
            Rc::new(|| {
                catalog::launch_command("/usr/bin/horizon-sysinfo");
            }),
        ));
        ctx_pop.set_child(Some(&ctx_box));

        {
            let click = GestureClick::new();
            click.set_button(3);
            let pop = ctx_pop.clone();
            click.connect_pressed(move |_gesture, _n, x, y| {
                pop.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
                pop.popup();
            });
            bg_area.add_controller(click);
        }

        // ---------------- Dock window ----------------
        if settings_now.dock_enabled {
            let dock_win = layer_window(app, Layer::Top, "unified-dock");
            dock_win.set_anchor(Edge::Bottom, true);
            dock_win.set_margin(Edge::Bottom, 10);
            dock_win.set_exclusive_zone(0);
            dock_win.set_keyboard_mode(KeyboardMode::None);
            let dock = Box::new(Orientation::Horizontal, 4);
            dock.add_css_class("dock");
            for app in catalog::dock_apps() {
                let b = Button::new();
                b.add_css_class("dock-btn");
                b.set_tooltip_text(Some(&format!("{} — {}", app.name, app.description)));
                let inner = ui::vbox(2);
                let img = gtk4::Image::from_icon_name(app.icon);
                img.set_pixel_size(26);
                img.set_halign(Align::Center);
                inner.append(&img);
                let l = ui::label(app.name, &["dock-label"]);
                l.set_halign(Align::Center);
                l.set_xalign(0.5);
                l.set_max_width_chars(9);
                l.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                inner.append(&l);
                b.set_child(Some(&inner));
                let cmd = app.command;
                b.connect_clicked(move |_| {
                    catalog::launch_command(cmd);
                });
                dock.append(&b);
            }
            dock_win.set_child(Some(&dock));
            dock_win.present();
        }

        // ---------------- Popover triggers ----------------
        notif_btn.connect_clicked({
            let pop = notif_pop.clone();
            let refresh = refresh_notif.clone();
            let control = control_pop.clone();
            move |_| {
                control.popdown();
                if pop.is_visible() {
                    pop.popdown();
                } else {
                    refresh();
                    pop.popup();
                }
            }
        });
        control_btn.connect_clicked({
            let pop = control_pop.clone();
            let notif = notif_pop.clone();
            move |_| {
                notif.popdown();
                if pop.is_visible() {
                    pop.popdown();
                } else {
                    pop.popup();
                }
            }
        });
        mode_btn.connect_clicked({
            let pop = control_pop.clone();
            let notif = notif_pop.clone();
            move |_| {
                notif.popdown();
                if pop.is_visible() {
                    pop.popdown();
                } else {
                    pop.popup();
                }
            }
        });

        // ---------------- Clock ----------------
        let show_seconds = settings_now.show_clock_seconds && mode_now.shell_refresh_secs() <= 1;
        let interval = if show_seconds {
            1
        } else {
            mode_now.shell_refresh_secs().max(1)
        };
        clock_label.set_text(&clock_text(show_seconds));
        clock_label.set_tooltip_text(Some(&clock_tooltip()));
        {
            let clock = clock_label.clone();
            glib::timeout_add_seconds_local(interval, move || {
                let text = clock_text(show_seconds);
                if clock.text() != text {
                    clock.set_text(&text);
                }
                glib::ControlFlow::Continue
            });
        }

        // ---------------- Present windows ----------------
        bg_win.present();
        panel_win.present();
        launcher_win.set_visible(false);
        overview_win.set_visible(false);
        let _ = close_overlays_rc;

        // ---------------- IPC dispatch ----------------
        let handles = Handles {
            launcher: launcher_win.clone(),
            overview: overview_win.clone(),
            search: launcher_search.clone(),
            control_pop,
            notif_pop,
            ctx_pop,
            refresh_notif,
        };
        let handles_cell: Rc<RefCell<Option<Handles>>> = Rc::new(RefCell::new(Some(handles)));
        let pending = pending.clone();
        let rx = rx.clone();
        glib::timeout_add_local(Duration::from_millis(120), move || {
            if let Some(h) = handles_cell.borrow().as_ref() {
                let pending_now: Vec<String> = {
                    let mut p = pending.borrow_mut();
                    p.drain(..).collect()
                };
                for cmd in pending_now {
                    handle_command(&cmd, h);
                }
                loop {
                    let next = rx.borrow().try_recv();
                    match next {
                        Ok(cmd) => handle_command(&cmd, h),
                        Err(_) => break,
                    }
                }
            }
            glib::ControlFlow::Continue
        });
    });

    horizon_desktop::run_app(&app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dunst_history_fixture() {
        let json = r#"{
          "type": "a(susssssss)",
          "data": [[
            {"timestamp": {"type":"u","data":1700000000},
             "appname": {"type":"s","data":"notify-send"},
             "summary": {"type":"s","data":"Backup finished"},
             "body": {"type":"s","data":"All files were copied"}},
            {"timestamp": {"type":"u","data":1700000001},
             "appname": {"type":"s","data":""},
             "summary": {"type":"s","data":"Just a title"},
             "body": {"type":"s","data":""}}
          ]]
        }"#;
        let items = parse_dunst_history(json);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].0, "notify-send: Backup finished");
        assert_eq!(items[0].1, "All files were copied");
        assert_eq!(items[1].0, "Just a title");
        assert_eq!(items[1].1, "");
    }

    #[test]
    fn history_parser_is_tolerant() {
        assert!(parse_dunst_history("not json").is_empty());
        assert!(parse_dunst_history("{}").is_empty());
        assert!(parse_dunst_history("[]").is_empty());
    }

    #[test]
    fn clock_text_has_expected_shape() {
        let t = clock_text(false);
        assert_eq!(t.len(), 5);
        assert!(t.contains(':'));
        let with_secs = clock_text(true);
        assert_eq!(with_secs.len(), 8);
    }

    #[test]
    fn command_arguments_map_to_known_commands() {
        assert_eq!(arg_to_command("--toggle-launcher"), Some("toggle-launcher"));
        assert_eq!(arg_to_command("--toggle-overview"), Some("toggle-overview"));
        assert_eq!(arg_to_command("--notifications"), Some("notifications"));
        assert_eq!(arg_to_command("--bogus"), None);
    }
}
