//! Diagnostics Center — system, boot, hardware, resource and error views with a
//! user-reviewed, redacted diagnostic bundle export. Nothing is uploaded.

use gtk4::prelude::*;
use gtk4::{Application, Box, FileChooserAction, FileChooserNative, Orientation, ResponseType, Stack, TextView};
use horizon_desktop::diag::{self, BundleSections, RedactionSummary};
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::cell::RefCell;
use std::rc::Rc;

fn mono_view() -> TextView {
    let v = TextView::new();
    v.set_editable(false);
    v.set_cursor_visible(false);
    v.set_monospace(true);
    v.set_wrap_mode(gtk4::WrapMode::WordChar);
    v.add_css_class("text-area");
    v.set_top_margin(10);
    v.set_bottom_margin(10);
    v.set_left_margin(12);
    v.set_right_margin(12);
    v
}

fn set_view(v: &TextView, text: &str) {
    v.buffer().set_text(text);
}

fn summary_line(s: &RedactionSummary) -> String {
    format!(
        "Redaction summary: total {} (serial/UUID/machine-id {}, IPv4 {}, MAC {}, home paths {}, email-like {})",
        s.total, s.serial_values, s.ipv4, s.mac, s.home_paths, s.emails
    )
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.Diagnostics")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let window = ui::app_window(app, "Diagnostics Center — UNIFIED OS", 1020, 700);

        let stack = Stack::new();
        stack.set_hexpand(true);
        stack.set_vexpand(true);

        let system_view = mono_view();
        let boot_view = mono_view();
        let hardware_view = mono_view();
        let resources_view = mono_view();
        let errors_view = mono_view();
        let preview_view = mono_view();
        let export_status = ui::wrap_label("", &["small"]);

        let sections_store: Rc<RefCell<Option<BundleSections>>> = Rc::new(RefCell::new(None));

        let refresh_all = {
            let system_view = system_view.clone();
            let boot_view = boot_view.clone();
            let hardware_view = hardware_view.clone();
            let resources_view = resources_view.clone();
            let errors_view = errors_view.clone();
            let preview_view = preview_view.clone();
            let sections_store = sections_store.clone();
            let export_status = export_status.clone();
            move || {
                let (sections, summary) = diag::collect_redacted();
                set_view(&system_view, &sections.system);
                set_view(&boot_view, &sections.boot);
                set_view(&hardware_view, &sections.hardware);
                set_view(&resources_view, &sections.resources);
                set_view(&errors_view, &sections.errors);
                set_view(&preview_view, &format!("{}\n{}\n", summary_line(&summary), sections.combined()));
                *sections_store.borrow_mut() = Some(sections);
                export_status.set_text(&format!("Collected at current time. {}", summary_line(&summary)));
            }
        };

        // Build the data pages.
        let page_keys = [
            ("system", "System", system_view.clone()),
            ("boot", "Boot", boot_view.clone()),
            ("hardware", "Hardware", hardware_view.clone()),
            ("resources", "Resources", resources_view.clone()),
            ("errors", "Errors", errors_view.clone()),
        ];
        for (key, title, view) in &page_keys {
            let holder = ui::vbox(8);
            holder.set_margin_top(12);
            holder.set_margin_bottom(12);
            holder.set_margin_start(16);
            holder.set_margin_end(16);
            holder.append(&ui::h2(title));
            holder.append(&ui::wrap_label(
                match *key {
                    "system" => "Operating system and session identity. Sensitive values are already omitted or redacted in the preview.",
                    "boot" => "Kernel command line, firmware mode and failed systemd units for the current boot.",
                    "hardware" => "CPU, memory size, firmware identity, graphics, network interfaces, block devices and battery.",
                    "resources" => "Memory accounting kept separate: total, available, used (total - available), reclaimable cache and swap, plus load average and process PSS/RSS sums.",
                    "errors" => "Priority-3 (error) journal entries from the current boot.",
                    _ => "",
                },
                &["small"],
            ));
            let sw = gtk4::ScrolledWindow::new();
            sw.set_hexpand(true);
            sw.set_vexpand(true);
            sw.set_child(Some(view));
            holder.append(&sw);
            stack.add_named(&holder, Some(key));
        }

        // Export page
        let export_page = ui::vbox(10);
        export_page.set_margin_top(14);
        export_page.set_margin_bottom(14);
        export_page.set_margin_start(16);
        export_page.set_margin_end(16);
        export_page.append(&ui::h2("Export diagnostic bundle (redacted, user-reviewed)"));
        export_page.append(&ui::wrap_label(
            "This preview is generated locally and redacted with pattern rules (serial numbers, UUIDs, machine-id lines, IPv4/MAC addresses, home-directory user names and email-like tokens). Redaction is best-effort and may miss identifying information such as hostnames or device names — review every section before sharing.",
            &["small"],
        ));
        export_page.append(&ui::wrap_label("Nothing is uploaded automatically. The Diagnostics Center contains no upload or telemetry code.", &["small", "ok"]));
        export_page.append(&export_status);
        let buttons = ui::hbox(8);
        let regen = ui::flat_button("Regenerate preview");
        let save = ui::primary_button("Save bundle to folder…");
        buttons.append(&regen);
        buttons.append(&save);
        export_page.append(&buttons);
        let preview_scroll = gtk4::ScrolledWindow::new();
        preview_scroll.set_hexpand(true);
        preview_scroll.set_vexpand(true);
        preview_scroll.set_child(Some(&preview_view));
        export_page.append(&preview_scroll);
        stack.add_named(&export_page, Some("export"));

        regen.connect_clicked({
            let refresh_all = refresh_all.clone();
            move |_| refresh_all()
        });

        save.connect_clicked({
            let window = window.clone();
            let export_status = export_status.clone();
            move |_| {
                let dlg = FileChooserNative::new(
                    Some("Choose folder for the diagnostic bundle"),
                    Some(&window),
                    FileChooserAction::SelectFolder,
                    Some("Save here"),
                    Some("Cancel"),
                );
                let export_status_c = export_status.clone();
                dlg.connect_response(move |d, resp| {
                    if resp == ResponseType::Accept {
                        if let Some(file) = d.file() {
                            if let Some(base) = file.path() {
                                match diag::export_bundle(&base) {
                                    Ok((dir, summary)) => {
                                        export_status_c.set_text(&format!(
                                            "Saved redacted bundle to {} — {}. Review the files before sharing; nothing was uploaded.",
                                            dir.display(),
                                            summary_line(&summary)
                                        ));
                                        export_status_c.remove_css_class("danger");
                                        export_status_c.add_css_class("ok");
                                    }
                                    Err(e) => {
                                        export_status_c.set_text(&format!("Could not save bundle: {e}"));
                                        export_status_c.remove_css_class("ok");
                                        export_status_c.add_css_class("danger");
                                    }
                                }
                            }
                        }
                    }
                    d.destroy();
                });
                dlg.show();
            }
        });

        // Toolbar and sidebar
        let toolbar = ui::hbox(8);
        toolbar.set_margin_top(8);
        toolbar.set_margin_bottom(8);
        toolbar.set_margin_start(14);
        toolbar.set_margin_end(14);
        let refresh_btn = ui::flat_button("Refresh all views");
        let export_btn = ui::primary_button("Review && Export…");
        let title = ui::label("Diagnostics Center", &["h2"]);
        title.set_hexpand(true);
        toolbar.append(&title);
        toolbar.append(&refresh_btn);
        toolbar.append(&export_btn);

        let sidebar = ui::vbox(4);
        sidebar.add_css_class("sidebar");
        sidebar.set_size_request(170, -1);
        sidebar.append(&ui::label("Views", &["eyebrow"]));
        let items = [
            ("System", "system"),
            ("Boot", "boot"),
            ("Hardware", "hardware"),
            ("Resources", "resources"),
            ("Errors", "errors"),
            ("Export bundle", "export"),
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

        refresh_btn.connect_clicked({
            let refresh_all = refresh_all.clone();
            move |_| refresh_all()
        });
        export_btn.connect_clicked({
            let stack = stack.clone();
            let buttons = buttons.clone();
            let refresh_all = refresh_all.clone();
            move |_| {
                refresh_all();
                stack.set_visible_child_name("export");
                for (b, key) in &buttons {
                    if *key == "export" {
                        b.add_css_class("nav-btn-active");
                    } else {
                        b.remove_css_class("nav-btn-active");
                    }
                }
            }
        });

        refresh_all();

        let body = ui::hbox(0);
        body.set_hexpand(true);
        body.set_vexpand(true);
        body.append(&sidebar);
        body.append(&stack);

        let (bar, _) = ui::statusbar("Local only — no telemetry, no automatic upload. Redaction is pattern-based; always review before sharing.");

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&toolbar);
        root.append(&body);
        root.append(&bar);
        window.set_child(Some(&root));
        window.present();
    });

    horizon_desktop::run_app(&app);
}
