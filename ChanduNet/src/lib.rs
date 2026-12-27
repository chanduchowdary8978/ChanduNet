//! ChanduNet library. Without the `engine` feature only the IPC protocol and client are built.
pub mod ipc;

#[cfg(all(feature = "engine", windows))]
pub mod analytics;
#[cfg(all(feature = "engine", windows))]
pub mod browser;
#[cfg(all(feature = "engine", windows))]
pub mod config;
#[cfg(all(feature = "engine", windows))]
pub mod database;
#[cfg(all(feature = "engine", windows))]
pub mod dns;
#[cfg(all(feature = "engine", windows))]
pub mod engine;
#[cfg(all(feature = "engine", windows))]
pub mod monitoring;
#[cfg(all(feature = "engine", windows))]
pub mod network;
#[cfg(all(feature = "engine", windows))]
pub mod platform;

/// Seconds since the Unix epoch.
pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
