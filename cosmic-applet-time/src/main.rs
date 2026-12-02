// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: GPL-3.0-only

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// SP3 diagnostics: stderr (may be discarded by the panel) and /tmp/sp3-time.log, independent of tracing.
pub fn sp3_log(msg: &str) {
    use std::io::Write;
    let line = format!("SP3 time [{}]: {msg}\n", chrono::Local::now().format("%H:%M:%S%.3f"));
    let _ = std::io::stderr().write_all(line.as_bytes());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open("/tmp/sp3-time.log") {
        let _ = f.write_all(line.as_bytes());
    }
}

fn main() -> cosmic::iced::Result {
    sp3_log("applet starting");
    tracing_subscriber::fmt::init();
    let _ = tracing_log::LogTracer::init();

    tracing::info!("Starting time applet with version {VERSION}");

    cosmic_applet_time::run()
}
