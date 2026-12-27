//! ChanduNet Core entry point. No console and no window, so no taskbar button.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod app {
    use chandunet::{engine, ipc, platform::system};
    use std::{process::Command, time::Instant};

    fn init_logging() {
        let dir = system::data_dir();
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("core.log");
        if std::fs::metadata(&path).is_ok_and(|m| m.len() > 2_000_000) {
            let _ = std::fs::rename(&path, dir.join("core.old.log"));
        }
        if let Ok(file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            // Only errors and lifecycle events are logged; never domains or addresses.
            tracing_subscriber::fmt()
                .with_ansi(false)
                .with_max_level(tracing::Level::INFO)
                .with_writer(std::sync::Mutex::new(file))
                .init();
        }
    }

    /// Restarts a crashed Core, giving up after repeated rapid failures.
    fn supervise() {
        if !system::single_instance("ChanduNetSupervisor") {
            return;
        }
        let Ok(exe) = std::env::current_exe() else { return };
        let mut failures = 0u32;
        loop {
            let started = Instant::now();
            match Command::new(&exe).status() {
                Ok(status) if status.success() => return, // the user chose Exit
                _ => {}
            }
            failures = if started.elapsed().as_secs() > 300 { 1 } else { failures + 1 };
            if failures > 5 {
                return;
            }
            std::thread::sleep(std::time::Duration::from_secs(u64::from(failures) * 2));
        }
    }

    pub fn main() {
        match std::env::args().nth(1).as_deref() {
            Some("--supervise") => supervise(),
            Some("--stop") => {
                let _ = ipc::call(&serde_json::json!({ "cmd": "shutdown" }));
            }
            Some("--remove-autostart") => {
                let _ = system::set_autostart(false);
            }
            _ => {
                if !system::single_instance("ChanduNetCore") {
                    return;
                }
                init_logging();
                tracing::info!("core {} starting", env!("CARGO_PKG_VERSION"));
                if let Err(error) = engine::run() {
                    tracing::error!("core stopped: {error}");
                    std::process::exit(1);
                }
                tracing::info!("core stopped");
            }
        }
    }
}

fn main() {
    #[cfg(windows)]
    app::main();
    #[cfg(not(windows))]
    eprintln!("ChanduNet Core runs on Windows only.");
}
