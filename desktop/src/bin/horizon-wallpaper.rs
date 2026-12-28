//! Gleam Wallpaper Studio — pick a gradient palette or a bundled/custom image.
//! Static images only on low-RAM systems; no video daemon and 0 MB idle.

use gtk4::prelude::*;
use gtk4::{Application, Box, ListBox, Orientation};
use horizon_desktop::settings;
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::cell::RefCell;
use std::rc::Rc;

fn bundled_dir() -> std::path::PathBuf {
    std::path::PathBuf::from("/usr/share/backgrounds/unifiedos")
}

fn list_wallpapers() -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for dir in [bundled_dir(), std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("Pictures")] {
        let rd = match std::fs::read_dir(&dir) {
            Ok(rd) => rd,
            Err(_) => continue,
        };
        for e in rd.flatten() {
            let p = e.path();
            let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
            if p.is_file() && matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp" | "svg") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.Wallpaper")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let window = ui::app_window(app, "Wallpaper Studio — UNIFIED OS", 860, 650);

        let current: Rc<RefCell<settings::Settings>> = Rc::new(RefCell::new(settings::load()));
        let (bar, status) = ui::statusbar("Choose a gradient or a static image. Changes apply after the next sign-in.");

        let palettes = ListBox::new();
        palettes.set_selection_mode(gtk4::SelectionMode::Single);
        for p in theme::PALETTES {
            let row_box = ui::hbox(10);
            row_box.set_margin_top(6);
            row_box.set_margin_bottom(6);
            row_box.set_margin_start(10);
            row_box.set_margin_end(10);
            row_box.append(&ui::label(p.label, &["h2"]));
            row_box.append(&ui::label(p.id, &["small"]));
            let row = gtk4::ListBoxRow::new();
            row.set_child(Some(&row_box));
            palettes.append(&row);
        }

        let walls = ListBox::new();
        walls.set_selection_mode(gtk4::SelectionMode::Single);
        let wall_paths: Rc<RefCell<Vec<std::path::PathBuf>>> = Rc::new(RefCell::new(Vec::new()));
        {
            let paths = list_wallpapers();
            for p in &paths {
                let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                let row = gtk4::ListBoxRow::new();
                let l = ui::wrap_label(&name, &[]);
                l.set_margin_top(4);
                l.set_margin_bottom(4);
                l.set_margin_start(8);
                l.set_margin_end(8);
                row.set_child(Some(&l));
                walls.append(&row);
            }
            *wall_paths.borrow_mut() = paths;
        }

        let save_btn = ui::primary_button("Save and apply at next sign-in");
        save_btn.connect_clicked({
            let current = current.clone();
            let status = status.clone();
            move |_| match settings::save(&current.borrow()) {
                Ok(()) => status.set_text("Wallpaper saved. Log out and sign in again to see it."),
                Err(e) => status.set_text(&format!("Could not save: {e}")),
            }
        });
        let reset_btn = ui::flat_button("Use gradient palette");
        reset_btn.connect_clicked({
            let current = current.clone();
            let status = status.clone();
            move |_| {
                current.borrow_mut().wallpaper.clear();
                match settings::save(&current.borrow()) {
                    Ok(()) => status.set_text("Gradient palette selected. Log out and sign in again."),
                    Err(e) => status.set_text(&format!("Could not save: {e}")),
                }
            }
        });

        palettes.connect_row_selected({
            let current = current.clone();
            move |_, row| {
                if let Some(r) = row {
                    let idx = r.index();
                    if idx >= 0 {
                        if let Some(p) = theme::PALETTES.get(idx as usize) {
                            current.borrow_mut().background = p.id.to_string();
                            current.borrow_mut().wallpaper.clear();
                        }
                    }
                }
            }
        });
        walls.connect_row_selected({
            let current = current.clone();
            let wall_paths = wall_paths.clone();
            move |_, row| {
                if let Some(r) = row {
                    let idx = r.index();
                    if idx >= 0 {
                        if let Some(p) = wall_paths.borrow().get(idx as usize) {
                            current.borrow_mut().wallpaper = p.display().to_string();
                        }
                    }
                }
            }
        });
        let palettes_scroll = gtk4::ScrolledWindow::new();
        palettes_scroll.set_hexpand(true);
        palettes_scroll.set_vexpand(true);
        palettes_scroll.set_child(Some(&palettes));
        let walls_scroll = gtk4::ScrolledWindow::new();
        walls_scroll.set_hexpand(true);
        walls_scroll.set_vexpand(true);
        walls_scroll.set_child(Some(&walls));

        let cols = ui::hbox(12);
        cols.set_hexpand(true);
        cols.set_vexpand(true);
        cols.set_margin_top(12);
        cols.set_margin_bottom(10);
        cols.set_margin_start(14);
        cols.set_margin_end(14);
        let left = ui::vbox(6);
        left.set_hexpand(true);
        left.append(&ui::h2("Gradient palettes"));
        left.append(&palettes_scroll);
        let right = ui::vbox(6);
        right.set_hexpand(true);
        right.append(&ui::h2("Static wallpapers (4K image supported)"));
        right.append(&walls_scroll);
        cols.append(&left);
        cols.append(&right);

        let header = ui::vbox(6);
        header.set_margin_top(12);
        header.set_margin_start(14);
        header.set_margin_end(14);
        header.append(&ui::h1("Wallpaper Studio"));
        header.append(&ui::wrap_label("GleamOS-style wallpapers without the RAM cost: static images and gradients only on 2 GB systems. Live video wallpapers are intentionally not included to keep idle memory low.", &["small"]));
        let actions = ui::hbox(8);
        actions.append(&save_btn);
        actions.append(&reset_btn);
        header.append(&actions);

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&header);
        root.append(&cols);
        root.append(&bar);

        window.set_child(Some(&root));
        window.present();
    });

    horizon_desktop::run_app(&app);
}
