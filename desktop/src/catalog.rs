//! Registry of first-party UNIFIED OS applications. This is the single source of
//! truth used by the shell launcher/dock, the Application Center, and tests.

use std::process::{Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppEntry {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub icon: &'static str,
    pub command: &'static str,
    pub category: &'static str,
    pub desktop_id: &'static str,
    pub dock: bool,
}

pub static APPS: &[AppEntry] = &[
    AppEntry {
        id: "files",
        name: "Files",
        description: "Browse files, folders and removable storage",
        icon: "system-file-manager",
        command: "/usr/bin/horizon-files",
        category: "Accessories",
        desktop_id: "org.unifiedos.Files.desktop",
        dock: true,
    },
    AppEntry {
        id: "terminal",
        name: "Terminal",
        description: "Run shell commands in a built-in command console",
        icon: "utilities-terminal",
        command: "/usr/bin/horizon-terminal",
        category: "Accessories",
        desktop_id: "org.unifiedos.Terminal.desktop",
        dock: true,
    },
    AppEntry {
        id: "editor",
        name: "Text Editor",
        description: "Edit plain text and source files",
        icon: "accessories-text-editor",
        command: "/usr/bin/horizon-editor",
        category: "Accessories",
        desktop_id: "org.unifiedos.Editor.desktop",
        dock: true,
    },
    AppEntry {
        id: "viewer",
        name: "Image Viewer",
        description: "View PNG, JPEG, WebP and SVG images",
        icon: "image-x-generic",
        command: "/usr/bin/horizon-viewer",
        category: "Graphics",
        desktop_id: "org.unifiedos.Viewer.desktop",
        dock: true,
    },
    AppEntry {
        id: "archive",
        name: "Archive Manager",
        description: "List, create and extract zip, tar and 7z archives",
        icon: "package-x-generic",
        command: "/usr/bin/horizon-archive",
        category: "Accessories",
        desktop_id: "org.unifiedos.Archive.desktop",
        dock: true,
    },
    AppEntry {
        id: "browser",
        name: "Browser",
        description: "Start page and launcher for Firefox ESR",
        icon: "web-browser",
        command: "/usr/bin/horizon-browser",
        category: "Internet",
        desktop_id: "org.unifiedos.Browser.desktop",
        dock: true,
    },
    AppEntry {
        id: "appcenter",
        name: "Application Center",
        description: "Install, remove and update software with APT",
        icon: "system-software-install",
        command: "/usr/bin/horizon-appcenter",
        category: "System",
        desktop_id: "org.unifiedos.AppCenter.desktop",
        dock: true,
    },
    AppEntry {
        id: "compat",
        name: "Compatibility Center",
        description: "Windows (Wine) compatibility and mobile preview",
        icon: "applications-engineering",
        command: "/usr/bin/horizon-compat",
        category: "System",
        desktop_id: "org.unifiedos.Compat.desktop",
        dock: true,
    },
    AppEntry {
        id: "taskman",
        name: "Task Manager",
        description: "Processes with PSS/RSS memory and CPU usage",
        icon: "utilities-system-monitor",
        command: "/usr/bin/horizon-taskman",
        category: "System",
        desktop_id: "org.unifiedos.TaskManager.desktop",
        dock: true,
    },
    AppEntry {
        id: "sysinfo",
        name: "System Information",
        description: "OS, kernel, hardware, storage and network details",
        icon: "computer",
        command: "/usr/bin/horizon-sysinfo",
        category: "System",
        desktop_id: "org.unifiedos.SystemInfo.desktop",
        dock: true,
    },
    AppEntry {
        id: "diagnostics",
        name: "Diagnostics Center",
        description: "System, boot, hardware, resource and error views with export",
        icon: "utilities-system-monitor",
        command: "/usr/bin/horizon-diagnostics",
        category: "System",
        desktop_id: "org.unifiedos.Diagnostics.desktop",
        dock: true,
    },
    AppEntry {
        id: "settings",
        name: "Settings",
        description: "Appearance, performance mode, display and system options",
        icon: "emblem-system",
        command: "/usr/bin/horizon-settings",
        category: "System",
        desktop_id: "org.unifiedos.Settings.desktop",
        dock: true,
    },
    AppEntry {
        id: "installer",
        name: "Install UNIFIED OS",
        description: "Install UNIFIED OS to a disk (live image)",
        icon: "drive-harddisk",
        command: "/usr/bin/horizon-installer",
        category: "System",
        desktop_id: "org.unifiedos.Installer.desktop",
        dock: false,
    },
    AppEntry {
        id: "spotlight",
        name: "Gleam Spotlight",
        description: "Search apps, files and a built-in calculator",
        icon: "system-search",
        command: "/usr/bin/horizon-spotlight",
        category: "Accessories",
        desktop_id: "org.unifiedos.Spotlight.desktop",
        dock: false,
    },
    AppEntry {
        id: "clipboard",
        name: "Clipboard History",
        description: "Browse and copy recent clipboard entries",
        icon: "edit-paste",
        command: "/usr/bin/horizon-clipboard",
        category: "Accessories",
        desktop_id: "org.unifiedos.Clipboard.desktop",
        dock: false,
    },
    AppEntry {
        id: "health",
        name: "Flex & Health",
        description: "Memory, swap, boot time, hardware tier and Auto-Repair",
        icon: "utilities-system-monitor",
        command: "/usr/bin/horizon-health",
        category: "System",
        desktop_id: "org.unifiedos.Health.desktop",
        dock: false,
    },
    AppEntry {
        id: "webapps",
        name: "Web Apps",
        description: "Turn any website into a standalone launcher",
        icon: "web-browser",
        command: "/usr/bin/horizon-webapps",
        category: "Internet",
        desktop_id: "org.unifiedos.WebApps.desktop",
        dock: false,
    },
    AppEntry {
        id: "wallpaper",
        name: "Wallpaper Studio",
        description: "Choose gradients or static 4K wallpapers",
        icon: "preferences-desktop-wallpaper",
        command: "/usr/bin/horizon-wallpaper",
        category: "Graphics",
        desktop_id: "org.unifiedos.Wallpaper.desktop",
        dock: false,
    },
    AppEntry {
        id: "welcome",
        name: "Welcome",
        description: "First-boot guide and optional starter packs",
        icon: "help-about",
        command: "/usr/bin/horizon-welcome",
        category: "System",
        desktop_id: "org.unifiedos.Welcome.desktop",
        dock: false,
    },
    AppEntry {
        id: "filehandler",
        name: "Open With UNIFIED OS",
        description: "Open files by type with the right built-in app",
        icon: "system-run",
        command: "/usr/bin/horizon-file-handler",
        category: "System",
        desktop_id: "org.unifiedos.FileHandler.desktop",
        dock: false,
    },
];

pub fn find(id: &str) -> Option<&'static AppEntry> {
    APPS.iter().find(|a| a.id == id)
}

pub fn dock_apps() -> Vec<&'static AppEntry> {
    APPS.iter().filter(|a| a.dock).collect()
}

pub fn categories() -> Vec<&'static str> {
    let mut cats: Vec<&'static str> = Vec::new();
    for app in APPS {
        if !cats.contains(&app.category) {
            cats.push(app.category);
        }
    }
    cats
}

/// Filter catalog entries by a case-insensitive substring of name, description or
/// category. An empty query returns every app.
pub fn search(query: &str) -> Vec<&'static AppEntry> {
    let q = query.trim().to_lowercase();
    APPS.iter()
        .filter(|a| {
            q.is_empty()
                || a.name.to_lowercase().contains(&q)
                || a.description.to_lowercase().contains(&q)
                || a.category.to_lowercase().contains(&q)
        })
        .collect()
}

/// Launch a command line detached from the current process (no inherited stdio).
pub fn launch_command(command_line: &str) -> bool {
    Command::new("sh")
        .arg("-c")
        .arg(command_line)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

pub fn launch_app(app: &AppEntry) -> bool {
    launch_command(app.command)
}

/// Terminal command used by a .desktop Exec line: `%u`/`%f` style field codes are
/// stripped by callers; this helper only validates that a desktop Exec line points
/// at an installed absolute binary.
pub fn exec_binary(exec: &str) -> Option<String> {
    let first = exec.split_whitespace().next()?;
    if first.starts_with('/') {
        Some(first.trim_matches('"').to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_unique_ids_and_absolute_commands() {
        let mut ids: Vec<&str> = APPS.iter().map(|a| a.id).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n, "duplicate catalog id");
        for app in APPS {
            assert!(app.command.starts_with("/usr/bin/horizon-"), "{}", app.id);
            assert!(app.desktop_id.ends_with(".desktop"), "{}", app.id);
            assert!(!app.name.is_empty());
        }
    }

    #[test]
    fn search_matches_name_description_and_category() {
        assert!(search("term").iter().any(|a| a.id == "terminal"));
        assert!(search("WINE").iter().any(|a| a.id == "compat"));
        assert!(search("").len() == APPS.len());
        assert!(search("zzzz-no-match").is_empty());
    }

    #[test]
    fn required_apps_are_present() {
        for id in [
            "files", "settings", "taskman", "terminal", "editor", "viewer", "browser",
            "archive", "sysinfo", "appcenter", "compat", "diagnostics", "installer",
            "spotlight", "clipboard", "health", "webapps", "wallpaper", "welcome", "filehandler",
        ] {
            assert!(find(id).is_some(), "missing app {id}");
        }
    }
}
