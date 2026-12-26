//! Terminal — built-in command console. Each entered line is executed with
//! /bin/sh in the current working directory and its combined output is shown here.
//! This is a non-interactive command console (no PTY); interactive full-screen
//! programs are not supported.

use gtk4::prelude::*;
use gtk4::{Application, Box, Entry, Orientation, TextView};
use horizon_desktop::branding;
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

fn home_dir() -> PathBuf {
    std::env::var("HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("/"))
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.Terminal")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let brand = branding::load_branding();
        let window = ui::app_window(app, "Terminal — UNIFIED OS", 860, 560);

        let output = TextView::new();
        output.set_editable(false);
        output.set_cursor_visible(false);
        output.set_monospace(true);
        output.set_wrap_mode(gtk4::WrapMode::WordChar);
        output.add_css_class("text-area");
        output.set_top_margin(10);
        output.set_bottom_margin(10);
        output.set_left_margin(12);
        output.set_right_margin(12);

        let banner = format!(
            "{} — built-in command console (non-interactive /bin/sh)\nType 'help' for built-in commands. 'cd <dir>' changes directory; 'clear' clears the screen; 'exit' closes the window.\n\n",
            brand.version_line()
        );
        output.buffer().set_text(&banner);

        let prompt = Entry::new();
        prompt.set_placeholder_text(Some("Enter a command…"));
        prompt.add_css_class("entry-field");
        prompt.set_hexpand(true);

        let cwd = Rc::new(RefCell::new(home_dir()));

        let output_c = output.clone();
        let prompt_click = prompt.clone();
        prompt.connect_activate(move |entry| {
            let line = entry.text().to_string();
            entry.set_text("");
            let buf = output_c.buffer();
            let dir = cwd.borrow().clone();
            let shown_dir = if dir == home_dir() { "~".to_string() } else { dir.display().to_string() };
            buf.set_text(&format!("{}", buf.text(&buf.start_iter(), &buf.end_iter(), false)));
            let current = buf.text(&buf.start_iter(), &buf.end_iter(), false).to_string();
            let cmd = line.trim().to_string();
            let mut append = format!("\nuser@unified-os:{shown_dir}$ {cmd}\n");
            if cmd.is_empty() {
                // just redraw prompt
            } else if cmd == "clear" {
                buf.set_text("");
                return;
            } else if cmd == "exit" {
                std::process::exit(0);
            } else if cmd == "help" {
                append.push_str("Built-in commands:\n  cd [dir]   change directory (no argument: home)\n  clear      clear the console\n  pwd        print working directory\n  exit       close the terminal\nEverything else is run via /bin/sh -c in the current directory.\n");
            } else if cmd == "pwd" {
                append.push_str(&format!("{}\n", dir.display()));
            } else if cmd == "cd" || cmd.starts_with("cd ") {
                let target = cmd.strip_prefix("cd").unwrap_or("").trim();
                let next = if target.is_empty() {
                    home_dir()
                } else if target == "-" || target == "~" {
                    home_dir()
                } else if let Some(rest) = target.strip_prefix("~/") {
                    home_dir().join(rest)
                } else {
                    let p = PathBuf::from(target);
                    if p.is_absolute() { p } else { dir.join(p) }
                };
                if next.is_dir() {
                    *cwd.borrow_mut() = next;
                } else {
                    append.push_str(&format!("cd: not a directory: {target}\n"));
                }
            } else {
                match std::process::Command::new("/bin/sh")
                    .arg("-c")
                    .arg(&cmd)
                    .current_dir(&dir)
                    .output()
                {
                    Ok(out) => {
                        let mut text = String::from_utf8_lossy(&out.stdout).to_string();
                        let err = String::from_utf8_lossy(&out.stderr);
                        if !err.is_empty() {
                            if !text.is_empty() && !text.ends_with('\n') {
                                text.push('\n');
                            }
                            text.push_str(&err);
                        }
                        if text.is_empty() {
                            let code = out.status.code().unwrap_or(-1);
                            if code != 0 {
                                append.push_str(&format!("[exit status {code}]\n"));
                            }
                        } else {
                            append.push_str(&text);
                            if !text.ends_with('\n') {
                                append.push('\n');
                            }
                            let code = out.status.code().unwrap_or(-1);
                            if code != 0 {
                                append.push_str(&format!("[exit status {code}]\n"));
                            }
                        }
                    }
                    Err(e) => append.push_str(&format!("failed to run /bin/sh: {e}\n")),
                }
            }
            let new_text = format!("{}{}", current, append);
            buf.set_text(&new_text);
            let mut end = buf.end_iter();
            output_c.scroll_to_iter(&mut end, 0.0, false, 0.0, 0.0);
            prompt_click.grab_focus();
        });

        let toolbar = ui::hbox(8);
        toolbar.set_margin_top(8);
        toolbar.set_margin_start(12);
        toolbar.set_margin_end(12);
        toolbar.set_margin_bottom(6);
        toolbar.append(&ui::label("Command console — input is not echoed by a TTY; output is captured after each command completes.", &["small"]));
        let clear_btn = ui::flat_button("Clear");
        let clear_output = output.clone();
        clear_btn.connect_clicked(move |_| clear_output.buffer().set_text(""));
        toolbar.append(&clear_btn);

        let input_row = ui::hbox(8);
        input_row.set_margin_top(6);
        input_row.set_margin_bottom(10);
        input_row.set_margin_start(12);
        input_row.set_margin_end(12);
        input_row.append(&ui::label("$", &["mono", "accent"]));
        input_row.append(&prompt);

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&toolbar);
        root.append(&scrolled_text(&output));
        root.append(&input_row);
        window.set_child(Some(&root));
        gtk4::prelude::GtkWindowExt::set_focus(&window, Some(&prompt));
        window.present();
    });

    horizon_desktop::run_app(&app);
}

fn scrolled_text(view: &TextView) -> gtk4::ScrolledWindow {
    let sw = gtk4::ScrolledWindow::new();
    sw.set_hexpand(true);
    sw.set_vexpand(true);
    sw.set_child(Some(view));
    sw
}
