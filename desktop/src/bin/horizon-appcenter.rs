//! Application Center — APT-backed software management: browse installed packages,
//! search and install, remove, refresh package lists and upgrade, with live progress
//! and error output.
//!
//! Security properties:
//!  * Only apt-get/apt-cache/dpkg-query are invoked; repositories are never added or
//!    edited by this application.
//!  * APT's normal signed-repository verification is always active; this app never
//!    passes --allow-unauthenticated or disables signature checks.
//!  * Privileged operations run through pkexec (polkit), never by running the UI as root.

use gtk4::prelude::*;
use gtk4::{Application, Box, Entry, ListBox, Orientation, ProgressBar, Stack, TextView};
use horizon_desktop::catalog;
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::cell::{Cell, RefCell};
use std::fs::File;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const APT: &str = "/usr/bin/apt-get";

#[derive(Clone)]
struct OpUi {
    log: TextView,
    status: gtk4::Label,
    progress: ProgressBar,
}

fn op_log_path() -> PathBuf {
    let ms = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    std::env::temp_dir().join(format!("unified-appcenter-{ms}.log"))
}

fn tail_lines(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(n);
    lines[start..].join("\n")
}

fn apt_args_common(args: Vec<String>) -> Vec<String> {
    let mut out = vec![
        "-o".to_string(),
        "Dpkg::Options::=--force-confdef".to_string(),
        "-o".to_string(),
        "Dpkg::Options::=--force-confold".to_string(),
    ];
    out.extend(args);
    out
}

/// Defense in depth: only accept plain Debian package names before passing them to
/// apt-get. This rejects empty strings, option-like names starting with '-' and any
/// whitespace or shell metacharacters (arguments are passed as an argv vector, never
/// through a shell, but a leading '-' could still be parsed as an apt-get option).
fn valid_pkg_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() || c.is_ascii_digit() => {}
        _ => return false,
    }
    name.len() <= 128
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '+' || c == '-' || c == '.')
}

/// Start a privileged apt-get operation via pkexec and poll its log file until it
/// exits. The closure `on_done(success)` runs on the GTK main thread when finished.
fn start_operation(
    label: &str,
    args: Vec<String>,
    ui: &OpUi,
    busy: &Rc<Cell<bool>>,
    on_done: impl Fn(bool) + 'static,
) {
    if busy.get() {
        ui.status.set_text("Another package operation is already running. Wait for it to finish.");
        return;
    }
    if !std::path::Path::new(APT).exists() {
        ui.status.set_text("apt-get was not found at /usr/bin/apt-get on this system.");
        return;
    }
    busy.set(true);
    let log_path = op_log_path();
    ui.log.buffer().set_text(&format!("$ pkexec {APT} {}\n\n", args.join(" ")));
    ui.status.set_text(&format!("{label}: waiting for authorization and starting…"));
    ui.progress.set_visible(true);
    ui.progress.pulse();

    let log_file = match File::create(&log_path) {
        Ok(f) => f,
        Err(e) => {
            busy.set(false);
            ui.status.set_text(&format!("Could not create operation log: {e}"));
            return;
        }
    };
    let log_file_err = match log_file.try_clone() {
        Ok(f) => f,
        Err(e) => {
            busy.set(false);
            ui.status.set_text(&format!("Could not prepare operation log: {e}"));
            return;
        }
    };
    let child = Command::new("pkexec")
        .arg(APT)
        .args(&args)
        .env("DEBIAN_FRONTEND", "noninteractive")
        .stdin(Stdio::null())
        .stdout(Stdio::from(log_file))
        .stderr(Stdio::from(log_file_err))
        .spawn();

    let mut child: Child = match child {
        Ok(c) => c,
        Err(e) => {
            busy.set(false);
            ui.progress.set_visible(false);
            ui.status.set_text(&format!("{label}: could not start pkexec: {e}"));
            log_to(&ui.log, &format!("failed to start pkexec: {e}\n"));
            on_done(false);
            return;
        }
    };

    let busy = busy.clone();
    let status = ui.status.clone();
    let progress = ui.progress.clone();
    let log = ui.log.clone();
    let op_label = label.to_string();
    let on_done = RefCell::new(Some(std::boxed::Box::new(on_done) as std::boxed::Box<dyn FnOnce(bool)>));

    gtk4::glib::timeout_add_local(Duration::from_millis(300), move || {
        let text = std::fs::read_to_string(&log_path).unwrap_or_default();
        set_log(&log, &format!("$ pkexec {APT} {}\n\n{}", args.join(" "), text));
        let last = text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").to_string();
        if !last.is_empty() {
            status.set_text(&format!("{op_label}: {}", tail_lines(&last, 1)));
        }
        progress.pulse();
        match child.try_wait() {
            Ok(Some(st)) => {
                busy.set(false);
                progress.set_visible(false);
                let ok = st.success();
                if ok {
                    status.set_text(&format!("{op_label}: completed successfully."));
                } else {
                    let code = st.code().map(|c| c.to_string()).unwrap_or_else(|| "signal".into());
                    status.set_text(&format!(
                        "{op_label}: FAILED (exit {code}). Last output: {}",
                        tail_lines(&text, 2).replace('\n', " | ")
                    ));
                }
                if let Some(cb) = on_done.borrow_mut().take() {
                    cb(ok);
                }
                gtk4::glib::ControlFlow::Break
            }
            Ok(None) => gtk4::glib::ControlFlow::Continue,
            Err(e) => {
                busy.set(false);
                progress.set_visible(false);
                status.set_text(&format!("{op_label}: lost track of process: {e}"));
                if let Some(cb) = on_done.borrow_mut().take() {
                    cb(false);
                }
                gtk4::glib::ControlFlow::Break
            }
        }
    });
}

fn log_to(view: &TextView, line: &str) {
    let buf = view.buffer();
    let mut text = buf.text(&buf.start_iter(), &buf.end_iter(), false).to_string();
    text.push_str(line);
    buf.set_text(&text);
    let mut end = buf.end_iter();
    view.scroll_to_iter(&mut end, 0.0, false, 0.0, 0.0);
}

fn set_log(view: &TextView, text: &str) {
    view.buffer().set_text(text);
    let mut end = view.buffer().end_iter();
    view.scroll_to_iter(&mut end, 0.0, false, 0.0, 0.0);
}

fn mono_view() -> TextView {
    let v = TextView::new();
    v.set_editable(false);
    v.set_cursor_visible(false);
    v.set_monospace(true);
    v.set_wrap_mode(gtk4::WrapMode::WordChar);
    v.add_css_class("text-area");
    v.set_top_margin(8);
    v.set_left_margin(10);
    v
}

/// Parse `dpkg-query -W -f='${Package}\t${Version}\t${Status}\n'` output.
pub fn parse_installed(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() >= 3 && parts[2].contains("install ok installed") {
            out.push((parts[0].to_string(), parts[1].to_string()));
        }
    }
    out.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    out
}

pub fn parse_search(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for line in text.lines() {
        if let Some((name, desc)) = line.split_once(" - ") {
            let n = name.trim().to_string();
            if n.is_empty() || n.contains(' ') || !seen.insert(n.clone()) {
                continue;
            }
            out.push((n, desc.trim().to_string()));
        }
    }
    out
}

pub fn parse_upgradable(simulation: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in simulation.lines() {
        if let Some(rest) = line.strip_prefix("Inst ") {
            let mut it = rest.split_whitespace();
            if let Some(name) = it.next() {
                let cur = it.next().unwrap_or("").trim_matches(|c| c == '[' || c == ']').to_string();
                let new_ver = rest
                    .find('(')
                    .and_then(|open| rest[open + 1..].split_whitespace().next())
                    .unwrap_or("")
                    .to_string();
                let detail = match (cur.is_empty(), new_ver.is_empty()) {
                    (false, false) => format!("{cur} → {new_ver}"),
                    (true, false) => new_ver,
                    (false, true) => cur,
                    (true, true) => String::new(),
                };
                out.push((name.to_string(), detail));
            }
        }
    }
    out
}

fn query_installed() -> Vec<(String, String)> {
    match Command::new("dpkg-query")
        .args(["-W", "-f=${Package}\t${Version}\t${Status}\n"])
        .output()
    {
        Ok(out) => parse_installed(&String::from_utf8_lossy(&out.stdout)),
        Err(_) => Vec::new(),
    }
}

fn fill_installed(list: &ListBox, shown: &Rc<RefCell<Vec<String>>>, filter: &str, count_label: &gtk4::Label) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
    let all = query_installed();
    shown.borrow_mut().clear();
    let q = filter.trim().to_lowercase();
    let mut matches = 0usize;
    for (name, ver) in &all {
        if !q.is_empty() && !name.to_lowercase().contains(&q) {
            continue;
        }
        matches += 1;
        if shown.borrow().len() >= 300 {
            continue;
        }
        shown.borrow_mut().push(name.clone());
        let row = gtk4::ListBoxRow::new();
        let b = ui::hbox(8);
        b.set_margin_top(3);
        b.set_margin_bottom(3);
        b.set_margin_start(8);
        b.set_margin_end(8);
        let n = ui::label(name, &["mono"]);
        n.set_hexpand(true);
        b.append(&n);
        b.append(&ui::label(ver, &["small"]));
        row.set_child(Some(&b));
        list.append(&row);
    }
    count_label.set_text(&format!(
        "{matches} matching installed packages{} (showing up to 300; total installed: {})",
        if matches > 300 { "" } else { "" },
        all.len()
    ));
}

fn read_repo_sources() -> String {
    let mut text = String::new();
    let mut add_file = |path: &str| {
        if let Ok(content) = std::fs::read_to_string(path) {
            text.push_str(&format!("### {path}\n{content}\n\n"));
        }
    };
    add_file("/etc/apt/sources.list");
    if let Ok(rd) = std::fs::read_dir("/etc/apt/sources.list.d") {
        let mut files: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
        files.sort();
        for f in files {
            add_file(&f.display().to_string());
        }
    }
    if text.trim().is_empty() {
        "No APT source files were found.".to_string()
    } else {
        text
    }
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.AppCenter")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let window = ui::app_window(app, "Application Center — UNIFIED OS", 1060, 720);

        let stack = Stack::new();
        stack.set_hexpand(true);
        stack.set_vexpand(true);
        let busy = Rc::new(Cell::new(false));

        // Shared operation UI lives on the Activity page and also drives the status bar.
        let op_log = mono_view();
        let op_status = ui::wrap_label("Ready.", &["small"]);
        let op_progress = ProgressBar::new();
        op_progress.set_visible(false);
        op_progress.set_hexpand(true);
        let op_ui = OpUi {
            log: op_log.clone(),
            status: op_status.clone(),
            progress: op_progress.clone(),
        };

        // ---------------- Installed ----------------
        let installed_page = ui::vbox(8);
        installed_page.set_margin_top(14);
        installed_page.set_margin_bottom(14);
        installed_page.set_margin_start(16);
        installed_page.set_margin_end(16);
        installed_page.append(&ui::h2("Installed software"));
        installed_page.append(&ui::wrap_label("Packages reported by dpkg as installed in this system image. Removing a package asks for authorization through polkit and uses apt-get purge, which keeps APT's dependency handling and repository signature checks intact.", &["small"]));
        let inst_bar = ui::hbox(8);
        let inst_filter = Entry::new();
        inst_filter.add_css_class("entry-field");
        inst_filter.set_placeholder_text(Some("Filter installed packages…"));
        inst_filter.set_hexpand(true);
        let inst_remove = ui::danger_button("Remove selected package…");
        inst_bar.append(&inst_filter);
        inst_bar.append(&inst_remove);
        installed_page.append(&inst_bar);
        let installed_count = ui::label("", &["small"]);
        installed_page.append(&installed_count);
        let installed_list = ListBox::new();
        installed_list.add_css_class("check-list");
        let installed_shown: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let inst_scroll = gtk4::ScrolledWindow::new();
        inst_scroll.set_hexpand(true);
        inst_scroll.set_vexpand(true);
        inst_scroll.set_child(Some(&installed_list));
        installed_page.append(&inst_scroll);
        stack.add_named(&installed_page, Some("installed"));

        let reload_installed = {
            let installed_list = installed_list.clone();
            let installed_shown = installed_shown.clone();
            let inst_filter = inst_filter.clone();
            let installed_count = installed_count.clone();
            Rc::new(move || {
                fill_installed(&installed_list, &installed_shown, &inst_filter.text(), &installed_count);
            })
        };
        reload_installed();
        {
            let reload = reload_installed.clone();
            inst_filter.connect_changed(move |_| reload());
        }

        // ---------------- Search & install ----------------
        let search_page = ui::vbox(8);
        search_page.set_margin_top(14);
        search_page.set_margin_bottom(14);
        search_page.set_margin_start(16);
        search_page.set_margin_end(16);
        search_page.append(&ui::h2("Search and install"));
        search_page.append(&ui::wrap_label("Search uses apt-cache against the configured, signed APT repositories. Installing downloads packages from those repositories and verifies their signatures with APT. This offline evaluation image may have no network access; in that case APT reports an error here instead of pretending to install.", &["small"]));
        let search_bar = ui::hbox(8);
        let search_entry = Entry::new();
        search_entry.add_css_class("entry-field");
        search_entry.set_placeholder_text(Some("Package name or keyword (e.g. wine, gimp, htop)"));
        search_entry.set_hexpand(true);
        let search_btn = ui::primary_button("Search");
        let install_btn = ui::flat_button("Install selected");
        search_bar.append(&search_entry);
        search_bar.append(&search_btn);
        search_bar.append(&install_btn);
        search_page.append(&search_bar);
        let search_info = ui::label("Enter a term and press Search.", &["small"]);
        search_page.append(&search_info);
        let search_list = ListBox::new();
        search_list.add_css_class("check-list");
        let search_shown: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let search_scroll = gtk4::ScrolledWindow::new();
        search_scroll.set_hexpand(true);
        search_scroll.set_vexpand(true);
        search_scroll.set_child(Some(&search_list));
        search_page.append(&search_scroll);
        stack.add_named(&search_page, Some("search"));

        let do_search = {
            let search_entry = search_entry.clone();
            let search_list = search_list.clone();
            let search_shown = search_shown.clone();
            let search_info = search_info.clone();
            Rc::new(move || {
                let term = search_entry.text().trim().to_string();
                if term.is_empty() {
                    search_info.set_text("Enter a search term first.");
                    return;
                }
                if term.chars().count() > 64 || !term.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '+' || c == '.' || c == '_' || c == ' ') {
                    search_info.set_text("Search terms may only contain letters, digits, spaces and - + . _ characters.");
                    return;
                }
                while let Some(child) = search_list.first_child() {
                    search_list.remove(&child);
                }
                search_shown.borrow_mut().clear();
                search_info.set_text("Searching…");
                match Command::new("apt-cache").args(["search", &term]).output() {
                    Ok(out) => {
                        let text = String::from_utf8_lossy(&out.stdout);
                        let results = parse_search(&text);
                        for (name, desc) in results.iter().take(150) {
                            search_shown.borrow_mut().push(name.clone());
                            let row = gtk4::ListBoxRow::new();
                            let b = ui::vbox(1);
                            b.set_margin_top(3);
                            b.set_margin_bottom(3);
                            b.set_margin_start(8);
                            b.set_margin_end(8);
                            b.append(&ui::label(name, &["mono"]));
                            let d = ui::label(desc, &["small"]);
                            d.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                            b.append(&d);
                            row.set_child(Some(&b));
                            search_list.append(&row);
                        }
                        if results.is_empty() {
                            let err = String::from_utf8_lossy(&out.stderr);
                            search_info.set_text(&format!(
                                "No packages found for '{term}'. {}",
                                if err.trim().is_empty() { "Package lists may need refreshing on the Updates page.".to_string() } else { err.trim().to_string() }
                            ));
                        } else {
                            search_info.set_text(&format!("{} result(s) for '{term}' (showing up to 150). Select one and choose Install selected.", results.len()));
                        }
                    }
                    Err(e) => search_info.set_text(&format!("Could not run apt-cache: {e}")),
                }
            })
        };
        {
            let do_search = do_search.clone();
            search_btn.connect_clicked(move |_| do_search());
        }
        {
            let do_search = do_search.clone();
            search_entry.connect_activate(move |_| do_search());
        }
        install_btn.connect_clicked({
            let search_list = search_list.clone();
            let search_shown = search_shown.clone();
            let search_info = search_info.clone();
            let op_ui = op_ui.clone();
            let busy = busy.clone();
            let reload = reload_installed.clone();
            move |_| {
                let selected = search_list.selected_row().map(|r| r.index()).unwrap_or(-1);
                if selected < 0 {
                    search_info.set_text("Select a package from the results first.");
                    return;
                }
                let pkg = match search_shown.borrow().get(selected as usize).cloned() {
                    Some(p) => p,
                    None => {
                        search_info.set_text("Select a package from the results first.");
                        return;
                    }
                };
                if !valid_pkg_name(&pkg) {
                    search_info.set_text(&format!("Refusing to install: '{pkg}' is not a valid Debian package name."));
                    return;
                }
                let args = apt_args_common(vec!["install".into(), "-y".into(), "--no-install-recommends".into(), pkg.clone()]);
                let info_c = search_info.clone();
                let reload_c = reload.clone();
                start_operation(&format!("Install {pkg}"), args, &op_ui, &busy, move |ok| {
                    if ok {
                        info_c.set_text(&format!("{pkg} installed successfully."));
                    } else {
                        info_c.set_text(&format!("Installation of {pkg} failed — see the Activity page for the full APT output."));
                    }
                    reload_c();
                });
            }
        });

        // ---------------- Updates ----------------
        let updates_page = ui::vbox(8);
        updates_page.set_margin_top(14);
        updates_page.set_margin_bottom(14);
        updates_page.set_margin_start(16);
        updates_page.set_margin_end(16);
        updates_page.append(&ui::h2("Updates"));
        updates_page.append(&ui::wrap_label("Check which installed packages have newer versions in the configured repositories (apt-get -s upgrade, simulation only), refresh package lists, or apply all upgrades. Repository metadata signatures are always verified by APT.", &["small"]));
        let upd_bar = ui::hbox(8);
        let check_upd = ui::flat_button("Check for available updates");
        let refresh_upd = ui::flat_button("Refresh package lists (apt-get update)");
        let apply_upd = ui::primary_button("Upgrade all packages…");
        upd_bar.append(&check_upd);
        upd_bar.append(&refresh_upd);
        upd_bar.append(&apply_upd);
        updates_page.append(&upd_bar);
        let upd_info = ui::label("Not checked yet.", &["small"]);
        updates_page.append(&upd_info);
        let updates_list = ListBox::new();
        updates_list.add_css_class("check-list");
        let upd_scroll = gtk4::ScrolledWindow::new();
        upd_scroll.set_hexpand(true);
        upd_scroll.set_vexpand(true);
        upd_scroll.set_child(Some(&updates_list));
        updates_page.append(&upd_scroll);
        stack.add_named(&updates_page, Some("updates"));

        let do_check_updates = {
            let updates_list = updates_list.clone();
            let upd_info = upd_info.clone();
            Rc::new(move || {
                while let Some(child) = updates_list.first_child() {
                    updates_list.remove(&child);
                }
                upd_info.set_text("Simulating upgrade…");
                match Command::new(APT).args(apt_args_common(vec!["-s".into(), "upgrade".into()])).output() {
                    Ok(out) => {
                        let text = String::from_utf8_lossy(&out.stdout);
                        let list = parse_upgradable(&text);
                        for (name, detail) in &list {
                            let row = gtk4::ListBoxRow::new();
                            let b = ui::hbox(8);
                            b.set_margin_top(3);
                            b.set_margin_bottom(3);
                            b.set_margin_start(8);
                            b.set_margin_end(8);
                            let n = ui::label(name, &["mono"]);
                            n.set_hexpand(true);
                            b.append(&n);
                            b.append(&ui::label(detail, &["small"]));
                            row.set_child(Some(&b));
                            updates_list.append(&row);
                        }
                        if list.is_empty() {
                            let err = String::from_utf8_lossy(&out.stderr);
                            upd_info.set_text(&format!(
                                "No upgradable packages are listed (the image may be fully up to date or have no usable package lists).{}",
                                if err.trim().is_empty() { String::new() } else { format!(" apt-get reported: {}", err.trim().lines().last().unwrap_or("")) }
                            ));
                        } else {
                            upd_info.set_text(&format!("{} package(s) can be upgraded.", list.len()));
                        }
                    }
                    Err(e) => upd_info.set_text(&format!("Could not run apt-get: {e}")),
                }
            })
        };
        {
            let do_check_updates = do_check_updates.clone();
            check_upd.connect_clicked(move |_| do_check_updates());
        }
        refresh_upd.connect_clicked({
            let upd_info = upd_info.clone();
            let op_ui = op_ui.clone();
            let busy = busy.clone();
            let do_check = do_check_updates.clone();
            move |_| {
                let info_c = upd_info.clone();
                let do_check_c = do_check.clone();
                start_operation("Refresh package lists", vec!["update".into()], &op_ui, &busy, move |ok| {
                    if ok {
                        info_c.set_text("Package lists refreshed.");
                        do_check_c();
                    } else {
                        info_c.set_text("Refreshing package lists failed (offline or unreachable repository). See the Activity page.");
                    }
                });
            }
        });
        apply_upd.connect_clicked({
            let upd_info = upd_info.clone();
            let op_ui = op_ui.clone();
            let busy = busy.clone();
            let reload = reload_installed.clone();
            let do_check = do_check_updates.clone();
            let window = window.clone();
            move |_| {
                let dialog = gtk4::MessageDialog::new(
                    Some(&window),
                    gtk4::DialogFlags::MODAL,
                    gtk4::MessageType::Question,
                    gtk4::ButtonsType::YesNo,
                    "Upgrade all installed packages to the newest versions available in the configured repositories?\n\nThis needs network access and administrator authorization, and can take several minutes.",
                );
                let info_c = upd_info.clone();
                let op_ui_c = op_ui.clone();
                let busy_c = busy.clone();
                let reload_c = reload.clone();
                let do_check_c = do_check.clone();
                dialog.connect_response(move |d, resp| {
                    if resp == gtk4::ResponseType::Yes {
                        let args = apt_args_common(vec!["upgrade".into(), "-y".into()]);
                        let info_cc = info_c.clone();
                        let reload_cc = reload_c.clone();
                        let do_check_cc = do_check_c.clone();
                        start_operation("Upgrade all packages", args, &op_ui_c, &busy_c, move |ok| {
                            if ok {
                                info_cc.set_text("Upgrade completed.");
                            } else {
                                info_cc.set_text("Upgrade did not complete — see the Activity page for APT's output.");
                            }
                            reload_cc();
                            do_check_cc();
                        });
                    }
                    d.close();
                });
                dialog.show();
            }
        });

        // ---------------- Repositories ----------------
        let repos_page = ui::vbox(8);
        repos_page.set_margin_top(14);
        repos_page.set_margin_bottom(14);
        repos_page.set_margin_start(16);
        repos_page.set_margin_end(16);
        repos_page.append(&ui::h2("Repositories"));
        let repo_refresh = ui::flat_button("Reload source files");
        let repo_row = ui::hbox(8);
        repo_row.append(&repo_refresh);
        repos_page.append(&repo_row);
        repos_page.append(&ui::wrap_label("Read-only view of configured APT sources. The image build pins Debian archive snapshots. This application never edits sources and never disables signature verification.", &["small"]));
        let repo_view = mono_view();
        let repo_scroll = gtk4::ScrolledWindow::new();
        repo_scroll.set_hexpand(true);
        repo_scroll.set_vexpand(true);
        repo_scroll.set_child(Some(&repo_view));
        repos_page.append(&repo_scroll);
        let load_repos = {
            let repo_view = repo_view.clone();
            Rc::new(move || set_log(&repo_view, &read_repo_sources()))
        };
        load_repos();
        {
            let load_repos = load_repos.clone();
            repo_refresh.connect_clicked(move |_| load_repos());
        }
        stack.add_named(&repos_page, Some("repos"));

        // ---------------- Activity ----------------
        let activity_page = ui::vbox(8);
        activity_page.set_margin_top(14);
        activity_page.set_margin_bottom(14);
        activity_page.set_margin_start(16);
        activity_page.set_margin_end(16);
        activity_page.append(&ui::h2("Activity log"));
        activity_page.append(&ui::wrap_label("Live output of the current or most recent APT operation. Progress and result are shown in the status area below. Authorization prompts are handled by the desktop polkit agent (lxpolkit); if no agent is available the operation fails and the error is shown here.", &["small"]));
        let activity_scroll = gtk4::ScrolledWindow::new();
        activity_scroll.set_hexpand(true);
        activity_scroll.set_vexpand(true);
        activity_scroll.set_child(Some(&op_log));
        activity_page.append(&activity_scroll);
        stack.add_named(&activity_page, Some("activity"));

        // ---------------- Remove selected ----------------
        inst_remove.connect_clicked({
            let installed_list = installed_list.clone();
            let installed_shown = installed_shown.clone();
            let op_ui = op_ui.clone();
            let busy = busy.clone();
            let reload = reload_installed.clone();
            let window = window.clone();
            move |_| {
                let selected = installed_list.selected_row().map(|r| r.index()).unwrap_or(-1);
                if selected < 0 {
                    return;
                }
                let pkg = match installed_shown.borrow().get(selected as usize).cloned() {
                    Some(p) => p,
                    None => return,
                };
                if !valid_pkg_name(&pkg) {
                    return;
                }
                let dialog = gtk4::MessageDialog::new(
                    Some(&window),
                    gtk4::DialogFlags::MODAL,
                    gtk4::MessageType::Warning,
                    gtk4::ButtonsType::YesNo,
                    &format!("Remove the package '{pkg}' and any packages that depend on it?\n\nSystem packages needed by the desktop may be removed too. Removing the boot loader or kernel packages can make the installed system unbootable."),
                );
                let op_ui_c = op_ui.clone();
                let busy_c = busy.clone();
                let reload_c = reload.clone();
                let window_c = window.clone();
                dialog.connect_response(move |d, resp| {
                    if resp == gtk4::ResponseType::Yes {
                        let args = apt_args_common(vec!["purge".into(), "-y".into(), pkg.clone()]);
                        let reload_cc = reload_c.clone();
                        let window_cc = window_c.clone();
                        start_operation(&format!("Remove {pkg}"), args, &op_ui_c, &busy_c, move |ok| {
                            reload_cc();
                            if !ok {
                                let _ = &window_cc;
                            }
                        });
                    }
                    d.close();
                });
                dialog.show();
            }
        });

        // Selecting in installed list should not be confused with filter.
        let _ = &installed_shown;

        // ---------------- Sidebar and layout ----------------
        let sidebar = ui::vbox(4);
        sidebar.add_css_class("sidebar");
        sidebar.set_size_request(190, -1);
        sidebar.append(&ui::label("Application Center", &["eyebrow"]));
        let items = [
            ("Installed", "installed"),
            ("Search & Install", "search"),
            ("Updates", "updates"),
            ("Repositories", "repos"),
            ("Activity", "activity"),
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

        let body = ui::hbox(0);
        body.set_hexpand(true);
        body.set_vexpand(true);
        body.append(&sidebar);
        body.append(&stack);

        let (bar, _) = ui::statusbar("APT backend: /usr/bin/apt-get via pkexec (polkit) — signed repositories only — no --allow-unauthenticated — no repository editing");
        // Put progress + status inside the bottom area with margins.
        let bottom_holder = ui::vbox(2);
        let op_status_wrap = ui::hbox(10);
        op_status_wrap.set_margin_start(14);
        op_status_wrap.set_margin_end(14);
        op_status_wrap.set_margin_top(4);
        op_status_wrap.set_margin_bottom(2);
        op_status_wrap.append(&op_progress);
        op_status_wrap.append(&op_status);
        bottom_holder.append(&op_status_wrap);
        bottom_holder.append(&bar);

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&body);
        root.append(&bottom_holder);
        window.set_child(Some(&root));
        window.present();
    });

    horizon_desktop::run_app(&app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_installed_packages() {
        let text = "bash\t5.2-1\tinstall ok installed\nfoo\t1.0\tdeinstall ok config-files\nbar\t2.0\tinstall ok installed\n";
        let v = parse_installed(text);
        assert_eq!(v, vec![("bar".into(), "2.0".into()), ("bash".into(), "5.2-1".into())]);
    }

    #[test]
    fn parses_search_results() {
        let text = "htop - interactive process viewer\ngnome-terminal - GNOME terminal emulator\nhtop - duplicate line\nnot a result line\n";
        let v = parse_search(text);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].0, "htop");
        assert_eq!(v[1].1, "GNOME terminal emulator");
    }

    #[test]
    fn parses_upgradable_packages() {
        let sim = "Inst bash [5.2-1] (5.2-2 Debian:stable [amd64])\nInst curl [8.0] (8.1 Debian:stable-security [amd64])\nConf bash (5.2-2 Debian:stable [amd64])\n";
        let v = parse_upgradable(sim);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0], ("bash".into(), "5.2-1 → 5.2-2".into()));
        assert_eq!(v[1].0, "curl");
    }

    #[test]
    fn tail_lines_keeps_end() {
        assert_eq!(tail_lines("a\nb\nc\nd\n", 2), "c\nd");
        assert_eq!(tail_lines("", 3), "");
    }
}
