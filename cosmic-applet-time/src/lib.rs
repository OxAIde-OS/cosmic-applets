// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: GPL-3.0-only

pub use cosmic_applets_config::time as config;

mod localize;
mod time;
mod window;

use window::Window;

/// SP3 diagnostics: stderr (may be discarded by the panel) and /tmp/sp3-time.log, independent of tracing.
pub fn sp3_log(msg: &str) {
    use std::io::Write;
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*ON.get_or_init(|| std::env::var_os("SP3_TIME_DEBUG").is_some()) {
        return;
    }
    let line = format!("SP3 time [{}]: {msg}\n", chrono::Local::now().format("%H:%M:%S%.3f"));
    let _ = std::io::stderr().write_all(line.as_bytes());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open("/tmp/sp3-time.log") {
        let _ = f.write_all(line.as_bytes());
    }
}

pub fn run() -> cosmic::iced::Result {
    localize::localize();

    cosmic::applet::run::<Window>(())
}
