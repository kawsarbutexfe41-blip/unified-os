//! Clipboard History (Win+V) — reads the Wayland clipboard history written by
//! /usr/libexec/unified-clip-save.sh and copies a selected entry back.

use gtk4::prelude::*;
use gtk4::{Application, Box, ListBox, Orientation};
use horizon_desktop::extras;
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::cell::RefCell;
use std::rc::Rc;

fn history_file() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    std::path::PathBuf::from(home).join(".cache").join("unifiedos").join("clipboard.log")
}

fn load_history() -> Vec<String> {
    let text = std::fs::read_to_string(history_file()).unwrap_or_default();
    extras::parse_clip_history(&text)
}

fn copy_to_clipboard(text: &str) -> bool {
    use std::io::Write;
    let child = std::process::Command::new("wl-copy")
        .stdin(std::process::Stdio::piped())
        .spawn();
    match child {
        Ok(mut c) => {
            if let Some(mut stdin) = c.stdin.take() {
                if stdin.write_all(text.as_bytes()).is_err() {
                    return false;
                }
            }
            c.wait().map(|s| s.success()).unwrap_or(false)
        }
        Err(_) => false,
    }
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.Clipboard")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let window = ui::app_window(app, "Clipboard History — UNIFIED OS", 720, 560);

        let list = ListBox::new();
        list.set_selection_mode(gtk4::SelectionMode::Single);
        let scroller = gtk4::ScrolledWindow::new();
        scroller.set_hexpand(true);
        scroller.set_vexpand(true);
        scroller.set_child(Some(&list));

        let items: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));

        let refresh: Rc<dyn Fn()> = Rc::new({
            let list = list.clone();
            let items = items.clone();
            move || {
                while let Some(child) = list.first_child() {
                    list.remove(&child);
                }
                let hist = load_history();
                for entry in &hist {
                    let l = ui::wrap_label(entry, &["mono"]);
                    l.set_margin_top(6);
                    l.set_margin_bottom(6);
                    l.set_margin_start(10);
                    l.set_margin_end(10);
                    let row = gtk4::ListBoxRow::new();
                    row.set_child(Some(&l));
                    list.append(&row);
                }
                *items.borrow_mut() = hist;
            }
        });
        (*refresh)();

        let (bar, status) = ui::statusbar("Select an entry and press Copy (or double-click). History keeps the last 50 items.");

        let copy_selected = {
            let list = list.clone();
            let items = items.clone();
            let status = status.clone();
            Rc::new(move |idx: i32| {
                let text = items.borrow().get(idx.max(0) as usize).cloned();
                match text {
                    Some(t) => {
                        if copy_to_clipboard(&t) {
                            status.set_text(&format!("Copied {} characters to the clipboard.", t.chars().count()));
                        } else {
                            status.set_text("Could not copy (wl-copy unavailable).");
                        }
                    }
                    None => status.set_text("Select an entry first."),
                }
            })
        };

        let copy_btn = ui::primary_button("Copy selected");
        copy_btn.connect_clicked({
            let list = list.clone();
            let copy_selected = copy_selected.clone();
            move |_| {
                let idx = list.selected_row().map(|r| r.index()).unwrap_or(-1);
                (*copy_selected)(idx);
            }
        });
        list.connect_row_activated({
            let copy_selected = copy_selected.clone();
            move |_, row| (*copy_selected)(row.index())
        });
        let clear_btn = ui::flat_button("Clear history");
        clear_btn.connect_clicked({
            let refresh = refresh.clone();
            let status = status.clone();
            move |_| {
                let _ = std::fs::remove_file(history_file());
                (*refresh)();
                status.set_text("Clipboard history cleared.");
            }
        });
        let refresh_btn = ui::flat_button("Refresh");
        refresh_btn.connect_clicked({
            let refresh = refresh.clone();
            let status = status.clone();
            move |_| {
                (*refresh)();
                status.set_text("History refreshed.");
            }
        });

        let toolbar = ui::hbox(8);
        toolbar.set_margin_top(12);
        toolbar.set_margin_bottom(8);
        toolbar.set_margin_start(14);
        toolbar.set_margin_end(14);
        let title = ui::label("Clipboard History", &["h1"]);
        title.set_hexpand(true);
        toolbar.append(&title);
        toolbar.append(&refresh_btn);
        toolbar.append(&copy_btn);
        toolbar.append(&clear_btn);

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&toolbar);
        root.append(&scroller);
        root.append(&bar);
        window.set_child(Some(&root));
        window.present();
    });

    horizon_desktop::run_app(&app);
}
