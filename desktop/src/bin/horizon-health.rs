//! Gleam Flex & Health Card — live memory, swap, boot time, CPU and hardware tier
//! with one-click Copy Flex Stats and Auto-Repair. 0 MB when closed.

use gtk4::prelude::*;
use gtk4::{Application, Box, Orientation, TextView};
use std::cell::RefCell;
use std::rc::Rc;
use horizon_desktop::extras;
use horizon_desktop::sys;
use horizon_desktop::theme;
use horizon_desktop::ui;

fn tier_now() -> String {
    if let Some(t) = sys::read_trim("/run/unifiedos/tier") {
        if !t.is_empty() {
            return t;
        }
    }
    let mem = sys::meminfo();
    let is_vm = sys::run_capture("systemd-detect-virt", &["--vm", "--quiet"]).is_some()
        && sys::run_capture("systemd-detect-virt", &["--vm", "--quiet"])
            .map(|s| s.trim().is_empty())
            .unwrap_or(false);
    extras::detect_tier(mem.total_kb, is_vm, false).to_string()
}

fn build_report() -> String {
    let mem = sys::meminfo();
    let (l1, l5, l15) = sys::loadavg();
    let uptime = sys::uptime_secs();
    let boot_secs = sys::read_trim("/proc/uptime")
        .and_then(|s| s.split_whitespace().next().and_then(|v| v.parse::<f64>().ok()))
        .unwrap_or(0.0);
    let _ = boot_secs;
    let (pss, rss, count) = sys::process_totals();
    let mut out = String::new();
    out.push_str(&format!("{} ({})\n", sys::pretty_name(), sys::kernel_version()));
    out.push_str(&format!("Hardware tier: {}\n", tier_now()));
    out.push_str(&format!("Uptime: {}\n", ui::human_duration(uptime)));
    out.push_str(&format!("Load average: {} {} {}\n", l1, l5, l15));
    out.push_str(&format!(
        "Memory: total {} | used {} | available {} | cache {}\n",
        ui::human_kib(mem.total_kb),
        ui::human_kib(mem.used_kb()),
        ui::human_kib(mem.available_kb),
        ui::human_kib(mem.cache_kb()),
    ));
    out.push_str(&format!(
        "Swap: used {} of {}\n",
        ui::human_kib(mem.swap_used_kb()),
        ui::human_kib(mem.swap_total_kb),
    ));
    out.push_str(&format!(
        "Processes: {count} | sum PSS {} | sum RSS {}\n",
        ui::human_kib(pss),
        ui::human_kib(rss),
    ));
    out.push_str(&format!("CPU: {} ({} cores)\n", sys::cpu_model(), sys::cpu_cores()));
    out.push_str(&format!("Firmware: {}\n", sys::firmware_mode()));
    if let Some(z) = sys::run_capture("zramctl", &["--noheadings", "--bytes"]) {
        let z = z.trim();
        if z.is_empty() {
            out.push_str("ZRAM: not active\n");
        } else {
            out.push_str(&format!("ZRAM: {}\n", z.replace('\n', " ; ")));
        }
    } else {
        out.push_str("ZRAM: zramctl not installed\n");
    }
    let target = std::env::var("UNIFIED_HEALTH_TARGET_MB").unwrap_or_else(|_| "200".to_string());
    out.push_str(&format!("Idle memory target: <= {target} MB\n"));
    out
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.Health")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let window = ui::app_window(app, "Gleam Flex & Health Card — UNIFIED OS", 760, 560);

        let view = TextView::new();
        view.set_editable(false);
        view.set_cursor_visible(false);
        view.set_monospace(true);
        view.set_wrap_mode(gtk4::WrapMode::WordChar);
        view.add_css_class("text-area");
        view.set_top_margin(10);
        view.set_bottom_margin(10);
        view.set_left_margin(12);
        view.set_right_margin(12);

        let scroller = gtk4::ScrolledWindow::new();
        scroller.set_hexpand(true);
        scroller.set_vexpand(true);
        scroller.set_child(Some(&view));

        let (bar, status) = ui::statusbar("Local readings only. No telemetry.");
        let report_store: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));

        let refresh_btn = ui::flat_button("Refresh");
        let copy_btn = ui::primary_button("Copy Flex Stats");
        let repair_btn = ui::flat_button("Auto-Repair");
        let taskman_btn = ui::flat_button("Task Manager");

        refresh_btn.connect_clicked({
            let view = view.clone();
            let status = status.clone();
            let report_store = report_store.clone();
            move |_| {
                let report = build_report();
                *report_store.borrow_mut() = report.clone();
                view.buffer().set_text(&report);
                status.set_text("Refreshed.");
            }
        });
        copy_btn.connect_clicked({
            let status = status.clone();
            let report_store = report_store.clone();
            move |_| {
                let text = report_store.borrow().clone();
                let mut child = std::process::Command::new("wl-copy")
                    .stdin(std::process::Stdio::piped())
                    .spawn();
                if let Ok(ref mut c) = child {
                    use std::io::Write;
                    if let Some(mut stdin) = c.stdin.take() {
                        let _ = stdin.write_all(text.as_bytes());
                    }
                    let _ = c.wait();
                    status.set_text("Flex stats copied to the clipboard.");
                } else {
                    status.set_text("Could not run wl-copy (wl-clipboard not installed).");
                }
            }
        });
        repair_btn.connect_clicked({
            let status = status.clone();
            move |_| {
                let out = std::process::Command::new("pkexec")
                    .arg("/usr/bin/horizon-doctor")
                    .arg("--fix")
                    .output();
                match out {
                    Ok(o) if o.status.success() => {
                        let text = String::from_utf8_lossy(&o.stdout);
                        let tail: Vec<&str> = text.trim().lines().rev().take(4).collect();
                        status.set_text(&format!("Auto-repair finished: {}", tail.into_iter().rev().collect::<Vec<_>>().join(" | ")));
                    }
                    Ok(o) => {
                        let err = String::from_utf8_lossy(&o.stderr);
                        status.set_text(&format!("Auto-repair failed: {}", err.trim()));
                    }
                    Err(e) => status.set_text(&format!("Could not run pkexec: {e}")),
                }
            }
        });
        taskman_btn.connect_clicked(|_| {
            horizon_desktop::catalog::launch_command("/usr/bin/horizon-taskman");
        });

        let toolbar = ui::hbox(8);
        toolbar.set_margin_top(12);
        toolbar.set_margin_bottom(8);
        toolbar.set_margin_start(14);
        toolbar.set_margin_end(14);
        let title = ui::label("Flex && Health", &["h1"]);
        title.set_hexpand(true);
        toolbar.append(&title);
        toolbar.append(&refresh_btn);
        toolbar.append(&copy_btn);
        toolbar.append(&repair_btn);
        toolbar.append(&taskman_btn);

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&toolbar);
        root.append(&scroller);
        root.append(&bar);
        window.set_child(Some(&root));

        let initial = build_report();
        *report_store.borrow_mut() = initial.clone();
        view.buffer().set_text(&initial);
        window.present();
    });

    horizon_desktop::run_app(&app);
}
