//! Image Viewer — opens PNG/JPEG/WebP/SVG images with fit-to-window or 1:1 view.

use gtk4::prelude::*;
use gtk4::gdk::prelude::PaintableExt;
use gtk4::{Application, Box, FileChooserAction, FileChooserNative, Orientation, Picture, ResponseType};
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.Viewer")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let window = ui::app_window(app, "Image Viewer — UNIFIED OS", 900, 680);

        let picture = Picture::new();
        picture.set_hexpand(true);
        picture.set_vexpand(true);
        picture.set_can_shrink(true);
        picture.set_keep_aspect_ratio(true);

        let scroller = gtk4::ScrolledWindow::new();
        scroller.set_hexpand(true);
        scroller.set_vexpand(true);
        scroller.set_child(Some(&picture));

        let fit = Rc::new(RefCell::new(true));
        let current: Rc<RefCell<Option<PathBuf>>> = Rc::new(RefCell::new(None));

        let open_btn = ui::primary_button("Open Image");
        let fit_btn = ui::flat_button("Fit to window");
        let actual_btn = ui::flat_button("Actual size (1:1)");
        let info = ui::label("No image open", &["small"]);
        info.set_hexpand(true);

        let (bar, status) = ui::statusbar("Open a PNG, JPEG, WebP or SVG image");

        open_btn.connect_clicked({
            let window = window.clone();
            let picture = picture.clone();
            let current = current.clone();
            let fit = fit.clone();
            let status = status.clone();
            let info = info.clone();
            move |_| {
                let dialog = FileChooserNative::new(
                    Some("Open Image"),
                    Some(&window),
                    FileChooserAction::Open,
                    Some("Open"),
                    Some("Cancel"),
                );
                let picture_c = picture.clone();
                let current_c = current.clone();
                let fit_c = fit.clone();
                let status_c = status.clone();
                let info_c = info.clone();
                dialog.connect_response(move |d, resp| {
                    if resp == ResponseType::Accept {
                        if let Some(path) = d.file().and_then(|f| f.path()) {
                            if !path.is_file() {
                                status_c.set_text(&format!("Not a regular file: {}", path.display()));
                                d.destroy();
                                return;
                            }
                            let gfile = gtk4::gio::File::for_path(&path);
                            picture_c.set_file(Some(&gfile));
                            let is_fit = *fit_c.borrow();
                            picture_c.set_can_shrink(is_fit);
                            picture_c.set_hexpand(is_fit);
                            picture_c.set_vexpand(is_fit);
                            let (w, h) = picture_c
                                .paintable()
                                .map(|p| (p.intrinsic_width(), p.intrinsic_height()))
                                .unwrap_or((-1, -1));
                            info_c.set_text(&format!(
                                "{} — {} × {} px",
                                path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
                                w,
                                h
                            ));
                            status_c.set_text(&format!("Opened {}", path.display()));
                            *current_c.borrow_mut() = Some(path);
                        }
                    }
                    d.destroy();
                });
                dialog.show();
            }
        });

        fit_btn.connect_clicked({
            let picture = picture.clone();
            let fit = fit.clone();
            let status = status.clone();
            let actual_btn = actual_btn.clone();
            let fit_btn = fit_btn.clone();
            move |_| {
                *fit.borrow_mut() = true;
                picture.set_can_shrink(true);
                picture.set_hexpand(true);
                picture.set_vexpand(true);
                picture.set_halign(gtk4::Align::Fill);
                picture.set_valign(gtk4::Align::Fill);
                fit_btn.add_css_class("primary-btn");
                fit_btn.remove_css_class("flat-btn");
                actual_btn.add_css_class("flat-btn");
                actual_btn.remove_css_class("primary-btn");
                status.set_text("View mode: fit to window");
            }
        });

        actual_btn.connect_clicked({
            let picture = picture.clone();
            let fit = fit.clone();
            let status = status.clone();
            let fit_btn = fit_btn.clone();
            let actual_btn = actual_btn.clone();
            move |_| {
                *fit.borrow_mut() = false;
                picture.set_can_shrink(false);
                picture.set_hexpand(false);
                picture.set_vexpand(false);
                picture.set_halign(gtk4::Align::Start);
                picture.set_valign(gtk4::Align::Start);
                actual_btn.add_css_class("primary-btn");
                actual_btn.remove_css_class("flat-btn");
                fit_btn.add_css_class("flat-btn");
                fit_btn.remove_css_class("primary-btn");
                status.set_text("View mode: actual size (scroll to pan)");
            }
        });

        // Accept a single file path argument too (for future file-manager integration).
        if let Some(arg) = std::env::args().nth(1) {
            let p = PathBuf::from(arg);
            if p.is_file() {
                let gfile = gtk4::gio::File::for_path(&p);
                picture.set_file(Some(&gfile));
                let (w, h) = picture
                    .paintable()
                    .map(|pp| (pp.intrinsic_width(), pp.intrinsic_height()))
                    .unwrap_or((-1, -1));
                info.set_text(&format!(
                    "{} — {} × {} px",
                    p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
                    w,
                    h
                ));
                status.set_text(&format!("Opened {}", p.display()));
                *current.borrow_mut() = Some(p);
            }
        }
        let _ = &current;

        let toolbar = ui::hbox(8);
        toolbar.set_margin_top(10);
        toolbar.set_margin_bottom(8);
        toolbar.set_margin_start(12);
        toolbar.set_margin_end(12);
        toolbar.append(&open_btn);
        toolbar.append(&fit_btn);
        toolbar.append(&actual_btn);
        toolbar.append(&info);

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&toolbar);
        root.append(&scroller);
        root.append(&bar);
        window.set_child(Some(&root));
        window.present();
    });

    horizon_desktop::run_app(&app);
}
