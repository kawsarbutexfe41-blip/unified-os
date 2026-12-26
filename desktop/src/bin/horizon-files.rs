//! Files — file manager with places sidebar, list view, new folder, trash and
//! open-with-default-application support.

use gtk4::prelude::*;
use gtk4::{Application, Box, Entry, ListBox, Orientation};
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[derive(Debug, Clone)]
struct EntryInfo {
    name: String,
    path: PathBuf,
    is_dir: bool,
    is_link: bool,
    size: u64,
}

fn list_dir(dir: &Path) -> Vec<EntryInfo> {
    let mut out = Vec::new();
    let rd = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(_) => return out,
    };
    for e in rd.flatten() {
        let path = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        let ft = match e.file_type() {
            Ok(ft) => ft,
            Err(_) => continue,
        };
        let is_link = ft.is_symlink();
        let is_dir = if is_link {
            std::fs::metadata(&path).map(|m| m.is_dir()).unwrap_or(false)
        } else {
            ft.is_dir()
        };
        let size = if is_dir { 0 } else { std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0) };
        out.push(EntryInfo {
            name,
            path,
            is_dir,
            is_link,
            size,
        });
    }
    out.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    out
}

fn icon_for(e: &EntryInfo) -> &'static str {
    if e.is_dir {
        return "folder";
    }
    if e.is_link {
        return "emblem-symbolic-link";
    }
    let lower = e.name.to_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("");
    match ext {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "svg" => "image-x-generic",
        "zip" | "7z" | "gz" | "xz" | "bz2" | "tar" | "tgz" | "txz" => "package-x-generic",
        "txt" | "md" | "rs" | "c" | "h" | "py" | "sh" | "toml" | "json" | "xml" | "html" | "css" | "js" | "conf" | "log" | "desktop" => "text-x-generic",
        "pdf" => "application-pdf",
        "mp3" | "ogg" | "flac" | "wav" => "audio-x-generic",
        "mp4" | "mkv" | "webm" | "avi" => "video-x-generic",
        _ => "text-x-generic",
    }
}

struct State {
    cwd: PathBuf,
    back: Vec<PathBuf>,
    forward: Vec<PathBuf>,
    selected: Option<PathBuf>,
    entries: Vec<EntryInfo>,
}

fn home() -> PathBuf {
    std::env::var("HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("/"))
}

fn valid_new_name(name: &str) -> bool {
    let n = name.trim();
    !n.is_empty() && n != "." && n != ".." && !n.contains('/') && !n.contains('\\') && !n.contains('\0')
}

fn refresh(
    list: &ListBox,
    state: &Rc<RefCell<State>>,
    path_entry: &Entry,
    status: &gtk4::Label,
) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
    let cwd = state.borrow().cwd.clone();
    path_entry.set_text(&cwd.display().to_string());
    let entries = list_dir(&cwd);
    let mut count_dirs = 0usize;
    let mut count_files = 0usize;
    for e in &entries {
        if e.is_dir {
            count_dirs += 1;
        } else {
            count_files += 1;
        }
        let row_box = ui::hbox(10);
        row_box.set_margin_top(4);
        row_box.set_margin_bottom(4);
        row_box.set_margin_start(6);
        row_box.set_margin_end(6);
        let img = gtk4::Image::from_icon_name(icon_for(e));
        img.set_pixel_size(20);
        row_box.append(&img);
        let name = ui::label(&e.name, &["h2"]);
        name.set_hexpand(true);
        name.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);
        row_box.append(&name);
        let meta = if e.is_dir {
            "folder".to_string()
        } else {
            ui::human_size(e.size)
        };
        row_box.append(&ui::label(&meta, &["small"]));
        let row = gtk4::ListBoxRow::new();
        row.set_child(Some(&row_box));
        row.set_tooltip_text(Some(&e.path.display().to_string()));
        list.append(&row);
    }
    state.borrow_mut().entries = entries;
    state.borrow_mut().selected = None;
    status.set_text(&format!(
        "{} — {count_dirs} folders, {count_files} files{}",
        cwd.display(),
        if count_dirs + count_files == 0 { " (empty or permission denied)" } else { "" }
    ));
}

fn navigate_to(
    target: PathBuf,
    push_history: bool,
    state: &Rc<RefCell<State>>,
    list: &ListBox,
    path_entry: &Entry,
    status: &gtk4::Label,
) {
    let target = if target.is_dir() {
        target
    } else {
        status.set_text(&format!("Not a folder: {}", target.display()));
        return;
    };
    {
        let mut st = state.borrow_mut();
        if push_history && st.cwd != target {
            st.back.push(st.cwd.clone());
            st.forward.clear();
        }
        st.cwd = target;
    }
    refresh(list, state, path_entry, status);
}

fn open_entry(path: &Path, state: &Rc<RefCell<State>>, list: &ListBox, path_entry: &Entry, status: &gtk4::Label) {
    if path.is_dir() {
        navigate_to(path.to_path_buf(), true, state, list, path_entry, status);
        return;
    }
    let uri = gtk4::gio::File::for_path(path).uri();
    match gtk4::show_uri(None::<&gtk4::Window>, &uri, 0) {
        Ok(_) => status.set_text(&format!("Opened {}", path.display())),
        Err(e) => status.set_text(&format!("No application could open {}: {e}", path.display())),
    }
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.Files")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let window = ui::app_window(app, "Files — UNIFIED OS", 1020, 660);
        let state = Rc::new(RefCell::new(State {
            cwd: home(),
            back: Vec::new(),
            forward: Vec::new(),
            selected: None,
            entries: Vec::new(),
        }));

        // Sidebar
        let sidebar = ui::vbox(4);
        sidebar.add_css_class("sidebar");
        sidebar.set_size_request(170, -1);
        sidebar.append(&ui::label("Places", &["eyebrow"]));
        let list = ListBox::new();
        list.add_css_class("check-list");
        list.set_hexpand(true);
        list.set_vexpand(true);

        let path_entry = Entry::new();
        path_entry.add_css_class("entry-field");
        path_entry.set_hexpand(true);
        let status = ui::wrap_label("", &["small"]);

        let go_btn = ui::flat_button("Go");
        let up_btn = ui::flat_button("Up");
        let back_btn = ui::flat_button("Back");
        let fwd_btn = ui::flat_button("Forward");
        let home_btn = ui::flat_button("Home");
        let new_btn = ui::flat_button("New Folder");
        let del_btn = ui::danger_button("Move to Trash");

        // New folder inline bar (hidden until requested)
        let new_bar = ui::hbox(8);
        let new_name = Entry::new();
        new_name.add_css_class("entry-field");
        new_name.set_placeholder_text(Some("New folder name"));
        new_name.set_hexpand(true);
        let create_btn = ui::primary_button("Create");
        let cancel_new_btn = ui::flat_button("Cancel");
        new_bar.append(&new_name);
        new_bar.append(&create_btn);
        new_bar.append(&cancel_new_btn);
        new_bar.set_visible(false);

        // Places
        let places: Vec<(&str, PathBuf)> = vec![
            ("Home", home()),
            ("Desktop", home().join("Desktop")),
            ("Documents", home().join("Documents")),
            ("Downloads", home().join("Downloads")),
            ("Pictures", home().join("Pictures")),
            ("Music", home().join("Music")),
            ("Videos", home().join("Videos")),
            ("File System", PathBuf::from("/")),
            ("Removable media (/media, /run/media)", PathBuf::from("/media")),
        ];
        for (label, path) in places {
            let b = ui::button(label, &["nav-btn"]);
            b.set_halign(gtk4::Align::Fill);
            let state_c = state.clone();
            let list_c = list.clone();
            let path_entry_c = path_entry.clone();
            let status_c = status.clone();
            b.connect_clicked(move |_| {
                if path.is_dir() {
                    navigate_to(path.clone(), true, &state_c, &list_c, &path_entry_c, &status_c);
                } else {
                    status_c.set_text(&format!("{} does not exist on this system.", path.display()));
                }
            });
            sidebar.append(&b);
        }

        // Toolbar row 1
        let toolbar = ui::hbox(6);
        toolbar.set_margin_top(8);
        toolbar.set_margin_bottom(4);
        toolbar.set_margin_start(10);
        toolbar.set_margin_end(10);
        toolbar.append(&back_btn);
        toolbar.append(&fwd_btn);
        toolbar.append(&up_btn);
        toolbar.append(&home_btn);
        toolbar.append(&path_entry);
        toolbar.append(&go_btn);
        toolbar.append(&new_btn);
        toolbar.append(&del_btn);

        let new_bar_holder = ui::hbox(8);
        new_bar_holder.set_margin_start(10);
        new_bar_holder.set_margin_end(10);
        new_bar_holder.set_margin_bottom(4);
        new_bar_holder.append(&new_bar);

        // Wiring
        go_btn.connect_clicked({
            let state = state.clone();
            let list = list.clone();
            let path_entry = path_entry.clone();
            let status = status.clone();
            move |_| {
                let target = PathBuf::from(path_entry.text().trim());
                navigate_to(target, true, &state, &list, &path_entry, &status);
            }
        });
        path_entry.connect_activate({
            let state = state.clone();
            let list = list.clone();
            let path_entry = path_entry.clone();
            let status = status.clone();
            move |entry| {
                let target = PathBuf::from(entry.text().trim());
                navigate_to(target, true, &state, &list, &path_entry, &status);
            }
        });
        up_btn.connect_clicked({
            let state = state.clone();
            let list = list.clone();
            let path_entry = path_entry.clone();
            let status = status.clone();
            move |_| {
                let parent = state.borrow().cwd.parent().map(|p| p.to_path_buf());
                if let Some(p) = parent {
                    navigate_to(p, true, &state, &list, &path_entry, &status);
                }
            }
        });
        back_btn.connect_clicked({
            let state = state.clone();
            let list = list.clone();
            let path_entry = path_entry.clone();
            let status = status.clone();
            move |_| {
                let prev = {
                    let mut st = state.borrow_mut();
                    let p = st.back.pop();
                    if let Some(p) = &p {
                        let cur = st.cwd.clone();
                        st.forward.push(cur);
                    }
                    p
                };
                if let Some(p) = prev {
                    navigate_to(p, false, &state, &list, &path_entry, &status);
                } else {
                    status.set_text("No previous folder in history.");
                }
            }
        });
        fwd_btn.connect_clicked({
            let state = state.clone();
            let list = list.clone();
            let path_entry = path_entry.clone();
            let status = status.clone();
            move |_| {
                let next = {
                    let mut st = state.borrow_mut();
                    let p = st.forward.pop();
                    if let Some(p) = &p {
                        let cur = st.cwd.clone();
                        st.back.push(cur);
                    }
                    p
                };
                if let Some(p) = next {
                    navigate_to(p, false, &state, &list, &path_entry, &status);
                } else {
                    status.set_text("No forward folder in history.");
                }
            }
        });
        home_btn.connect_clicked({
            let state = state.clone();
            let list = list.clone();
            let path_entry = path_entry.clone();
            let status = status.clone();
            move |_| navigate_to(home(), true, &state, &list, &path_entry, &status)
        });

        // New folder UI
        new_btn.connect_clicked({
            let new_bar = new_bar.clone();
            let new_name = new_name.clone();
            move |_| {
                new_bar.set_visible(true);
                new_name.set_text("");
                new_name.grab_focus();
            }
        });
        cancel_new_btn.connect_clicked({
            let new_bar = new_bar.clone();
            move |_| new_bar.set_visible(false)
        });
        let create_folder = {
            let state = state.clone();
            let list = list.clone();
            let path_entry = path_entry.clone();
            let status = status.clone();
            let new_bar = new_bar.clone();
            let new_name = new_name.clone();
            move || {
                let name = new_name.text().trim().to_string();
                if !valid_new_name(&name) {
                    status.set_text("Folder name must be a single name without slashes (not '.' or '..').");
                    return;
                }
                let target = state.borrow().cwd.join(&name);
                match std::fs::create_dir(&target) {
                    Ok(_) => {
                        new_bar.set_visible(false);
                        refresh(&list, &state, &path_entry, &status);
                        status.set_text(&format!("Created folder {}", target.display()));
                    }
                    Err(e) => status.set_text(&format!("Could not create folder: {e}")),
                }
            }
        };
        {
            let create_folder = create_folder.clone();
            create_btn.connect_clicked(move |_| create_folder());
        }
        {
            let create_folder = create_folder.clone();
            new_name.connect_activate(move |_| create_folder());
        }

        // Selection
        list.connect_row_selected({
            let state = state.clone();
            move |_, row| {
                if let Some(row) = row {
                    let idx = row.index();
                    if idx >= 0 {
                        let entries = state.borrow().entries.clone();
                        if let Some(e) = entries.get(idx as usize) {
                            state.borrow_mut().selected = Some(e.path.clone());
                        }
                    }
                }
            }
        });
        list.connect_row_activated({
            let state = state.clone();
            let list = list.clone();
            let path_entry = path_entry.clone();
            let status = status.clone();
            move |_, row| {
                let idx = row.index();
                if idx >= 0 {
                    let entries = state.borrow().entries.clone();
                    if let Some(e) = entries.get(idx as usize) {
                        let path = e.path.clone();
                        open_entry(&path, &state, &list, &path_entry, &status);
                    }
                }
            }
        });

        // Move to trash with confirmation
        del_btn.connect_clicked({
            let window = window.clone();
            let state = state.clone();
            let list = list.clone();
            let path_entry = path_entry.clone();
            let status = status.clone();
            move |_| {
                let selected = state.borrow().selected.clone();
                let path = match selected {
                    Some(p) => p,
                    None => {
                        status.set_text("Select a file or folder in the list first.");
                        return;
                    }
                };
                let dialog = gtk4::MessageDialog::new(
                    Some(&window),
                    gtk4::DialogFlags::MODAL | gtk4::DialogFlags::DESTRUCTIVE,
                    gtk4::MessageType::Question,
                    gtk4::ButtonsType::YesNo,
                    &format!("Move '{}' to the Trash?\n\n{}", path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), path.display()),
                );
                let state_c = state.clone();
                let list_c = list.clone();
                let path_entry_c = path_entry.clone();
                let status_c = status.clone();
                dialog.connect_response(move |d, resp| {
                    if resp == gtk4::ResponseType::Yes {
                        let file = gtk4::gio::File::for_path(&path);
                        match file.trash(None::<&gtk4::gio::Cancellable>) {
                            Ok(_) => {
                                refresh(&list_c, &state_c, &path_entry_c, &status_c);
                                status_c.set_text(&format!("Moved {} to Trash", path.display()));
                            }
                            Err(e) => status_c.set_text(&format!("Could not move to Trash: {e}")),
                        }
                    }
                    d.close();
                });
                dialog.show();
            }
        });

        refresh(&list, &state, &path_entry, &status);

        let list_scroll = ui::scrolled(&list);
        let content = ui::hbox(0);
        content.set_hexpand(true);
        content.set_vexpand(true);
        content.append(&sidebar);
        let right = Box::new(Orientation::Vertical, 0);
        right.set_hexpand(true);
        right.set_vexpand(true);
        right.append(&toolbar);
        right.append(&new_bar_holder);
        right.append(&list_scroll);
        content.append(&right);

        let (bar, _) = ui::statusbar("");
        bar.remove(&bar.first_child().unwrap());
        bar.append(&status);

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&content);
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
    fn new_folder_name_validation() {
        assert!(valid_new_name("Projects"));
        assert!(valid_new_name("my folder"));
        assert!(!valid_new_name(""));
        assert!(!valid_new_name("  "));
        assert!(!valid_new_name("."));
        assert!(!valid_new_name(".."));
        assert!(!valid_new_name("a/b"));
        assert!(!valid_new_name("a\\b"));
    }

    #[test]
    fn list_dir_sorts_folders_first_then_names() {
        let dir = std::env::temp_dir().join(format!("unified-files-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("zeta")).unwrap();
        std::fs::create_dir_all(dir.join("Alpha")).unwrap();
        std::fs::write(dir.join("b.txt"), b"hello").unwrap();
        std::fs::write(dir.join("a.txt"), b"hi").unwrap();
        let entries = list_dir(&dir);
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["Alpha", "zeta", "a.txt", "b.txt"]);
        assert!(entries[0].is_dir);
        assert_eq!(entries[2].size, 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
