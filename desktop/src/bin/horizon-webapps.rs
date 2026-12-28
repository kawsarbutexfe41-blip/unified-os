//! Gleam Web Apps — turn a website into a standalone launcher that opens in its own
//! Firefox ESR profile window (no Electron, 0 MB idle).

use gtk4::prelude::*;
use gtk4::{Application, Box, Entry, ListBox, Orientation};
use horizon_desktop::extras;
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::cell::RefCell;
use std::rc::Rc;

fn apps_dir() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    std::path::PathBuf::from(home).join(".local").join("share").join("applications")
}

fn profile_root() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    std::path::PathBuf::from(home).join(".local").join("share").join("unifiedos").join("webapps")
}

/// Create the desktop entry and profile folder. Returns the desktop file path.
fn create_webapp(name: &str, url: &str) -> Result<std::path::PathBuf, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Enter a name for the web app.".to_string());
    }
    let url = extras::normalize_url(url).ok_or_else(|| "Enter a valid http:// or https:// URL.".to_string())?;
    let slug = extras::slugify(name);
    let dir = apps_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
    let profile = profile_root().join(&slug);
    std::fs::create_dir_all(&profile).map_err(|e| format!("create {}: {e}", profile.display()))?;
    let exec = format!(
        "firefox-esr --profile {} --no-remote {}",
        profile.display(),
        url
    );
    let desktop_id = format!("unified-webapp-{slug}.desktop");
    let path = dir.join(&desktop_id);
    let body = format!(
        "[Desktop Entry]\nType=Application\nName={name}\nComment={url}\nExec={exec}\nIcon=firefox-esr\nTerminal=false\nCategories=Network;WebBrowser;\nStartupNotify=true\n"
    );
    std::fs::write(&path, body).map_err(|e| format!("write {}: {e}", path.display()))?;
    let _ = std::process::Command::new("update-desktop-database").arg(&dir).output();
    Ok(path)
}

fn list_webapps() -> Vec<(String, std::path::PathBuf)> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(apps_dir()) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("unified-webapp-") && name.ends_with(".desktop") {
                out.push((name, e.path()));
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn webapp_name(path: &std::path::Path) -> String {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| {
            t.lines()
                .find_map(|l| l.strip_prefix("Name=").map(|s| s.to_string()))
        })
        .unwrap_or_else(|| path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default())
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.WebApps")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let window = ui::app_window(app, "Web Apps — UNIFIED OS", 720, 560);

        let name_entry = Entry::new();
        name_entry.add_css_class("entry-field");
        name_entry.set_placeholder_text(Some("Name (for example ChatGPT)"));
        name_entry.set_hexpand(true);
        let url_entry = Entry::new();
        url_entry.add_css_class("entry-field");
        url_entry.set_placeholder_text(Some("https://chatgpt.com"));
        url_entry.set_hexpand(true);

        let create_btn = ui::primary_button("Create web app");
        let list = ListBox::new();
        list.set_selection_mode(gtk4::SelectionMode::Single);
        let scroller = gtk4::ScrolledWindow::new();
        scroller.set_hexpand(true);
        scroller.set_vexpand(true);
        scroller.set_child(Some(&list));

        let entries: Rc<RefCell<Vec<(String, std::path::PathBuf)>>> = Rc::new(RefCell::new(Vec::new()));

        let refresh: Rc<dyn Fn()> = Rc::new({
            let list = list.clone();
            let entries = entries.clone();
            move || {
                while let Some(child) = list.first_child() {
                    list.remove(&child);
                }
                let apps = list_webapps();
                for (_, path) in &apps {
                    let row_box = ui::hbox(10);
                    row_box.set_margin_top(6);
                    row_box.set_margin_bottom(6);
                    row_box.set_margin_start(10);
                    row_box.set_margin_end(10);
                    row_box.append(&ui::label(&webapp_name(path), &["h2"]));
                    let row = gtk4::ListBoxRow::new();
                    row.set_child(Some(&row_box));
                    list.append(&row);
                }
                *entries.borrow_mut() = apps;
            }
        });

        let (bar, status) = ui::statusbar("Launchers appear in the launcher and on the Desktop. Launch = open in its own Firefox window.");

        let launch_selected = {
            let list = list.clone();
            let entries = entries.clone();
            let status = status.clone();
            Rc::new(move |idx: i32| {
                let path = entries.borrow().get(idx.max(0) as usize).map(|e| e.1.clone());
                match path {
                    Some(p) => {
                        let _ = std::process::Command::new("gtk-launch")
                            .arg(p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default())
                            .spawn();
                        status.set_text(&format!("Launched {}.", webapp_name(&p)));
                    }
                    None => status.set_text("Select a web app first."),
                }
            })
        };

        create_btn.connect_clicked({
            let name_entry = name_entry.clone();
            let url_entry = url_entry.clone();
            let refresh = refresh.clone();
            let status = status.clone();
            move |_| {
                match create_webapp(&name_entry.text(), &url_entry.text()) {
                    Ok(path) => {
                        status.set_text(&format!("Created {}.", path.display()));
                        name_entry.set_text("");
                        url_entry.set_text("");
                        (*refresh)();
                    }
                    Err(e) => status.set_text(&e),
                }
            }
        });
        list.connect_row_activated({
            let launch_selected = launch_selected.clone();
            move |_, row| (*launch_selected)(row.index())
        });
        let launch_btn = ui::flat_button("Launch selected");
        launch_btn.connect_clicked({
            let list = list.clone();
            let launch_selected = launch_selected.clone();
            move |_| {
                let idx = list.selected_row().map(|r| r.index()).unwrap_or(-1);
                (*launch_selected)(idx);
            }
        });
        let delete_btn = ui::flat_button("Delete selected");
        delete_btn.connect_clicked({
            let list = list.clone();
            let entries = entries.clone();
            let refresh = refresh.clone();
            let status = status.clone();
            move |_| {
                let idx = list.selected_row().map(|r| r.index()).unwrap_or(-1);
                if idx >= 0 {
                    if let Some((_, path)) = entries.borrow().get(idx as usize).cloned() {
                        let _ = std::fs::remove_file(&path);
                        status.set_text(&format!("Removed {}.", path.display()));
                        (*refresh)();
                    }
                }
            }
        });
        let refresh_btn = ui::flat_button("Refresh");
        refresh_btn.connect_clicked({
            let refresh = refresh.clone();
            move |_| (*refresh)()
        });

        (*refresh)();

        let form = ui::vbox(8);
        form.set_margin_top(12);
        form.set_margin_bottom(8);
        form.set_margin_start(14);
        form.set_margin_end(14);
        form.append(&ui::h1("Gleam Web Apps"));
        form.append(&ui::wrap_label("Create a standalone Dock/launcher shortcut for any website. Uses Firefox ESR profiles — no Chromium and no background daemon.", &["small"]));
        form.append(&name_entry);
        form.append(&url_entry);
        let row = ui::hbox(8);
        row.append(&create_btn);
        row.append(&refresh_btn);
        row.append(&launch_btn);
        row.append(&delete_btn);
        form.append(&row);
        form.append(&ui::h2("Your web apps"));

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&form);
        root.append(&scroller);
        root.append(&bar);
        window.set_child(Some(&root));
        window.present();
    });

    horizon_desktop::run_app(&app);
}
