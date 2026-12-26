//! Small widget helpers shared by all first-party GTK4 applications.

use gtk4::prelude::*;
use gtk4::{Align, Box, Button, Label, Orientation, ScrolledWindow};

pub fn label(text: &str, classes: &[&str]) -> Label {
    let l = Label::new(Some(text));
    l.set_halign(Align::Start);
    l.set_xalign(0.0);
    for c in classes {
        l.add_css_class(c);
    }
    l
}

pub fn wrap_label(text: &str, classes: &[&str]) -> Label {
    let l = label(text, classes);
    l.set_wrap(true);
    l.set_hexpand(true);
    l
}

pub fn h1(text: &str) -> Label {
    label(text, &["h1"])
}

pub fn h2(text: &str) -> Label {
    label(text, &["h2"])
}

pub fn subtitle(text: &str) -> Label {
    wrap_label(text, &["subtitle"])
}

pub fn dim(text: &str) -> Label {
    wrap_label(text, &["dim"])
}

pub fn mono(text: &str) -> Label {
    let l = label(text, &["mono"]);
    l.set_selectable(true);
    l.set_wrap(true);
    l
}

pub fn button(text: &str, classes: &[&str]) -> Button {
    let b = Button::with_label(text);
    for c in classes {
        b.add_css_class(c);
    }
    b
}

pub fn primary_button(text: &str) -> Button {
    button(text, &["primary-btn"])
}

pub fn danger_button(text: &str) -> Button {
    button(text, &["danger-btn"])
}

pub fn flat_button(text: &str) -> Button {
    button(text, &["flat-btn"])
}

pub fn text_button(text: &str) -> Button {
    button(text, &["text-btn"])
}

pub fn icon_button(icon: &str, tooltip: &str) -> Button {
    let b = Button::from_icon_name(icon);
    b.add_css_class("text-btn");
    b.set_tooltip_text(Some(tooltip));
    b
}

/// Horizontal row box with consistent spacing.
pub fn hbox(spacing: i32) -> Box {
    Box::new(Orientation::Horizontal, spacing)
}

/// Vertical box with consistent spacing.
pub fn vbox(spacing: i32) -> Box {
    Box::new(Orientation::Vertical, spacing)
}

/// A card container with padding, used for grouped content.
pub fn card(child: &impl IsA<gtk4::Widget>) -> Box {
    let b = Box::new(Orientation::Vertical, 6);
    b.add_css_class("card");
    b.append(child);
    b
}

/// Scrolled container that expands to fill available space.
pub fn scrolled(child: &impl IsA<gtk4::Widget>) -> ScrolledWindow {
    let sw = ScrolledWindow::new();
    sw.set_hexpand(true);
    sw.set_vexpand(true);
    sw.set_child(Some(child));
    sw
}

/// Standard page: header (eyebrow, title, subtitle) on top and a content widget
/// filling the remaining space. Returns the root box.
pub fn page(eyebrow: &str, title: &str, subtitle_text: &str, content: &impl IsA<gtk4::Widget>) -> Box {
    let root = Box::new(Orientation::Vertical, 0);
    root.add_css_class("page-root");

    let header = Box::new(Orientation::Vertical, 4);
    header.add_css_class("page-header");
    header.append(&label(eyebrow, &["eyebrow"]));
    header.append(&h1(title));
    if !subtitle_text.is_empty() {
        header.append(&subtitle(subtitle_text));
    }
    root.append(&header);

    let holder = Box::new(Orientation::Vertical, 0);
    holder.set_margin_top(6);
    holder.set_margin_bottom(14);
    holder.set_margin_start(20);
    holder.set_margin_end(20);
    holder.set_hexpand(true);
    holder.set_vexpand(true);
    holder.append(content);
    root.append(&holder);
    root
}

/// A key/value information row.
pub fn kv_row(key: &str, value: &str) -> Box {
    let row = Box::new(Orientation::Horizontal, 16);
    row.add_css_class("row");
    let k = label(key, &["dim"]);
    k.set_size_request(220, -1);
    let v = wrap_label(value, &[]);
    v.set_selectable(true);
    row.append(&k);
    row.append(&v);
    row
}

/// A full-width status bar at the bottom of an application window.
pub fn statusbar(text: &str) -> (Box, Label) {
    let bar = Box::new(Orientation::Horizontal, 8);
    bar.add_css_class("statusbar");
    let l = label(text, &["small"]);
    l.set_hexpand(true);
    l.set_wrap(true);
    bar.append(&l);
    (bar, l)
}

/// Build an application window with the standard title, size and CSS applied.
pub fn app_window(app: &gtk4::Application, title: &str, width: i32, height: i32) -> gtk4::ApplicationWindow {
    let window = gtk4::ApplicationWindow::new(app);
    window.set_title(Some(title));
    window.set_default_size(width, height);
    window.set_size_request(420, 320);
    window
}

/// Human-readable file size from a byte count (binary units).
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut idx = 0usize;
    while value >= 1024.0 && idx < UNITS.len() - 1 {
        value /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{} {}", bytes, UNITS[0])
    } else {
        format!("{:.1} {}", value, UNITS[idx])
    }
}

/// Human-readable size from a KiB count.
pub fn human_kib(kib: u64) -> String {
    human_size(kib.saturating_mul(1024))
}

/// Format seconds as a compact d/h/m/s duration.
pub fn human_duration(total_secs: u64) -> String {
    let d = total_secs / 86_400;
    let h = (total_secs % 86_400) / 3_600;
    let m = (total_secs % 3_600) / 60;
    let s = total_secs % 60;
    if d > 0 {
        format!("{d}d {h}h {m}m")
    } else if h > 0 {
        format!("{h}h {m}m")
    } else if m > 0 {
        format!("{m}m {s}s")
    } else {
        format!("{s}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_sizes_are_readable() {
        assert_eq!(human_size(0), "0 B");
        assert_eq!(human_size(1023), "1023 B");
        assert_eq!(human_size(1024), "1.0 KiB");
        assert_eq!(human_size(1536), "1.5 KiB");
        assert_eq!(human_size(2 * 1024 * 1024 * 1024), "2.0 GiB");
        assert_eq!(human_kib(2048), "2.0 MiB");
    }

    #[test]
    fn durations_are_compact() {
        assert_eq!(human_duration(45), "45s");
        assert_eq!(human_duration(125), "2m 5s");
        assert_eq!(human_duration(3 * 3600 + 2 * 60), "3h 2m");
        assert_eq!(human_duration(86400 + 3600), "1d 1h 0m");
    }
}
