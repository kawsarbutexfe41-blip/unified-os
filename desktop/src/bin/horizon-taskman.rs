//! Task Manager — process list with PSS (proportional set size), RSS and CPU usage.

use gtk4::prelude::*;
use gtk4::{Application, Box, Entry, Grid, Orientation};
use horizon_desktop::perf;
use horizon_desktop::sys;
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

const MAX_ROWS: usize = 80;

struct Sample {
    ticks: HashMap<u32, u64>,
    at: Instant,
}

#[derive(Default)]
struct State {
    previous: Option<Sample>,
}

fn build_grid(grid: &Grid, state: &Rc<RefCell<State>>, summary: &gtk4::Label) {
    while let Some(child) = grid.first_child() {
        grid.remove(&child);
    }

    let procs = sys::list_processes(MAX_ROWS);
    let now = Instant::now();
    let mut current_ticks: HashMap<u32, u64> = HashMap::new();

    let headers = ["PID", "Process", "State", "PSS", "RSS", "CPU %", "Command"];
    for (col, h) in headers.iter().enumerate() {
        let l = ui::label(h, &["small"]);
        l.set_size_request(if col == 1 || col == 6 { 180 } else { 70 }, -1);
        grid.attach(&l, col as i32, 0, 1, 1);
    }

    {
        let mut st = state.borrow_mut();
        for p in &procs {
            current_ticks.insert(p.pid, sys::process_cpu_ticks(p.pid));
        }
        let mut row = 1i32;
        let cpu_hz = 100.0f64;
        for p in &procs {
            let cpu_pct = match &st.previous {
                Some(prev) => {
                    let dt = now.duration_since(prev.at).as_secs_f64().max(0.001);
                    let prev_ticks = prev.ticks.get(&p.pid).copied().unwrap_or(0);
                    let cur_ticks = current_ticks.get(&p.pid).copied().unwrap_or(0);
                    let delta = cur_ticks.saturating_sub(prev_ticks) as f64;
                    delta / cpu_hz / dt * 100.0
                }
                None => 0.0,
            };
            let cells = [
                p.pid.to_string(),
                p.name.clone(),
                sys::state_label(&p.state).to_string(),
                ui::human_kib(p.pss_kb),
                ui::human_kib(p.rss_kb),
                format!("{cpu_pct:.1}"),
                {
                    let c = if p.cmdline.is_empty() { p.name.clone() } else { p.cmdline.clone() };
                    if c.chars().count() > 70 {
                        c.chars().take(70).collect::<String>() + "…"
                    } else {
                        c
                    }
                },
            ];
            for (col, text) in cells.iter().enumerate() {
                let l = ui::label(text, &["mono"]);
                l.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                grid.attach(&l, col as i32, row, 1, 1);
            }
            row += 1;
        }
        st.previous = Some(Sample {
            ticks: current_ticks,
            at: now,
        });
    }

    let mem = sys::meminfo();
    let (pss_sum, rss_sum, count) = sys::process_totals();
    let mode = perf::read_current();
    summary.set_text(&format!(
        "{} processes — sum PSS {} — sum RSS {} — RAM total {} / available {} / used {} (total-available) / reclaimable cache {} — mode: {}",
        count,
        ui::human_kib(pss_sum),
        ui::human_kib(rss_sum),
        ui::human_kib(mem.total_kb),
        ui::human_kib(mem.available_kb),
        ui::human_kib(mem.used_kb()),
        ui::human_kib(mem.cache_kb()),
        mode.label(),
    ));
    let _ = procs;
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.TaskManager")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let window = ui::app_window(app, "Task Manager — UNIFIED OS", 1040, 700);
        let mode = perf::read_current();
        let state = Rc::new(RefCell::new(State::default()));

        let toolbar = ui::hbox(8);
        toolbar.set_margin_top(10);
        toolbar.set_margin_start(16);
        toolbar.set_margin_end(16);
        let refresh = ui::flat_button("Refresh now");
        let auto = gtk4::CheckButton::with_label("Auto refresh (2 s)");
        auto.set_active(mode.live_sampling());
        let pid_entry = Entry::new();
        pid_entry.set_placeholder_text(Some("PID"));
        pid_entry.set_size_request(90, -1);
        let end_btn = ui::danger_button("End process");
        let kill_note = ui::label("Sends SIGTERM", &["small"]);
        toolbar.append(&refresh);
        toolbar.append(&auto);
        toolbar.append(&pid_entry);
        toolbar.append(&end_btn);
        toolbar.append(&kill_note);

        let summary = ui::wrap_label("Collecting process data…", &["small"]);
        summary.set_margin_start(16);
        summary.set_margin_end(16);
        summary.set_margin_top(4);

        let grid = Grid::new();
        grid.set_column_spacing(18);
        grid.set_row_spacing(4);
        grid.set_margin_top(10);
        grid.set_margin_bottom(16);
        grid.set_margin_start(16);
        grid.set_margin_end(16);

        build_grid(&grid, &state, &summary);

        refresh.connect_clicked({
            let grid = grid.clone();
            let state = state.clone();
            let summary = summary.clone();
            move |_| build_grid(&grid, &state, &summary)
        });

        end_btn.connect_clicked({
            let pid_entry = pid_entry.clone();
            let grid = grid.clone();
            let state = state.clone();
            let summary = summary.clone();
            let window = window.clone();
            move |_| {
                let text = pid_entry.text().to_string();
                match text.trim().parse::<u32>() {
                    Ok(pid) if pid > 1 => {
                        if pid == std::process::id() {
                            summary.set_text("Refusing to end the Task Manager itself. Close the window instead.");
                            return;
                        }
                        let ok = std::process::Command::new("kill")
                            .arg("-TERM")
                            .arg(pid.to_string())
                            .status()
                            .map(|s| s.success())
                            .unwrap_or(false);
                        if ok {
                            pid_entry.set_text("");
                            summary.set_text(&format!("Sent SIGTERM to PID {pid}."));
                            build_grid(&grid, &state, &summary);
                        } else {
                            summary.set_text(&format!("Could not signal PID {pid} (already exited or permission denied)."));
                        }
                    }
                    Ok(_) => summary.set_text("Refusing to signal PID 0 or 1."),
                    Err(_) => summary.set_text("Enter a numeric PID to end."),
                }
                let _ = &window;
            }
        });

        // Periodic refresh; respects the toggle and the active performance mode.
        {
            let grid = grid.clone();
            let state = state.clone();
            let summary = summary.clone();
            let auto = auto.clone();
            let window = window.clone();
            gtk4::glib::timeout_add_seconds_local(2, move || {
                if !window.is_visible() {
                    return gtk4::glib::ControlFlow::Continue;
                }
                if auto.is_active() {
                    build_grid(&grid, &state, &summary);
                }
                gtk4::glib::ControlFlow::Continue
            });
        }

        let (bar, _status) = ui::statusbar("PSS = proportional set size from /proc/<pid>/smaps_rollup. RSS double-counts shared pages across processes. Kernel threads show 0 PSS/RSS.");

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&toolbar);
        root.append(&summary);
        let scroller = ui::scrolled(&grid);
        root.append(&scroller);
        root.append(&bar);
        window.set_child(Some(&root));
        window.present();
    });

    horizon_desktop::run_app(&app);
}
