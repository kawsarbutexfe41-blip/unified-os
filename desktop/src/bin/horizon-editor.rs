//! Text Editor — plain-text and source editing with open/save.

use gtk4::prelude::*;
use gtk4::{Application, Box, FileChooserAction, FileChooserNative, Orientation, ResponseType, TextView};
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.Editor")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let window = ui::app_window(app, "Text Editor — UNIFIED OS", 900, 640);

        let buffer = gtk4::TextBuffer::new(None);
        let view = TextView::with_buffer(&buffer);
        view.set_monospace(true);
        view.set_wrap_mode(gtk4::WrapMode::WordChar);
        view.add_css_class("text-area");
        view.set_top_margin(10);
        view.set_bottom_margin(10);
        view.set_left_margin(12);
        view.set_right_margin(12);

        let path_state: Rc<RefCell<Option<PathBuf>>> = Rc::new(RefCell::new(None));

        let open_btn = ui::flat_button("Open");
        let save_btn = ui::primary_button("Save");
        let save_as_btn = ui::flat_button("Save As");
        let title_label = ui::label("Untitled", &["small"]);
        title_label.set_hexpand(true);

        let (bar, status) = ui::statusbar("New file — type or open a document");

        let update_title = {
            let path_state = path_state.clone();
            let title_label = title_label.clone();
            let window = window.clone();
            move || {
                let name = path_state
                    .borrow()
                    .as_ref()
                    .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
                    .unwrap_or_else(|| "Untitled".to_string());
                title_label.set_text(&name);
                window.set_title(Some(&format!("{name} — Text Editor — UNIFIED OS")));
            }
        };

        // Open
        open_btn.connect_clicked({
            let window = window.clone();
            let buffer = buffer.clone();
            let path_state = path_state.clone();
            let update_title = update_title.clone();
            let status = status.clone();
            move |_| {
                let dialog = FileChooserNative::new(
                    Some("Open File"),
                    Some(&window),
                    FileChooserAction::Open,
                    Some("Open"),
                    Some("Cancel"),
                );
                let buffer_c = buffer.clone();
                let path_state_c = path_state.clone();
                let update_title_c = update_title.clone();
                let status_c = status.clone();
                dialog.connect_response(move |d, resp| {
                    if resp == ResponseType::Accept {
                        if let Some(path) = d.file().and_then(|f| f.path()) {
                            match std::fs::read_to_string(&path) {
                                Ok(text) => {
                                    buffer_c.set_text(&text);
                                    *path_state_c.borrow_mut() = Some(path.clone());
                                    update_title_c();
                                    status_c.set_text(&format!("Opened {} ({} bytes)", path.display(), text.len()));
                                }
                                Err(e) => status_c.set_text(&format!("Could not open {}: {e}", path.display())),
                            }
                        }
                    }
                    d.destroy();
                });
                dialog.show();
                let _ = &status;
            }
        });

        // Save (uses current path or falls back to Save As)
        save_btn.connect_clicked({
            let window = window.clone();
            let buffer = buffer.clone();
            let path_state = path_state.clone();
            let status = status.clone();
            let update_title = update_title.clone();
            move |_| {
                let existing = path_state.borrow().clone();
                if let Some(path) = existing {
                    let text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), false).to_string();
                    match std::fs::write(&path, text.as_bytes()) {
                        Ok(_) => status.set_text(&format!("Saved {} ({} bytes)", path.display(), text.len())),
                        Err(e) => status.set_text(&format!("Save failed: {e}")),
                    }
                } else {
                    let dialog = FileChooserNative::new(
                        Some("Save File"),
                        Some(&window),
                        FileChooserAction::Save,
                        Some("Save"),
                        Some("Cancel"),
                    );
                    dialog.set_current_name("untitled.txt");
                    let buffer_c = buffer.clone();
                    let path_state_c = path_state.clone();
                    let status_c = status.clone();
                    let update_title_c = update_title.clone();
                    dialog.connect_response(move |d, resp| {
                        if resp == ResponseType::Accept {
                            if let Some(path) = d.file().and_then(|f| f.path()) {
                                let text = buffer_c.text(&buffer_c.start_iter(), &buffer_c.end_iter(), false).to_string();
                                match std::fs::write(&path, text.as_bytes()) {
                                    Ok(_) => {
                                        *path_state_c.borrow_mut() = Some(path.clone());
                                        update_title_c();
                                        status_c.set_text(&format!("Saved {} ({} bytes)", path.display(), text.len()));
                                    }
                                    Err(e) => status_c.set_text(&format!("Save failed: {e}")),
                                }
                            }
                        }
                        d.destroy();
                    });
                    dialog.show();
                }
            }
        });

        // Save As
        save_as_btn.connect_clicked({
            let window = window.clone();
            let buffer = buffer.clone();
            let path_state = path_state.clone();
            let status = status.clone();
            let update_title = update_title.clone();
            move |_| {
                let dialog = FileChooserNative::new(
                    Some("Save File As"),
                    Some(&window),
                    FileChooserAction::Save,
                    Some("Save"),
                    Some("Cancel"),
                );
                dialog.set_current_name("untitled.txt");
                let buffer_c = buffer.clone();
                let path_state_c = path_state.clone();
                let status_c = status.clone();
                let update_title_c = update_title.clone();
                dialog.connect_response(move |d, resp| {
                    if resp == ResponseType::Accept {
                        if let Some(path) = d.file().and_then(|f| f.path()) {
                            let text = buffer_c.text(&buffer_c.start_iter(), &buffer_c.end_iter(), false).to_string();
                            match std::fs::write(&path, text.as_bytes()) {
                                Ok(_) => {
                                    *path_state_c.borrow_mut() = Some(path.clone());
                                    update_title_c();
                                    status_c.set_text(&format!("Saved {} ({} bytes)", path.display(), text.len()));
                                }
                                Err(e) => status_c.set_text(&format!("Save failed: {e}")),
                            }
                        }
                    }
                    d.destroy();
                });
                dialog.show();
            }
        });

        // Buffer change indicator
        buffer.connect_changed({
            let status = status.clone();
            let buffer = buffer.clone();
            move |_| {
                let chars = buffer.char_count();
                status.set_text(&format!("Modified — {chars} characters"));
            }
        });

        let toolbar = ui::hbox(8);
        toolbar.set_margin_top(10);
        toolbar.set_margin_bottom(8);
        toolbar.set_margin_start(12);
        toolbar.set_margin_end(12);
        toolbar.append(&open_btn);
        toolbar.append(&save_btn);
        toolbar.append(&save_as_btn);
        toolbar.append(&title_label);

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&toolbar);
        root.append(&ui::scrolled(&view));
        root.append(&bar);
        window.set_child(Some(&root));
        window.present();
    });

    horizon_desktop::run_app(&app);
}
