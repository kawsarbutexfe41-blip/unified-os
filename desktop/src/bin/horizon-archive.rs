//! Archive Manager — list, extract and create zip, tar (gz/xz/bz2) and 7z archives
//! using the system `tar`, `unzip` and `7z` tools.

use gtk4::prelude::*;
use gtk4::{Application, Box, FileChooserAction, FileChooserNative, Orientation, ResponseType, TextView};
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

fn run_tool(program: &str, args: &[String]) -> Result<String, String> {
    match Command::new(program).args(args).output() {
        Ok(out) => {
            let mut text = String::from_utf8_lossy(&out.stdout).to_string();
            let err = String::from_utf8_lossy(&out.stderr);
            if !err.is_empty() {
                if !text.is_empty() && !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(&err);
            }
            if out.status.success() {
                Ok(text)
            } else {
                Err(if text.trim().is_empty() {
                    format!("{program} exited with status {:?}", out.status.code())
                } else {
                    text
                })
            }
        }
        Err(e) => Err(format!("Could not run {program}: {e}")),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveKind {
    Zip,
    Tar,
    SevenZip,
}

pub fn archive_kind(path: &Path) -> ArchiveKind {
    let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    if name.ends_with(".zip") {
        ArchiveKind::Zip
    } else if name.ends_with(".7z") {
        ArchiveKind::SevenZip
    } else {
        ArchiveKind::Tar
    }
}

pub fn list_archive(path: &Path) -> Result<String, String> {
    let p = path.to_string_lossy().to_string();
    match archive_kind(path) {
        ArchiveKind::Zip => run_tool("unzip", &["-l".into(), p]),
        ArchiveKind::SevenZip => run_tool("7z", &["l".into(), p]),
        ArchiveKind::Tar => run_tool("tar", &["-tvf".into(), p]),
    }
}

pub fn extract_archive(path: &Path, dest: &Path) -> Result<String, String> {
    let p = path.to_string_lossy().to_string();
    let d = dest.to_string_lossy().to_string();
    std::fs::create_dir_all(dest).map_err(|e| format!("create {}: {e}", dest.display()))?;
    match archive_kind(path) {
        ArchiveKind::Zip => run_tool("unzip", &["-o".into(), p, "-d".into(), d]),
        ArchiveKind::SevenZip => run_tool("7z", &["x".into(), "-y".into(), format!("-o{d}"), p]),
        ArchiveKind::Tar => run_tool("tar", &["-xf".into(), p, "-C".into(), d]),
    }
}

pub fn create_tar_gz(folder: &Path, output: &Path) -> Result<String, String> {
    let parent = folder.parent().ok_or_else(|| "folder has no parent".to_string())?;
    let name = folder
        .file_name()
        .ok_or_else(|| "folder has no name".to_string())?
        .to_string_lossy()
        .to_string();
    run_tool(
        "tar",
        &[
            "-czf".into(),
            output.to_string_lossy().to_string(),
            "-C".into(),
            parent.to_string_lossy().to_string(),
            name,
        ],
    )
}

/// Default output path for "create archive from folder": sibling `<folder>.tar.gz`.
pub fn default_archive_path(folder: &Path) -> PathBuf {
    let name = folder
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "archive".to_string());
    let parent = folder.parent().unwrap_or_else(|| Path::new("/tmp"));
    parent.join(format!("{name}.tar.gz"))
}

fn show_entries(view: &TextView, text: &str) {
    view.buffer().set_text(text);
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.Archive")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let window = ui::app_window(app, "Archive Manager — UNIFIED OS", 920, 620);

        let current: Rc<RefCell<Option<PathBuf>>> = Rc::new(RefCell::new(None));

        let open_btn = ui::primary_button("Open Archive");
        let extract_btn = ui::flat_button("Extract All…");
        let new_btn = ui::flat_button("Create .tar.gz from Folder…");
        let name_label = ui::label("No archive open", &["small"]);
        name_label.set_hexpand(true);

        let view = TextView::new();
        view.set_editable(false);
        view.set_cursor_visible(false);
        view.set_monospace(true);
        view.set_wrap_mode(gtk4::WrapMode::None);
        view.add_css_class("text-area");
        view.set_top_margin(10);
        view.set_left_margin(12);

        let (bar, status) = ui::statusbar("Supported: .zip, .tar, .tar.gz/.tgz, .tar.xz, .tar.bz2, .7z — provided by tar, unzip and 7z");

        // Open archive -> list contents
        open_btn.connect_clicked({
            let window = window.clone();
            let view = view.clone();
            let status = status.clone();
            let name_label = name_label.clone();
            let current = current.clone();
            move |_| {
                let dlg = FileChooserNative::new(
                    Some("Open Archive"),
                    Some(&window),
                    FileChooserAction::Open,
                    Some("Open"),
                    Some("Cancel"),
                );
                let view_c = view.clone();
                let status_c = status.clone();
                let name_label_c = name_label.clone();
                let current_c = current.clone();
                dlg.connect_response(move |d, resp| {
                    if resp == ResponseType::Accept {
                        if let Some(file) = d.file() {
                            if let Some(path) = file.path() {
                                match list_archive(&path) {
                                    Ok(text) => {
                                        show_entries(&view_c, &text);
                                        name_label_c.set_text(&path.display().to_string());
                                        status_c.set_text(&format!(
                                            "Listed {} — {} lines",
                                            path.display(),
                                            text.lines().count()
                                        ));
                                        *current_c.borrow_mut() = Some(path);
                                    }
                                    Err(e) => {
                                        show_entries(&view_c, &e);
                                        status_c.set_text("Could not read archive (unsupported format or missing tool)");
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

        // Extract all into chosen folder
        extract_btn.connect_clicked({
            let window = window.clone();
            let status = status.clone();
            let current = current.clone();
            let view = view.clone();
            move |_| {
                let archive = match current.borrow().clone() {
                    Some(p) => p,
                    None => {
                        status.set_text("Open an archive first, then choose Extract All.");
                        return;
                    }
                };
                let dlg = FileChooserNative::new(
                    Some("Choose destination folder"),
                    Some(&window),
                    FileChooserAction::SelectFolder,
                    Some("Extract here"),
                    Some("Cancel"),
                );
                let status_c = status.clone();
                let view_c = view.clone();
                dlg.connect_response(move |d, resp| {
                    if resp == ResponseType::Accept {
                        if let Some(file) = d.file() {
                            if let Some(dest) = file.path() {
                                match extract_archive(&archive, &dest) {
                                    Ok(_) => {
                                        status_c.set_text(&format!("Extracted {} to {}", archive.display(), dest.display()));
                                        if let Ok(text) = list_archive(&archive) {
                                            show_entries(&view_c, &text);
                                        }
                                    }
                                    Err(e) => status_c.set_text(&format!("Extraction failed: {}", e.lines().next().unwrap_or("unknown error"))),
                                }
                            }
                        }
                    }
                    d.destroy();
                });
                dlg.show();
            }
        });

        // Create tar.gz from a chosen folder
        new_btn.connect_clicked({
            let window = window.clone();
            let status = status.clone();
            let current = current.clone();
            let view = view.clone();
            let name_label = name_label.clone();
            move |_| {
                let dlg = FileChooserNative::new(
                    Some("Choose folder to archive"),
                    Some(&window),
                    FileChooserAction::SelectFolder,
                    Some("Select folder"),
                    Some("Cancel"),
                );
                let status_c = status.clone();
                let current_c = current.clone();
                let view_c = view.clone();
                let name_label_c = name_label.clone();
                dlg.connect_response(move |d, resp| {
                    if resp == ResponseType::Accept {
                        if let Some(file) = d.file() {
                            if let Some(folder) = file.path() {
                                let output = default_archive_path(&folder);
                                match create_tar_gz(&folder, &output) {
                                    Ok(_) => {
                                        status_c.set_text(&format!("Created {}", output.display()));
                                        name_label_c.set_text(&output.display().to_string());
                                        *current_c.borrow_mut() = Some(output.clone());
                                        match list_archive(&output) {
                                            Ok(text) => show_entries(&view_c, &text),
                                            Err(e) => show_entries(&view_c, &e),
                                        }
                                    }
                                    Err(e) => status_c.set_text(&format!("Could not create archive: {}", e.lines().next().unwrap_or("unknown error"))),
                                }
                            }
                        }
                    }
                    d.destroy();
                });
                dlg.show();
            }
        });

        let toolbar = ui::hbox(8);
        toolbar.set_margin_top(10);
        toolbar.set_margin_bottom(8);
        toolbar.set_margin_start(12);
        toolbar.set_margin_end(12);
        toolbar.append(&open_btn);
        toolbar.append(&extract_btn);
        toolbar.append(&new_btn);
        toolbar.append(&name_label);

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&toolbar);
        root.append(&ui::scrolled(&view));
        root.append(&bar);
        window.set_child(Some(&root));
        window.present();
    });

    horizon_desktop::run_app(&app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archive_kinds_by_extension() {
        assert_eq!(archive_kind(Path::new("/tmp/a.zip")), ArchiveKind::Zip);
        assert_eq!(archive_kind(Path::new("/tmp/a.7z")), ArchiveKind::SevenZip);
        assert_eq!(archive_kind(Path::new("/tmp/a.tar.gz")), ArchiveKind::Tar);
        assert_eq!(archive_kind(Path::new("/tmp/a.tgz")), ArchiveKind::Tar);
        assert_eq!(archive_kind(Path::new("/tmp/a.tar.xz")), ArchiveKind::Tar);
    }

    #[test]
    fn default_archive_path_is_sibling() {
        assert_eq!(
            default_archive_path(Path::new("/home/user/Documents/report")),
            PathBuf::from("/home/user/Documents/report.tar.gz")
        );
    }
}
