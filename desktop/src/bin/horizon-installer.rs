//! Install UNIFIED OS — guided installer front-end.
//!
//! The GTK4 wizard collects locale/timezone/keyboard, a target disk (with an
//! explicit erase confirmation), the user account and a typed final confirmation,
//! then runs the privileged shell engine through pkexec:
//!
//!   pkexec /usr/bin/horizon-install-engine --target /dev/... --hostname ...
//!          --username ... --fullname ... --locale ... --timezone ...
//!          --keyboard ... --log /tmp/horizon-installer-<pid>.log
//!
//! The account password is passed on stdin and never appears on a command line
//! or in the log. The engine writes human-readable output plus `STEP|percent|msg`,
//! `ERROR|msg` and `DONE` markers to the log file; this GUI only polls that file
//! and never partitions or formats anything itself.

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Align, Application, Box, CheckButton, ComboBoxText, Entry, Orientation, ProgressBar, Stack, TextView};
use horizon_desktop::branding;
use horizon_desktop::sys;
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::cell::RefCell;
use std::fs::File;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const ENGINE_PATH: &str = "/usr/bin/horizon-install-engine";
const PKEXEC_PATH: &str = "/usr/bin/pkexec";
const MIN_DISK_BYTES: u64 = 8 * 1024 * 1024 * 1024;
const CONFIRM_WORD: &str = "ERASE";
const PAGE_WELCOME: &str = "welcome";
const PAGE_LOCALE: &str = "locale";
const PAGE_DISK: &str = "disk";
const PAGE_ACCOUNT: &str = "account";
const PAGE_SUMMARY: &str = "summary";
const PAGE_PROGRESS: &str = "progress";

const LOCALES: &[(&str, &str)] = &[
    ("en_US.UTF-8", "English (United States) — en_US.UTF-8"),
    ("en_GB.UTF-8", "English (United Kingdom) — en_GB.UTF-8"),
    ("bn_BD.UTF-8", "Bengali (Bangladesh) — bn_BD.UTF-8"),
    ("de_DE.UTF-8", "Deutsch (Deutschland) — de_DE.UTF-8"),
    ("es_ES.UTF-8", "Español (España) — es_ES.UTF-8"),
    ("fr_FR.UTF-8", "Français (France) — fr_FR.UTF-8"),
];

const TIMEZONES: &[(&str, &str)] = &[
    ("UTC", "UTC — Coordinated Universal Time"),
    ("Asia/Dhaka", "Asia/Dhaka — Dhaka"),
    ("Asia/Kolkata", "Asia/Kolkata — Kolkata"),
    ("Europe/London", "Europe/London — London"),
    ("Europe/Berlin", "Europe/Berlin — Berlin"),
    ("America/New_York", "America/New_York — New York"),
    ("America/Los_Angeles", "America/Los_Angeles — Los Angeles"),
];

const KEYBOARDS: &[(&str, &str)] = &[
    ("us", "English (US) — us"),
    ("gb", "English (UK) — gb"),
    ("de", "German — de"),
    ("fr", "French — fr"),
    ("es", "Spanish — es"),
    ("bd", "Bengali (Bangladesh) — bd"),
];

// ---------------------------------------------------------------------------
// Pure helpers (unit tested below)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProgressEvent {
    Step { percent: u8, message: String },
    Error(String),
    Done,
}

/// Parse one line of machine-readable progress written by the install engine.
pub fn parse_progress_line(line: &str) -> Option<ProgressEvent> {
    let line = line.trim();
    if line == "DONE" {
        return Some(ProgressEvent::Done);
    }
    if let Some(rest) = line.strip_prefix("ERROR|") {
        return Some(ProgressEvent::Error(rest.trim().to_string()));
    }
    if let Some(rest) = line.strip_prefix("STEP|") {
        let (pct, message) = rest.split_once('|')?;
        let percent: u8 = pct.trim().parse().ok()?;
        if percent > 100 {
            return None;
        }
        return Some(ProgressEvent::Step {
            percent,
            message: message.trim().to_string(),
        });
    }
    None
}

/// Validate a Linux user name for the new account. Returns the normalised name.
pub fn validate_username(raw: &str) -> Result<String, String> {
    let name = raw.trim();
    if name.is_empty() {
        return Err("Enter a user name.".to_string());
    }
    if name.len() > 32 {
        return Err("User name must be 32 characters or fewer.".to_string());
    }
    let reserved = [
        "root", "greeter", "daemon", "bin", "sys", "sync", "games", "man", "lp", "mail", "news",
        "uucp", "proxy", "www-data", "backup", "list", "irc", "nobody", "systemd-network",
        "systemd-timesync", "sshd", "messagebus", "polkitd", "user",
    ];
    if reserved.contains(&name) {
        return Err(format!("The name '{name}' is reserved for the system. Choose another user name."));
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap_or(' ');
    if !(first.is_ascii_lowercase() || first == '_') {
        return Err("User name must start with a lowercase letter or underscore.".to_string());
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
    {
        return Err("User name may only contain lowercase letters, digits, '_' and '-'.".to_string());
    }
    Ok(name.to_string())
}

/// Validate a host name for the installed system.
pub fn validate_hostname(raw: &str) -> Result<String, String> {
    let name = raw.trim();
    if name.is_empty() {
        return Err("Enter a computer name (host name).".to_string());
    }
    if name.len() > 63 {
        return Err("Computer name must be 63 characters or fewer.".to_string());
    }
    if name.starts_with('-') || name.ends_with('-') {
        return Err("Computer name must not start or end with a hyphen.".to_string());
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err("Computer name may only contain lowercase letters, digits and '-'.".to_string());
    }
    if name.chars().all(|c| c.is_ascii_digit()) {
        return Err("Computer name must contain at least one letter.".to_string());
    }
    Ok(name.to_string())
}

/// Validate the account password. The engine enforces these rules again before
/// creating the account.
pub fn validate_password(password: &str, username: &str) -> Result<(), String> {
    if password.is_empty() {
        return Err("Enter a password.".to_string());
    }
    if password.chars().count() < 8 {
        return Err("Password must be at least 8 characters long.".to_string());
    }
    if password.chars().count() > 128 {
        return Err("Password must be 128 characters or fewer.".to_string());
    }
    if password.chars().any(|c| c == '\n' || c == '\r' || c == '\0' || c == ':') {
        return Err("Password must not contain line breaks, NUL or ':' characters.".to_string());
    }
    if password.chars().all(|c| c.is_ascii_digit()) {
        return Err("Password must contain at least one letter, not only digits.".to_string());
    }
    if password.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err("Password must contain at least one digit or symbol, not only letters.".to_string());
    }
    let lower = password.to_lowercase();
    if !username.is_empty() && lower.contains(&username.to_lowercase()) {
        return Err("Password must not contain the user name.".to_string());
    }
    Ok(())
}

/// Everything the engine needs. The password is deliberately kept separate from
/// the command line by `engine_args`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallConfig {
    pub target: String,
    pub hostname: String,
    pub username: String,
    pub fullname: String,
    pub password: String,
    pub locale: String,
    pub timezone: String,
    pub keyboard: String,
}

impl InstallConfig {
    /// Arguments passed to the privileged engine. Never includes the password.
    pub fn engine_args(&self, log_path: &str) -> Vec<String> {
        vec![
            "--target".to_string(),
            self.target.clone(),
            "--hostname".to_string(),
            self.hostname.clone(),
            "--username".to_string(),
            self.username.clone(),
            "--fullname".to_string(),
            self.fullname.clone(),
            "--locale".to_string(),
            self.locale.clone(),
            "--timezone".to_string(),
            self.timezone.clone(),
            "--keyboard".to_string(),
            self.keyboard.clone(),
            "--log".to_string(),
            log_path.to_string(),
        ]
    }
}

/// True when running from the live image medium (the engine refuses to install
/// onto the live boot disk; this only drives a warning in the wizard).
fn is_live_environment() -> bool {
    ["/run/live/medium", "/lib/live/mount/medium", "/run/live/rootfs"]
        .iter()
        .any(|p| Path::new(p).exists())
}

fn recovery_instructions() -> &'static str {
    "If the computer does not start after rebooting: remove the installation USB/DVD, open the firmware boot menu (F12, F11, Esc or Del depending on the vendor), and choose the installed disk under UEFI or Legacy/BIOS boot. If boot still fails, start the UNIFIED OS live image, open Diagnostics Center and export a bundle, and include the installer log from /var/log/horizon-install.log on the installed system (or /tmp if installation did not finish)."
}
// ---------------------------------------------------------------------------
// GTK wizard
// ---------------------------------------------------------------------------

fn choices(items: &[(&str, &str)], default_id: &str) -> ComboBoxText {
    let c = ComboBoxText::new();
    for (id, label) in items {
        c.append(Some(id), label);
    }
    c.set_active_id(Some(default_id));
    c.set_hexpand(true);
    c
}

fn step_page(title: &str, subtitle_text: &str, body: &impl IsA<gtk4::Widget>, footer: &impl IsA<gtk4::Widget>) -> Box {
    let page = Box::new(Orientation::Vertical, 12);
    page.set_margin_top(22);
    page.set_margin_bottom(18);
    page.set_margin_start(26);
    page.set_margin_end(26);
    page.set_hexpand(true);
    page.set_vexpand(true);
    page.append(&ui::label("UNIFIED OS INSTALLER", &["eyebrow"]));
    page.append(&ui::h1(title));
    if !subtitle_text.is_empty() {
        page.append(&ui::subtitle(subtitle_text));
    }
    let body_wrap = Box::new(Orientation::Vertical, 10);
    body_wrap.set_margin_top(8);
    body_wrap.set_hexpand(true);
    body_wrap.set_vexpand(true);
    body_wrap.append(body);
    page.append(&body_wrap);

    let sep = gtk4::Separator::new(Orientation::Horizontal);
    page.append(&sep);
    let foot = ui::hbox(8);
    foot.set_halign(Align::End);
    foot.append(footer);
    page.append(&foot);
    page
}

fn card(title: &str) -> Box {
    let c = Box::new(Orientation::Vertical, 8);
    c.add_css_class("card");
    c.append(&ui::label(title, &["card-title"]));
    c
}

fn form_row(label_text: &str, field: &impl IsA<gtk4::Widget>) -> Box {
    let row = Box::new(Orientation::Vertical, 4);
    row.append(&ui::label(label_text, &["small", "dim"]));
    row.append(field);
    row
}

fn log_view() -> TextView {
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

#[derive(Clone)]
struct Wizard {
    stack: Stack,
    locale_combo: ComboBoxText,
    tz_combo: ComboBoxText,
    kb_combo: ComboBoxText,
    devices: Rc<Vec<sys::BlockDevice>>,
    disk_combo: ComboBoxText,
    disk_info: gtk4::Label,
    disk_confirm: CheckButton,
    disk_status: gtk4::Label,
    hostname: Entry,
    fullname: Entry,
    username: Entry,
    password: Entry,
    password2: Entry,
    account_status: gtk4::Label,
    draft: Rc<RefCell<Option<InstallConfig>>>,
    s_disk: gtk4::Label,
    s_locale: gtk4::Label,
    s_timezone: gtk4::Label,
    s_keyboard: gtk4::Label,
    s_hostname: gtk4::Label,
    s_user: gtk4::Label,
    summary_status: gtk4::Label,
    confirm_entry: Entry,
    start_btn: gtk4::Button,
    progress_bar: ProgressBar,
    progress_step: gtk4::Label,
    progress_status: gtk4::Label,
    log_view: TextView,
    reboot_btn: gtk4::Button,
    log_path: String,
}

impl Wizard {
    fn go(&self, page: &str) {
        self.stack.set_visible_child_name(page);
    }

    fn selected_device(&self) -> Option<sys::BlockDevice> {
        let id = self.disk_combo.active_id()?;
        let idx: usize = id.parse().ok()?;
        self.devices.get(idx).cloned()
    }

    fn show_disk_info(&self) {
        match self.selected_device() {
            Some(d) => {
                let model = if d.model.is_empty() { "unknown model".to_string() } else { d.model.clone() };
                let mut text = format!(
                    "{} · {} · {} · {} · {}",
                    d.path,
                    ui::human_size(d.size_bytes),
                    model,
                    if d.removable { "removable" } else { "fixed disk" },
                    if d.mounted { "currently mounted — engine will verify it is safe" } else { "not mounted" }
                );
                if d.size_bytes < MIN_DISK_BYTES {
                    text.push_str(&format!(
                        " · TOO SMALL: at least {} is required for the evaluation installation",
                        ui::human_size(MIN_DISK_BYTES)
                    ));
                }
                self.disk_info.set_text(&text);
            }
            None => self
                .disk_info
                .set_text("No target disk selected. Attach or create a virtual disk (25 GB or larger recommended) and reopen the installer."),
        }
    }

    fn fill_summary(&self, cfg: &InstallConfig) {
        self.s_disk.set_text(&format!("{} — all partitions and data will be erased", cfg.target));
        self.s_locale.set_text(&cfg.locale);
        self.s_timezone.set_text(&cfg.timezone);
        self.s_keyboard.set_text(&cfg.keyboard);
        self.s_hostname.set_text(&cfg.hostname);
        let full = if cfg.fullname.trim().is_empty() { "(no display name)" } else { cfg.fullname.trim() };
        self.s_user.set_text(&format!("{} ({}) — password set, will be required to sign in and for sudo", cfg.username, full));
    }
}

fn build_ui(app: &Application) {
    theme::install_app_css();
    let brand = branding::load_branding();
    let window = ui::app_window(app, "Install UNIFIED OS Desktop Evaluation", 980, 720);
    let stack = Stack::new();
    stack.set_hexpand(true);
    stack.set_vexpand(true);

    // ---------------- Welcome ----------------
    let welcome_card = ui::vbox(10);
    welcome_card.add_css_class("card");
    welcome_card.append(&ui::h2(&format!("{} — Desktop Evaluation 1.0", brand.name)));
    welcome_card.append(&ui::wrap_label(
        "This wizard installs UNIFIED OS onto a disk you choose. The installed system includes the Horizon desktop, File Manager, Settings, Task Manager, Terminal, Text Editor, Image Viewer, Browser start page, Archive Manager, System Information, Application Center, Compatibility Center and Diagnostics Center.",
        &[],
    ));
    welcome_card.append(&ui::wrap_label(
        "Installation is guided: language, timezone and keyboard; target disk and erase confirmation; user account; summary and typed confirmation; then installation with visible progress. The live image remains unchanged until you start the install.",
        &["small", "dim"],
    ));
    let live_note = if is_live_environment() {
        "Live image detected. The live boot medium is never offered as an install target; installations are refused on mounted or live disks."
    } else {
        "This installer is intended to run from the UNIFIED OS live image. It refuses to install onto the live boot medium or any currently mounted disk."
    };
    welcome_card.append(&ui::wrap_label(live_note, &["small", "warn"]));

    let checklist = ui::vbox(4);
    checklist.add_css_class("card");
    checklist.append(&ui::label("Before you begin", &["card-title"]));
    for item in [
        "A disk of at least 8 GiB available for installation (25 GiB or larger recommended).",
        "A backup of anything important on that disk — every partition on it will be erased.",
        "The installer helper /usr/bin/horizon-install-engine and polkit (pkexec) present in this image; the engine runs as root only after polkit authorization.",
        "An installed system cannot be started from inside the live session; reboot after completion and boot from the target disk.",
    ] {
        checklist.append(&ui::wrap_label(&format!("• {item}"), &["small"]));
    }

    let w_back = ui::flat_button("Quit");
    let w_next = ui::primary_button("Start setup →");
    let mut w_foot = ui::hbox(8);
    w_foot.append(&w_back);
    w_foot.append(&w_next);
    let welcome_body = ui::vbox(10);
    welcome_body.append(&welcome_card);
    welcome_body.append(&checklist);
    let welcome_page = step_page("Install UNIFIED OS", "Set up the desktop evaluation release on this computer.", &welcome_body, &w_foot);
    stack.add_named(&welcome_page, Some(PAGE_WELCOME));
    w_back.connect_clicked({
        let window = window.clone();
        move |_| window.close()
    });
    w_next.connect_clicked({
        let stack = stack.clone();
        move |_| {
            stack.set_visible_child_name(PAGE_LOCALE);
        }
    });

    // ---------------- Language, timezone, keyboard ----------------
    let locale_combo = choices(LOCALES, "en_US.UTF-8");
    let tz_combo = choices(TIMEZONES, "UTC");
    let kb_combo = choices(KEYBOARDS, "us");

    let region_card = card("Language and region");
    region_card.append(&form_row("System language (locale)", &locale_combo));
    region_card.append(&form_row("Timezone", &tz_combo));
    region_card.append(&form_row("Keyboard layout", &kb_combo));
    region_card.append(&ui::wrap_label(
        "The locale is written to /etc/default/locale and used for the login session. Locales other than the choices above can be configured later in the installed system.",
        &["small", "dim"],
    ));

    let l_back = ui::flat_button("← Back");
    let l_next = ui::primary_button("Continue →");
    let mut l_foot = ui::hbox(8);
    l_foot.append(&l_back);
    l_foot.append(&l_next);
    let locale_page = step_page(
        "Language, timezone and keyboard",
        "These settings apply to the installed system and the sign-in screen.",
        &region_card,
        &l_foot,
    );
    stack.add_named(&locale_page, Some(PAGE_LOCALE));
    l_back.connect_clicked({
        let stack = stack.clone();
        move |_| {
            stack.set_visible_child_name(PAGE_WELCOME);
        }
    });
    l_next.connect_clicked({
        let stack = stack.clone();
        move |_| {
            stack.set_visible_child_name(PAGE_DISK);
        }
    });

    // ---------------- Target disk ----------------
    let devices: Rc<Vec<sys::BlockDevice>> = Rc::new(sys::install_targets());
    let disk_combo = ComboBoxText::new();
    disk_combo.set_hexpand(true);
    for (i, d) in devices.iter().enumerate() {
        let model = if d.model.is_empty() { String::new() } else { format!(" — {}", d.model) };
        let size_note = if d.size_bytes < MIN_DISK_BYTES { " (too small)" } else { "" };
        let label = format!(
            "{} — {}{}{}{}",
            d.path,
            ui::human_size(d.size_bytes),
            model,
            if d.removable { " [removable]" } else { "" },
            size_note
        );
        disk_combo.append(Some(&i.to_string()), &label);
    }
    if devices.is_empty() {
        disk_combo.append(Some("none"), "No installable disks detected");
        disk_combo.set_active_id(Some("none"));
    } else {
        // Preselect the first disk large enough, if any.
        if let Some((i, _)) = devices.iter().enumerate().find(|(_, d)| d.size_bytes >= MIN_DISK_BYTES) {
            disk_combo.set_active_id(Some(&i.to_string()));
        } else {
            disk_combo.set_active_id(Some("0"));
        }
    }
    let disk_info = ui::wrap_label("", &["small"]);
    let disk_confirm = CheckButton::with_label("I understand that all partitions and data on the selected disk will be permanently erased.");
    let disk_status = ui::wrap_label("", &["small", "danger"]);

    let disk_card = card("Target disk");
    let disk_warn = ui::wrap_label(
        "Warning: installation replaces the partition table and every partition on the selected disk with a new GPT layout (BIOS boot partition, EFI System Partition, Linux root). Disk encryption, LVM and custom/manual partitioning are not part of this evaluation release.",
        &["small", "warn"],
    );
    disk_card.append(&form_row("Disk to erase and install onto", &disk_combo));
    disk_card.append(&disk_info);
    disk_card.append(&disk_warn);
    disk_card.append(&disk_confirm);
    disk_card.append(&disk_status);
    disk_card.append(&ui::wrap_label(
        "Automated installer tests run only against disposable QEMU QCOW2 disks. Never run automated installs against real host disks.",
        &["small", "dim"],
    ));

    let d_back = ui::flat_button("← Back");
    let d_next = ui::primary_button("Review account →");
    let mut d_foot = ui::hbox(8);
    d_foot.append(&d_back);
    d_foot.append(&d_next);
    let disk_page = step_page(
        "Choose the target disk",
        "The entire selected disk will be repartitioned and formatted.",
        &disk_card,
        &d_foot,
    );
    stack.add_named(&disk_page, Some(PAGE_DISK));

    // ---------------- User account ----------------
    let hostname = Entry::new();
    hostname.set_text("unified-os");
    hostname.set_placeholder_text(Some("unified-os"));
    hostname.set_input_purpose(gtk4::InputPurpose::Name);
    hostname.add_css_class("entry-field");

    let fullname = Entry::new();
    fullname.set_placeholder_text(Some("Display name (optional)"));
    fullname.set_input_purpose(gtk4::InputPurpose::Name);
    fullname.add_css_class("entry-field");

    let username = Entry::new();
    username.set_placeholder_text(Some("Username, e.g. alex"));
    username.set_input_purpose(gtk4::InputPurpose::Name);
    username.add_css_class("entry-field");

    let password = Entry::new();
    password.set_placeholder_text(Some("Password (at least 8 characters)"));
    password.set_visibility(false);
    password.set_input_purpose(gtk4::InputPurpose::Password);
    password.add_css_class("entry-field");

    let password2 = Entry::new();
    password2.set_placeholder_text(Some("Confirm password"));
    password2.set_visibility(false);
    password2.set_input_purpose(gtk4::InputPurpose::Password);
    password2.add_css_class("entry-field");

    let account_status = ui::wrap_label("", &["small", "danger"]);

    let account_card = card("User account");
    let account_grid = gtk4::Grid::new();
    account_grid.set_column_spacing(14);
    account_grid.set_row_spacing(10);
    account_grid.set_hexpand(true);
    let host_box = ui::vbox(4);
    host_box.append(&ui::label("Computer name (host name)", &["small", "dim"]));
    host_box.append(&hostname);
    let full_box = ui::vbox(4);
    full_box.append(&ui::label("Full name (optional)", &["small", "dim"]));
    full_box.append(&fullname);
    let user_box = ui::vbox(4);
    user_box.append(&ui::label("User name", &["small", "dim"]));
    user_box.append(&username);
    account_grid.attach(&host_box, 0, 0, 1, 1);
    account_grid.attach(&full_box, 1, 0, 1, 1);
    account_grid.attach(&user_box, 0, 1, 2, 1);
    host_box.set_hexpand(true);
    full_box.set_hexpand(true);
    user_box.set_hexpand(true);
    account_card.append(&account_grid);
    account_card.append(&form_row("Password", &password));
    account_card.append(&form_row("Confirm password", &password2));
    account_card.append(&ui::wrap_label(
        "The new user is the only human account created. It is added to the standard desktop groups (including sudo, video, render, audio and input), while root login is not enabled. The live account from this image is not copied to the installed system.",
        &["small", "dim"],
    ));
    account_card.append(&account_status);

    let a_back = ui::flat_button("← Back");
    let a_next = ui::primary_button("Review summary →");
    let mut a_foot = ui::hbox(8);
    a_foot.append(&a_back);
    a_foot.append(&a_next);
    let account_page = step_page(
        "Create your user account",
        "This account signs in to the desktop and can run administrative tasks with sudo or polkit.",
        &account_card,
        &a_foot,
    );
    stack.add_named(&account_page, Some(PAGE_ACCOUNT));

    // ---------------- Summary and confirmation ----------------
    let s_disk = ui::wrap_label("", &[]);
    let s_locale = ui::wrap_label("", &[]);
    let s_timezone = ui::wrap_label("", &[]);
    let s_keyboard = ui::wrap_label("", &[]);
    let s_hostname = ui::wrap_label("", &[]);
    let s_user = ui::wrap_label("", &[]);
    for l in [&s_disk, &s_locale, &s_timezone, &s_keyboard, &s_hostname, &s_user] {
        l.set_selectable(true);
    }
    let summary_card = card("Installation summary");
    for (key, value) in [
        ("Target disk", s_disk.clone()),
        ("Language (locale)", s_locale.clone()),
        ("Timezone", s_timezone.clone()),
        ("Keyboard layout", s_keyboard.clone()),
        ("Computer name", s_hostname.clone()),
        ("User account", s_user.clone()),
    ] {
        let row = ui::hbox(16);
        row.add_css_class("row");
        let k = ui::label(key, &["dim"]);
        k.set_size_request(220, -1);
        row.append(&k);
        row.append(&value);
        summary_card.append(&row);
    }
    summary_card.append(&ui::wrap_label(
        "Layout to be created: GPT with a 1 MiB BIOS boot partition, a 512 MiB FAT32 EFI System Partition and a Linux ext4 root partition filling the rest of the disk. GRUB is installed for both BIOS and UEFI (removable media path, no NVRAM changes).",
        &["small", "dim"],
    ));
    let confirm_entry = Entry::new();
    confirm_entry.set_placeholder_text(Some(&format!("Type {CONFIRM_WORD} to confirm")));
    confirm_entry.add_css_class("entry-field");
    let summary_status = ui::wrap_label("", &["small", "danger"]);
    let confirm_card = card("Final confirmation");
    confirm_card.append(&ui::wrap_label(
        &format!("This is the point of no return: clicking Install now will repartition and format the target disk. Type {CONFIRM_WORD} in capital letters to enable the Install button."),
        &["small", "warn"],
    ));
    confirm_card.append(&confirm_entry);
    confirm_card.append(&summary_status);

    let summary_body = ui::vbox(10);
    summary_body.append(&summary_card);
    summary_body.append(&confirm_card);

    let s_back = ui::flat_button("← Back");
    let start_btn = ui::danger_button("Install now");
    start_btn.set_sensitive(false);
    let mut s_foot = ui::hbox(8);
    s_foot.append(&s_back);
    s_foot.append(&start_btn);
    let summary_page = step_page(
        "Review and confirm",
        "Check every value. Installation begins only after the typed confirmation.",
        &summary_body,
        &s_foot,
    );
    stack.add_named(&summary_page, Some(PAGE_SUMMARY));
    s_back.connect_clicked({
        let stack = stack.clone();
        move |_| {
            stack.set_visible_child_name(PAGE_ACCOUNT);
        }
    });

    // ---------------- Progress ----------------
    let progress_bar = ProgressBar::new();
    progress_bar.set_show_text(true);
    progress_bar.set_text(Some("Waiting to start"));
    progress_bar.set_hexpand(true);

    let progress_step = ui::wrap_label("Not started yet.", &["card-title"]);
    let progress_spinner = gtk4::Spinner::new();
    progress_spinner.set_visible(false);
    let progress_head = ui::hbox(10);
    progress_head.append(&progress_spinner);
    progress_head.append(&progress_step);

    let step_card = ui::vbox(8);
    step_card.add_css_class("card");
    step_card.append(&progress_head);
    step_card.append(&progress_bar);
    let progress_status = ui::wrap_label(
        "Installation has not started. Authorize the privileged installer engine when polkit asks; the engine refuses live or mounted disks.",
        &["small"],
    );
    step_card.append(&progress_status);

    let log_text = log_view();
    let log_scroll = gtk4::ScrolledWindow::new();
    log_scroll.set_hexpand(true);
    log_scroll.set_vexpand(true);
    log_scroll.set_child(Some(&log_text));
    let log_card = card("Installer log");
    log_card.append(&ui::wrap_label(
        "Live output from /usr/bin/horizon-install-engine. The account password is never written to this log.",
        &["small", "dim"],
    ));
    log_card.append(&log_scroll);

    let recovery = ui::wrap_label(recovery_instructions(), &["small", "dim"]);
    let reboot_btn = ui::primary_button("Reboot now");
    reboot_btn.set_visible(false);
    let mut p_foot = ui::hbox(8);
    p_foot.append(&reboot_btn);
    let progress_body = ui::vbox(10);
    progress_body.append(&step_card);
    progress_body.append(&log_card);
    progress_body.append(&recovery);
    let progress_page = step_page("Installing UNIFIED OS", "Do not remove power or the installation media while the installation is running.", &progress_body, &p_foot);
    stack.add_named(&progress_page, Some(PAGE_PROGRESS));
    reboot_btn.connect_clicked(|_| {
        // The engine performs a clean sync; request a normal reboot through systemd.
        let _ = Command::new("/usr/bin/systemctl").arg("reboot").spawn();
    });

    let mut root = Box::new(Orientation::Vertical, 0);
    root.set_hexpand(true);
    root.set_vexpand(true);
    root.append(&stack);
    let (bar, _) = ui::statusbar(&format!(
        "{} — installer front-end (GTK4) · privileged engine: {}",
        brand.version_line(),
        ENGINE_PATH
    ));
    root.append(&bar);
    window.set_child(Some(&root));

    let wizard = Wizard {
        stack,
        locale_combo,
        tz_combo,
        kb_combo,
        devices,
        disk_combo,
        disk_info,
        disk_confirm,
        disk_status,
        hostname,
        fullname,
        username,
        password,
        password2,
        account_status,
        draft: Rc::new(RefCell::new(None)),
        s_disk,
        s_locale,
        s_timezone,
        s_keyboard,
        s_hostname,
        s_user,
        summary_status,
        confirm_entry,
        start_btn,
        progress_bar,
        progress_step,
        progress_status,
        log_view: log_text,
        reboot_btn,
        log_path: format!("/tmp/horizon-installer-{}.log", std::process::id()),
    };
    wizard.show_disk_info();

    // ---------------- Wiring ----------------
    d_back.connect_clicked({
        let w = wizard.clone();
        move |_| {
            w.disk_status.set_text("");
            w.go(PAGE_LOCALE);
        }
    });
    d_next.connect_clicked({
        let w = wizard.clone();
        move |_| {
            validate_disk_and_advance(&w);
        }
    });
    a_back.connect_clicked({
        let w = wizard.clone();
        move |_| {
            w.account_status.set_text("");
            w.go(PAGE_DISK);
        }
    });
    a_next.connect_clicked({
        let w = wizard.clone();
        move |_| {
            validate_account_and_advance(&w);
        }
    });
    wire_wizard(&wizard, &progress_spinner);
    window.present();
}

fn handle_log_line(w: &Wizard, line: &str, done_seen: &mut bool, error_seen: &mut Option<String>) {
    match parse_progress_line(line) {
        Some(ProgressEvent::Step { percent, message }) => {
            w.progress_bar.set_fraction(percent as f64 / 100.0);
            w.progress_bar.set_text(Some(&format!("{percent}%")));
            w.progress_step.set_text(&message);
        }
        Some(ProgressEvent::Error(msg)) => {
            *error_seen = Some(msg.clone());
            w.progress_step.set_text("Installation failed");
            w.progress_status
                .set_text(&format!("The installer engine reported an error: {msg}"));
            w.progress_status.remove_css_class("ok");
            w.progress_status.add_css_class("danger");
        }
        Some(ProgressEvent::Done) => {
            *done_seen = true;
        }
        None => {}
    }
}

fn wire_wizard(w: &Wizard, spinner: &gtk4::Spinner) {
    // Disk selection and confirmation.
    w.disk_combo.connect_changed({
        let w = w.clone();
        move |_| {
            w.disk_status.set_text("");
            w.show_disk_info();
        }
    });
    w.disk_confirm.connect_toggled({
        let w = w.clone();
        move |_| {
            w.disk_status.set_text("");
        }
    });

    w.account_status.set_text("");
    w.summary_status.set_text("");

    // Target disk page: Back / Continue are wired below via connect_disk_page.
    // Account page: Back is handled in connect_account_back; Continue validates.
    w.password2.connect_changed({
        let w = w.clone();
        move |_| {
            w.account_status.set_text("");
        }
    });
    w.username.connect_changed({
        let w = w.clone();
        move |_| {
            w.account_status.set_text("");
        }
    });

    // Confirmation entry enables the install button only for the exact word.
    w.confirm_entry.connect_changed({
        let w = w.clone();
        move |entry| {
            let ok = entry.text().as_str() == CONFIRM_WORD;
            w.start_btn.set_sensitive(ok);
            if !ok {
                w.summary_status.set_text("");
            }
        }
    });

    w.start_btn.connect_clicked({
        let w = w.clone();
        let spinner = spinner.clone();
        move |_| start_install(&w, &spinner)
    });
}

/// Validate the account page fields and move to the summary page. Returns true
/// when the page advanced.
fn validate_account_and_advance(w: &Wizard) -> bool {
    let hostname = match validate_hostname(w.hostname.text().as_str()) {
        Ok(v) => v,
        Err(e) => {
            w.account_status.set_text(&e);
            return false;
        }
    };
    let username = match validate_username(w.username.text().as_str()) {
        Ok(v) => v,
        Err(e) => {
            w.account_status.set_text(&e);
            return false;
        }
    };
    let pw = w.password.text().to_string();
    let pw2 = w.password2.text().to_string();
    if let Err(e) = validate_password(&pw, &username) {
        w.account_status.set_text(&e);
        return false;
    }
    if pw != pw2 {
        w.account_status.set_text("The two passwords do not match.");
        return false;
    }
    let fullname = w.fullname.text().trim().to_string();
    if fullname.chars().any(|c| c == '\n' || c == '\r' || c == '\0' || c == ':') {
        w.account_status.set_text("Full name must be a single line without ':' characters.");
        return false;
    }
    if fullname.chars().count() > 80 {
        w.account_status.set_text("Full name must be 80 characters or fewer.");
        return false;
    }
    let locale = w
        .locale_combo
        .active_id()
        .map(|s| s.to_string())
        .unwrap_or_else(|| "en_US.UTF-8".to_string());
    let timezone = w
        .tz_combo
        .active_id()
        .map(|s| s.to_string())
        .unwrap_or_else(|| "UTC".to_string());
    let keyboard = w
        .kb_combo
        .active_id()
        .map(|s| s.to_string())
        .unwrap_or_else(|| "us".to_string());
    let cfg = InstallConfig {
        target: String::new(),
        hostname,
        username,
        fullname,
        password: pw,
        locale,
        timezone,
        keyboard,
    };
    // The target disk is selected on the previous page; fill it from the combo.
    let device = match w.selected_device() {
        Some(d) => d,
        None => {
            w.account_status.set_text("No target disk is selected. Go back and choose a disk.");
            return false;
        }
    };
    let mut cfg = cfg;
    cfg.target = device.path;
    w.fill_summary(&cfg);
    *w.draft.borrow_mut() = Some(cfg);
    w.account_status.set_text("");
    w.confirm_entry.set_text("");
    w.start_btn.set_sensitive(false);
    w.summary_status.set_text("");
    w.go(PAGE_SUMMARY);
    true
}

/// Validate the disk page fields and move to the account page. Returns true
/// when the page advanced.
fn validate_disk_and_advance(w: &Wizard) -> bool {
    let device = match w.selected_device() {
        Some(d) => d,
        None => {
            w.disk_status.set_text("No installable disk was found. Create or attach a disk (25 GB or larger recommended) and reopen the installer.");
            return false;
        }
    };
    if device.mounted {
        w.disk_status.set_text(&format!(
            "{} is currently mounted. The installer refuses to erase a mounted disk; unmount it and reopen the installer.",
            device.path
        ));
        return false;
    }
    if device.size_bytes < MIN_DISK_BYTES {
        w.disk_status.set_text(&format!(
            "{} is too small ({}). At least {} is required.",
            device.path,
            ui::human_size(device.size_bytes),
            ui::human_size(MIN_DISK_BYTES)
        ));
        return false;
    }
    if !w.disk_confirm.is_active() {
        w.disk_status.set_text("Tick the erase confirmation to continue. All partitions and data on the selected disk will be destroyed.");
        return false;
    }
    w.disk_status.set_text("");
    w.go(PAGE_ACCOUNT);
    true
}

fn start_install(w: &Wizard, spinner: &gtk4::Spinner) {
    let cfg = match w.draft.borrow().clone() {
        Some(c) if !c.target.is_empty() => c,
        _ => {
            w.summary_status.set_text("No installation summary is available. Go back and complete the previous steps.");
            return;
        }
    };
    if !Path::new(ENGINE_PATH).exists() {
        w.summary_status.set_text(&format!(
            "The installer engine {ENGINE_PATH} is not present in this image. Installation cannot start."
        ));
        return;
    }
    if !Path::new(PKEXEC_PATH).exists() {
        w.summary_status.set_text(&format!(
            "pkexec ({PKEXEC_PATH}) is not available, so the installer cannot request administrator authorization."
        ));
        return;
    }

    // The engine writes the log file itself (from --log) so that stdout/stderr of
    // pkexec are kept separate; pkexec diagnostics go to <log>.err.
    let log_path = w.log_path.clone();
    let err_path = format!("{log_path}.err");
    let _ = std::fs::remove_file(&log_path);
    let _ = std::fs::remove_file(&err_path);
    let stderr_file = match File::create(&err_path) {
        Ok(f) => f,
        Err(e) => {
            w.summary_status.set_text(&format!("Could not create the installer log file: {e}"));
            return;
        }
    };

    let mut cmd = Command::new(PKEXEC_PATH);
    cmd.arg(ENGINE_PATH)
        .args(cfg.engine_args(&log_path))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::from(stderr_file));

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            w.summary_status.set_text(&format!("Could not start pkexec: {e}"));
            return;
        }
    };

    // Password goes over stdin only; it is never put on a command line or logged.
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(cfg.password.as_bytes());
        let _ = stdin.write_all(b"\n");
    }

    let engine_result: Arc<Mutex<Option<Result<(), String>>>> = Arc::new(Mutex::new(None));
    let result_slot = engine_result.clone();
    std::thread::spawn(move || {
        let res = match child.wait() {
            Ok(status) if status.success() => Ok(()),
            Ok(status) => Err(match status.code() {
                Some(126) => "Authorization failed or was denied (pkexec exit code 126).".to_string(),
                Some(127) => "Authorization was dismissed or was not obtained (pkexec exit code 127).".to_string(),
                Some(code) => format!("The installer engine exited with status {code}. See the log below."),
                None => "The installer engine was terminated by a signal. See the log below.".to_string(),
            }),
            Err(e) => Err(format!("Could not wait for the installer engine: {e}")),
        };
        if let Ok(mut slot) = result_slot.lock() {
            *slot = Some(res);
        }
    });

    // The password is no longer needed in the GUI after being handed to pkexec.
    if let Some(d) = w.draft.borrow_mut().as_mut() {
        d.password.clear();
    }
    w.password.set_text("");
    w.password2.set_text("");

    w.go(PAGE_PROGRESS);
    w.reboot_btn.set_visible(false);
    w.progress_bar.set_fraction(0.0);
    w.progress_bar.set_text(Some("0%"));
    w.progress_step.set_text("Waiting for authorization...");
    w.progress_status.remove_css_class("ok");
    w.progress_status.remove_css_class("danger");
    w.progress_status.set_text(
        "Approve the polkit prompt to let the installer prepare the disk. The engine refuses live or mounted disks and verifies the target again.",
    );
    w.log_view.buffer().set_text("");
    spinner.set_visible(true);
    spinner.start();

    let w = w.clone();
    let spinner = spinner.clone();
    let log_path = w.log_path.clone();
    let err_path = format!("{log_path}.err");
    let offset = Rc::new(RefCell::new(0u64));
    let line_buf: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let done_seen = Rc::new(RefCell::new(false));
    let error_seen: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let finished = Rc::new(RefCell::new(false));

    glib::timeout_add_local(Duration::from_millis(300), move || {
        use std::io::{Read, Seek, SeekFrom};

        if *finished.borrow() {
            return glib::ControlFlow::Break;
        }

        let mut chunk = String::new();
        if let Ok(mut f) = File::open(&log_path) {
            let len = f.metadata().map(|m| m.len()).unwrap_or(0);
            let mut off = *offset.borrow();
            if len < off {
                // The log was truncated or replaced; restart from the beginning.
                off = 0;
                line_buf.borrow_mut().clear();
            }
            if len > off && f.seek(SeekFrom::Start(off)).is_ok() {
                let mut buf = Vec::new();
                let _ = f.take(len - off).read_to_end(&mut buf);
                off += buf.len() as u64;
                *offset.borrow_mut() = off;
                chunk = String::from_utf8_lossy(&buf).to_string();
            }
        }
        if !chunk.is_empty() {
            {
                let mut tb = w.log_view.buffer();
                let mut end = tb.end_iter();
                tb.insert(&mut end, &chunk);
            }
            let mut lb = line_buf.borrow_mut();
            lb.push_str(&chunk);
            while let Some(pos) = lb.find('\n') {
                let line: String = lb[..pos].trim_end_matches('\r').to_string();
                lb.drain(..=pos);
                handle_log_line(&w, &line, &mut done_seen.borrow_mut(), &mut error_seen.borrow_mut());
            }
        }

        let outcome = engine_result.lock().ok().and_then(|g| g.clone());
        if let Some(res) = outcome {
            // Process any final line the engine wrote without a trailing newline.
            let rest = line_buf.borrow().clone();
            if !rest.trim().is_empty() {
                handle_log_line(&w, rest.trim(), &mut done_seen.borrow_mut(), &mut error_seen.borrow_mut());
            }
            line_buf.borrow_mut().clear();

            spinner.stop();
            spinner.set_visible(false);
            w.reboot_btn.set_visible(true);

            let success = res.is_ok() && *done_seen.borrow();
            if success {
                w.progress_bar.set_fraction(1.0);
                w.progress_bar.set_text(Some("100%"));
                w.progress_step.set_text("Installation finished");
                w.progress_status.set_text(
                    "Installation finished successfully. Remove the installation media, then choose Reboot now and start the computer from the installed disk.",
                );
                w.progress_status.remove_css_class("danger");
                w.progress_status.add_css_class("ok");
            } else {
                // pkexec may have refused to start the engine; show its diagnostic
                // message in the log and in the failure summary.
                let stderr_text = std::fs::read_to_string(&err_path).unwrap_or_default();
                let stderr_trim = stderr_text.trim().to_string();
                let stderr_note = if stderr_trim.is_empty() {
                    String::new()
                } else {
                    {
                        let mut tb = w.log_view.buffer();
                        let mut end = tb.end_iter();
                        tb.insert(&mut end, &format!("\n[pkexec stderr]\n{stderr_trim}\n"));
                    }
                    format!(" (pkexec: {stderr_trim})")
                };
                let msg = if let Err(e) = &res {
                    format!("{e}{stderr_note}")
                } else if let Some(m) = error_seen.borrow().clone() {
                    format!("The installer engine reported an error: {m}")
                } else {
                    format!("The installer engine exited without completing the final DONE step.{stderr_note} Review the log below.")
                };
                w.progress_step.set_text("Installation did not complete");
                w.progress_status.set_text(&format!(
                    "{msg} Review the log and recovery instructions below, then reboot and retry or choose another target disk."
                ));
                w.progress_status.remove_css_class("ok");
                w.progress_status.add_css_class("danger");
            }
            *finished.borrow_mut() = true;
            return glib::ControlFlow::Break;
        }
        glib::ControlFlow::Continue
    });
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.Installer")
        .build();
    app.connect_activate(|app| build_ui(app));
    horizon_desktop::run_app(&app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_step_error_and_done_markers() {
        assert_eq!(
            parse_progress_line("STEP|25|Creating partition table"),
            Some(ProgressEvent::Step { percent: 25, message: "Creating partition table".to_string() })
        );
        assert_eq!(
            parse_progress_line("STEP|100|Installation finished"),
            Some(ProgressEvent::Step { percent: 100, message: "Installation finished".to_string() })
        );
        assert_eq!(
            parse_progress_line("ERROR|target disk is mounted"),
            Some(ProgressEvent::Error("target disk is mounted".to_string()))
        );
        assert_eq!(parse_progress_line("DONE"), Some(ProgressEvent::Done));
        assert_eq!(parse_progress_line("  DONE  "), Some(ProgressEvent::Done));
    }

    #[test]
    fn ignores_plain_or_malformed_lines() {
        assert_eq!(parse_progress_line("+ rsync -a / /target"), None);
        assert_eq!(parse_progress_line("STEP|101|over range"), None);
        assert_eq!(parse_progress_line("STEP|abc|bad percent"), None);
        assert_eq!(parse_progress_line("STEP|50"), None);
        assert_eq!(parse_progress_line(""), None);
        assert_eq!(parse_progress_line("ERROR|"), Some(ProgressEvent::Error(String::new())));
        assert_eq!(parse_progress_line("DONE extra"), None);
    }

    #[test]
    fn username_rules_reject_unsafe_names() {
        assert_eq!(validate_username("  alex ").unwrap(), "alex");
        assert_eq!(validate_username("alex_2").unwrap(), "alex_2");
        assert!(validate_username("").is_err());
        assert!(validate_username("Alex").is_err());
        assert!(validate_username("1alex").is_err());
        assert!(validate_username("alex smith").is_err());
        assert!(validate_username("alex;rm").is_err());
        assert!(validate_username("root").is_err());
        assert!(validate_username("greeter").is_err());
        assert!(validate_username(&"a".repeat(33)).is_err());
    }

    #[test]
    fn hostname_rules_are_strict() {
        assert_eq!(validate_hostname("unified-os").unwrap(), "unified-os");
        assert_eq!(validate_hostname("os2").unwrap(), "os2");
        assert!(validate_hostname("").is_err());
        assert!(validate_hostname("-bad").is_err());
        assert!(validate_hostname("bad-").is_err());
        assert!(validate_hostname("Bad").is_err());
        assert!(validate_hostname("bad_name").is_err());
        assert!(validate_hostname("12345").is_err());
        assert!(validate_hostname(&"a".repeat(64)).is_err());
    }

    #[test]
    fn password_rules_require_length_and_mixed_classes() {
        assert!(validate_password("correct-horse-9", "alex").is_ok());
        assert!(validate_password("short1", "alex").is_err());
        assert!(validate_password("alllettersonly", "alex").is_err());
        assert!(validate_password("1234567890", "alex").is_err());
        assert!(validate_password("alex-password", "alex").is_err());
        assert!(validate_password("line\nbreak9", "alex").is_err());
        assert!(validate_password("", "alex").is_err());
    }

    #[test]
    fn engine_args_never_include_the_password() {
        let cfg = InstallConfig {
            target: "/dev/vda".to_string(),
            hostname: "unified-os".to_string(),
            username: "alex".to_string(),
            fullname: "Alex Example".to_string(),
            password: "S3cret-passw0rd!".to_string(),
            locale: "en_US.UTF-8".to_string(),
            timezone: "UTC".to_string(),
            keyboard: "us".to_string(),
        };
        let args = cfg.engine_args("/tmp/horizon-installer-42.log");
        assert!(args.iter().all(|a| !a.contains(&cfg.password)));
        assert!(args.windows(2).any(|w| w[0] == "--target" && w[1] == "/dev/vda"));
        assert!(args.windows(2).any(|w| w[0] == "--log" && w[1] == "/tmp/horizon-installer-42.log"));
    }
}
