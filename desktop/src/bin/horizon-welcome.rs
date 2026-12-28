//! First-boot Welcome & optional Starter Packs. Opens instantly and closes to 0 MB.

use gtk4::prelude::*;
use gtk4::{Application, Box, Orientation};
use horizon_desktop::branding;
use horizon_desktop::catalog;
use horizon_desktop::theme;
use horizon_desktop::ui;

fn open_app(command: &str) {
    catalog::launch_command(command);
}

fn run_pack(packages: &str) -> String {
    let escaped = packages.replace('\'', "");
    let script = format!(
        "apt-get -o Acquire::Check-Valid-Until=false update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends {escaped}"
    );
    match std::process::Command::new("pkexec")
        .arg("/bin/sh")
        .arg("-c")
        .arg(&script)
        .output()
    {
        Ok(o) if o.status.success() => format!("Starter pack installed: {escaped}"),
        Ok(o) => {
            let err = String::from_utf8_lossy(&o.stderr);
            format!("Could not install {escaped}: {}", err.trim().chars().take(160).collect::<String>())
        }
        Err(e) => format!("Could not run pkexec: {e}"),
    }
}

fn main() {
    let app = Application::builder()
        .application_id("org.unifiedos.Welcome")
        .build();

    app.connect_activate(|app| {
        theme::install_app_css();
        let brand = branding::load_branding();
        let window = ui::app_window(app, "Welcome — UNIFIED OS", 760, 620);

        let status = ui::wrap_label("", &["small"]);

        let shot_btn = ui::primary_button("Open Search (Gleam Spotlight)");
        shot_btn.connect_clicked(|_| open_app("/usr/bin/horizon-spotlight"));
        let settings_btn = ui::flat_button("Open Settings");
        settings_btn.connect_clicked(|_| open_app("/usr/bin/horizon-settings"));
        let wallpaper_btn = ui::flat_button("Wallpaper Studio");
        wallpaper_btn.connect_clicked(|_| open_app("/usr/bin/horizon-wallpaper"));
        let webapps_btn = ui::flat_button("Web Apps");
        webapps_btn.connect_clicked(|_| open_app("/usr/bin/horizon-webapps"));
        let store_btn = ui::flat_button("Application Center");
        store_btn.connect_clicked(|_| open_app("/usr/bin/horizon-appcenter"));

        let quick = ui::hbox(8);
        quick.append(&shot_btn);
        quick.append(&settings_btn);
        quick.append(&wallpaper_btn);
        quick.append(&webapps_btn);
        quick.append(&store_btn);

        let cards = ui::vbox(10);

        let intro = ui::vbox(6);
        intro.add_css_class("card");
        intro.append(&ui::label(&format!("Welcome to {}", brand.name), &["h1"]));
        intro.append(&ui::wrap_label(&format!(
            "{} — {} {}. The base image is deliberately small and keeps idle memory low (target <= 200 MB) so it runs on 2 GB laptops. Everything below is on-demand: nothing extra runs in the background until you open it.",
            brand.tagline, brand.name, brand.version
        ), &["small"]));
        intro.append(&quick);
        cards.append(&intro);

        let packs = ui::vbox(6);
        packs.add_css_class("card");
        packs.append(&ui::label("Optional Starter Packs (install on demand via APT, needs network)", &["card-title"]));
        packs.append(&ui::wrap_label("These are optional. Nothing is installed unless you press a button, and every pack can be skipped to keep the base install lean.", &["small"]));

        let row1 = ui::hbox(8);
        let everyday = ui::flat_button("Everyday (git, nano)");
        every_day_connect(&everyday, "git nano", status.clone());
        let dev = ui::flat_button("Developer (gcc, make)");
        every_day_connect(&dev, "gcc make", status.clone());
        row1.append(&everyday);
        row1.append(&dev);
        packs.append(&row1);

        let row2 = ui::hbox(8);
        let create = ui::flat_button("Creator (gimp)");
        every_day_connect(&create, "gimp", status.clone());
        let gaming_btn = ui::flat_button("Gaming setup (opens Compatibility Center)");
        gaming_btn.connect_clicked(|_| open_app("/usr/bin/horizon-compat"));
        row2.append(&create);
        row2.append(&gaming_btn);
        packs.append(&row2);
        packs.append(&status);
        cards.append(&packs);

        let tips = ui::vbox(4);
        tips.add_css_class("card");
        tips.append(&ui::label("Shortcuts added for GleamOS-style workflow", &["card-title"]));
        tips.append(&ui::wrap_label(
            "Win/Super+R or Alt+Space: Spotlight   |   Win+V: Clipboard History   |   Win+B: Flex & Health   |   Win+G: Game Boost   |   Win+Shift+S: Screenshot   |   Ctrl+Shift+Esc: Task Manager   |   Win+E: Files   |   Win+I: Settings",
            &["small"],
        ));
        tips.append(&ui::wrap_label("All shortcuts are handled by labwc keybinds, so there is no hotkey daemon in RAM.", &["small"]));
        cards.append(&tips);

        let scroller = gtk4::ScrolledWindow::new();
        scroller.set_hexpand(true);
        scroller.set_vexpand(true);
        scroller.set_child(Some(&cards));
        let holder = Box::new(Orientation::Vertical, 0);
        holder.set_margin_top(14);
        holder.set_margin_bottom(14);
        holder.set_margin_start(16);
        holder.set_margin_end(16);
        holder.append(&scroller);

        let root = Box::new(Orientation::Vertical, 0);
        root.append(&holder);
        let (bar, _) = ui::statusbar("On-demand apps only — zero background daemons added.");
        root.append(&bar);
        window.set_child(Some(&root));
        window.present();
    });

    horizon_desktop::run_app(&app);
}

fn every_day_connect(button: &gtk4::Button, packages: &'static str, status: gtk4::Label) {
    button.connect_clicked(move |_| {
        status.set_text(&format!("Installing {packages}… (approve the polkit prompt)"));
        let msg = run_pack(packages);
        status.set_text(&msg);
    });
}
