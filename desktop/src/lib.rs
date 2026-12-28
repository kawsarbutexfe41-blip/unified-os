//! UNIFIED OS first-party desktop library.
//!
//! Shared, testable logic for the Horizon desktop suite: product branding, the
//! application catalog, theme/CSS, host system inspection, settings persistence,
//! performance modes, diagnostics collection with redaction, and pure helpers.
//!
//! Copyright (C) 2026 UNIFIED OS Project. SPDX-License-Identifier: GPL-3.0-or-later

use gtk4::prelude::*;

pub mod branding;
pub mod catalog;
pub mod diag;
pub mod extras;
pub mod perf;
pub mod settings;
pub mod sys;
pub mod theme;
pub mod ui;

/// Run an application with a consistent exit handling path (keeps `run()`'s
/// `ExitCode` from surfacing as an unused warning and lets us exit with the code).
pub fn run_app(app: &gtk4::Application) -> ! {
    let code: gtk4::glib::ExitCode = app.run();
    std::process::exit(code.into());
}
