//! Gleam Spotlight — on-demand search over applications, a built-in calculator
//! and direct command launch. It only runs while its window is open (0 MB idle).

use gtk4::prelude::*;
use gtk4::{Application, Box, Entry, ListBox, Orientation};
use horizon_desktop::catalog;
use horizon_desktop::extras;
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::cell::RefCell;
use std::rc::Rc;

struct Item {
    label: String,
    detail: String,
    command: Option<String>,
}

fn build_items(query: &str) -> Vec<Item> {
    let q = query.trim();
    let mut items: Vec<Item> = Vec::new();
    if q.is_empty() {
        for app in catalog::APPS {
            items.push(Item {
                label: app.name.to_string(),
                detail: app.description.to_string(),
                command: Some(app.command.to_string()),
            });
        }
        return items;
    }
    if extras::looks_like_calc(q) {
        if let Some(result) = extras::eval_calc(q) {
            items.push(Item {
                label: format!("= {result}"),
                detail: "Calculator result — Enter copies it to the clipboard".to_string(),
                command: Some(format!("__copy__{result}")),
            });
        }
    }
    for app in catalog::search(q) {
        items.push(Item {
            label: app.name.to_string(),
            detail: format!("{} — {}", app.category, app.description),
            command: Some(app.command.to_string()),
        });
    }
    // Search the user's home and common application folders for matching files.
    let needle = q.to_lowercase();
    let mut roots: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(home) = std::env::var("HOME") {
        roots.push(std::path::PathBuf::from(&home).join("Desktop"));
        roots.push(std::path::PathBuf::from(&home).join("Documents"));
        roots.push(std::path::PathBuf::from(&home).join("Downloads"));
    }
    let mut files_found = 0usize;
    for root in roots {
        if files_found >= 8 {
            break;
        }
        let rd = match std::fs::read_dir(&root) {
            Ok(rd) => rd,
            Err(_) => continue,
        };
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.to_lowercase().contains(&needle) {
                let path = entry.path();
                items.push(Item {
                    label: name,
                    detail: format!("File — {}", path.display()),
                    command: Some(format!("/usr/bin/horizon-file-handler '{}'", path.display())),
                });
                files_found += 1;
                if files_found >= 8 {
                    break;
                }
            }
        }
    }
    items.push(Item {
        label: format!("Run command: {q}"),
        detail: "Open a terminal command in the built-in Terminal".to_string(),
        command: Some(format!("/usr/bin/horizon-terminal")),
    });
    items
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.Spotlight")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let window = ui::app_window(app, "Gleam Spotlight — UNIFIED OS", 680, 520);

        let entry = Entry::new();
        entry.add_css_class("search-entry");
        entry.set_placeholder_text(Some("Search apps, files, or type 2+2*3…"));
        entry.set_hexpand(true);

        let list = ListBox::new();
        list.set_selection_mode(gtk4::SelectionMode::Single);
        list.add_css_class("card");
        let scroller = gtk4::ScrolledWindow::new();
        scroller.set_hexpand(true);
        scroller.set_vexpand(true);
        scroller.set_child(Some(&list));

        let (bar, status) = ui::statusbar("Enter opens the first result. Esc closes.");

        let items: Rc<RefCell<Vec<Item>>> = Rc::new(RefCell::new(Vec::new()));

        let refresh = {
            let list = list.clone();
            let items = items.clone();
            let status = status.clone();
            Rc::new(move |query: &str| {
                while let Some(child) = list.first_child() {
                    list.remove(&child);
                }
                let found = build_items(query);
                for it in &found {
                    let row_box = ui::vbox(2);
                    row_box.set_margin_top(6);
                    row_box.set_margin_bottom(6);
                    row_box.set_margin_start(10);
                    row_box.set_margin_end(10);
                    row_box.append(&ui::label(&it.label, &["h2"]));
                    row_box.append(&ui::label(&it.detail, &["small"]));
                    let row = gtk4::ListBoxRow::new();
                    row.set_child(Some(&row_box));
                    list.append(&row);
                }
                let n = found.len();
                *items.borrow_mut() = found;
                if query.trim().is_empty() {
                    status.set_text(&format!("{n} application(s). Type to filter."));
                } else {
                    status.set_text(&format!("{n} result(s). Enter opens the first."));
                }
            })
        };

        let launch = {
            let items = items.clone();
            let status = status.clone();
            Rc::new(move |index: i32| {
                let cmd = items
                    .borrow()
                    .get(index.max(0) as usize)
                    .and_then(|i| i.command.clone());
                if let Some(cmd) = cmd {
                    if let Some(text) = cmd.strip_prefix("__copy__") {
                        let mut child = std::process::Command::new("wl-copy")
                            .stdin(std::process::Stdio::piped())
                            .spawn();
                        if let Ok(ref mut c) = child {
                            use std::io::Write;
                            if let Some(mut stdin) = c.stdin.take() {
                                let _ = stdin.write_all(text.as_bytes());
                            }
                            let _ = c.wait();
                        }
                        status.set_text(&format!("Copied {text} to the clipboard."));
                    } else {
                        catalog::launch_command(&cmd);
                    }
                }
            })
        };

        entry.connect_changed({
            let refresh = refresh.clone();
            move |e| (*refresh)(&e.text())
        });
        entry.connect_activate({
            let refresh = refresh.clone();
            let launch = launch.clone();
            move |e| {
                (*refresh)(&e.text());
                (*launch)(0);
            }
        });
        list.connect_row_activated({
            let launch = launch.clone();
            move |_, row| (*launch)(row.index())
        });

        (*refresh)("");

        let root = Box::new(Orientation::Vertical, 10);
        root.set_margin_top(14);
        root.set_margin_bottom(14);
        root.set_margin_start(16);
        root.set_margin_end(16);
        root.append(&ui::label("Gleam Spotlight", &["h1"]));
        root.append(&entry);
        root.append(&scroller);
        root.append(&bar);
        window.set_child(Some(&root));
        window.present();
    });

    horizon_desktop::run_app(&app);
}
