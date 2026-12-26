//! System Information — read-only overview of the running system.

use gtk4::prelude::*;
use gtk4::{Application, Box, Orientation};
use horizon_desktop::branding;
use horizon_desktop::sys;
use horizon_desktop::theme;
use horizon_desktop::ui;

fn section(container: &Box, title: &str, rows: Vec<(String, String)>) {
    let inner = ui::vbox(2);
    inner.append(&ui::label(title, &["card-title"]));
    for (k, v) in rows {
        inner.append(&ui::kv_row(&k, &v));
    }
    container.append(&ui::card(&inner));
}

fn populate(container: &Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
    let brand = branding::load_branding();
    let mem = sys::meminfo();
    let (l1, l5, l15) = sys::loadavg();

    section(
        container,
        "Operating system",
        vec![
            ("Product".into(), brand.version_line()),
            ("OS release".into(), sys::pretty_name()),
            ("Kernel".into(), sys::kernel_version()),
            ("Architecture".into(), std::env::consts::ARCH.to_string()),
            ("Firmware".into(), sys::firmware_mode().to_string()),
            ("Hostname".into(), sys::hostname()),
            ("Uptime".into(), ui::human_duration(sys::uptime_secs())),
            (
                "Performance mode".into(),
                format!(
                    "{} ({})",
                    horizon_desktop::perf::read_current().label(),
                    horizon_desktop::perf::read_current().id()
                ),
            ),
        ],
    );

    section(
        container,
        "Processor and memory",
        vec![
            ("CPU".into(), sys::cpu_model()),
            ("Logical cores".into(), sys::cpu_cores().to_string()),
            ("Memory total".into(), ui::human_kib(mem.total_kb)),
            ("Memory available".into(), ui::human_kib(mem.available_kb)),
            ("Memory used (total - available)".into(), ui::human_kib(mem.used_kb())),
            ("Reclaimable cache (buffers+cached+sreclaimable)".into(), ui::human_kib(mem.cache_kb())),
            ("Swap total / used".into(), format!("{} / {}", ui::human_kib(mem.swap_total_kb), ui::human_kib(mem.swap_used_kb()))),
            ("Load average (1 / 5 / 15 min)".into(), format!("{l1} / {l5} / {l15}")),
        ],
    );

    let (pss, rss, count) = sys::process_totals();
    section(
        container,
        "Process accounting (current snapshot)",
        vec![
            ("Processes".into(), count.to_string()),
            ("Sum of process PSS".into(), ui::human_kib(pss)),
            ("Sum of process RSS (double counts shared pages)".into(), ui::human_kib(rss)),
        ],
    );

    section(
        container,
        "Graphics",
        vec![("Adapter(s)".into(), sys::graphics_summary())],
    );

    let mut storage_rows = Vec::new();
    if let Some((total, free)) = sys::fs_stats("/") {
        storage_rows.push((
            "Root filesystem (live / installed)".into(),
            format!("{} used of {} ({} free)", ui::human_size(total - free), ui::human_size(total), ui::human_size(free)),
        ));
    }
    for d in sys::block_devices() {
        let kind = if d.optical {
            "optical"
        } else if d.removable {
            "removable"
        } else {
            "disk"
        };
        storage_rows.push((
            format!("{} ({kind})", d.path),
            format!(
                "{} — {}{}{}",
                ui::human_size(d.size_bytes),
                if d.model.is_empty() { "unknown model".to_string() } else { d.model.clone() },
                if d.mounted { " — mounted" } else { "" },
                if d.optical { " — installation medium candidate" } else { "" }
            ),
        ));
    }
    if storage_rows.is_empty() {
        storage_rows.push(("Storage".into(), "No block devices found".into()));
    }
    section(container, "Storage", storage_rows);

    let mut net_rows = Vec::new();
    for n in sys::network_interfaces() {
        net_rows.push((
            n.name.clone(),
            format!(
                "state: {} — {} — {}",
                n.state,
                if n.wireless { "wireless" } else { "wired/virtual" },
                n.mac
            ),
        ));
    }
    if net_rows.is_empty() {
        net_rows.push(("Network".into(), "No network interfaces found".into()));
    }
    section(container, "Network", net_rows);

    for b in sys::batteries() {
        section(
            container,
            &format!("Battery {}", b.name),
            vec![("Charge".into(), format!("{}% ({})", b.capacity, b.status))],
        );
    }

    section(
        container,
        "Firmware details",
        vec![
            ("System vendor".into(), sys::dmi_value("sys_vendor").unwrap_or_else(|| "unknown".into())),
            ("Product name".into(), sys::dmi_value("product_name").unwrap_or_else(|| "unknown".into())),
            ("BIOS version".into(), sys::dmi_value("bios_version").unwrap_or_else(|| "unknown".into())),
            ("BIOS date".into(), sys::dmi_value("bios_date").unwrap_or_else(|| "unknown".into())),
            ("Redaction note".into(), "Serial numbers, UUIDs and machine-id are intentionally not displayed here.".into()),
        ],
    );
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.SystemInfo")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let brand = branding::load_branding();
        let window = ui::app_window(app, "System Information — UNIFIED OS", 980, 760);

        let toolbar = ui::hbox(8);
        toolbar.set_margin_top(10);
        toolbar.set_margin_start(20);
        toolbar.set_margin_end(20);
        let refresh = ui::flat_button("Refresh");
        toolbar.append(&refresh);

        let list = ui::vbox(12);
        list.set_margin_top(10);
        list.set_margin_bottom(16);
        list.set_margin_start(20);
        list.set_margin_end(20);

        refresh.connect_clicked({
            let list = list.clone();
            move |_| populate(&list)
        });

        populate(&list);

        let (bar, _status) = ui::statusbar(&format!(
            "{} — read-only system view",
            brand.version_line()
        ));

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&toolbar);
        root.append(&ui::scrolled(&list));
        root.append(&bar);
        window.set_child(Some(&root));
        window.present();
    });

    horizon_desktop::run_app(&app);
}
