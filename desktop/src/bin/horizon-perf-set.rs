//! Privileged helper to read or set the UNIFIED OS performance mode.
//! Usage:
//!   horizon-perf-set --get
//!   horizon-perf-set <ultra-lite|desktop-lite|desktop-standard|compatibility>
//!
//! Normally invoked through pkexec from Settings or the shell Control Center.

use horizon_desktop::perf::{self, PerformanceMode};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--get") => {
            println!("{}", perf::read_current().id());
        }
        Some(id) => match PerformanceMode::from_id(id) {
            Some(mode) => match perf::write_current(mode) {
                Ok(path) => println!("performance mode set to {} ({})", mode.id(), path.display()),
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            },
            None => {
                eprintln!("unknown performance mode: {id}");
                eprintln!("valid modes: ultra-lite, desktop-lite, desktop-standard, compatibility");
                std::process::exit(2);
            }
        },
        None => {
            eprintln!("usage: horizon-perf-set <ultra-lite|desktop-lite|desktop-standard|compatibility> | --get");
            std::process::exit(2);
        }
    }
}
