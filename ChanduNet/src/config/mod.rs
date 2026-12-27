//! User settings, stored as one JSON value in the `settings` table.
use serde::{Deserialize, Serialize};

const DEFAULTS: &str = include_str!("../../config/default-settings.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub theme: String,
    pub retention_days: u32,
    pub monitoring_enabled: bool,
    pub start_with_windows: bool,
    pub tray_enabled: bool,
    pub hotkey: String,
    pub quality_enabled: bool,
    pub ping_target: String,
    pub quality_interval_s: u64,
    pub connections_interval_s: u64,
    pub connection_history: bool,
    pub dns_observe: bool,
    pub dns_history: bool,
    pub store_full_hostnames: bool,
    pub tab_history: bool,
    pub custom_dns: Vec<String>,
    pub export_dir: String,
}

impl Default for Config {
    fn default() -> Self {
        // The embedded file is the single source of defaults. Parsed field by field
        // so that `serde(default)` cannot recurse into this function.
        let v: serde_json::Value = serde_json::from_str(DEFAULTS).expect("embedded defaults are valid");
        let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        let b = |k: &str| v[k].as_bool().unwrap_or_default();
        let n = |k: &str| v[k].as_u64().unwrap_or_default();
        Config {
            theme: s("theme"),
            retention_days: n("retention_days") as u32,
            monitoring_enabled: b("monitoring_enabled"),
            start_with_windows: b("start_with_windows"),
            tray_enabled: b("tray_enabled"),
            hotkey: s("hotkey"),
            quality_enabled: b("quality_enabled"),
            ping_target: s("ping_target"),
            quality_interval_s: n("quality_interval_s"),
            connections_interval_s: n("connections_interval_s"),
            connection_history: b("connection_history"),
            dns_observe: b("dns_observe"),
            dns_history: b("dns_history"),
            store_full_hostnames: b("store_full_hostnames"),
            tab_history: b("tab_history"),
            custom_dns: Vec::new(),
            export_dir: s("export_dir"),
        }
    }
}

impl Config {
    /// Rejects values that would cause excessive load or are malformed.
    pub fn validate(&self) -> Result<(), String> {
        let check = |ok: bool, msg: &str| if ok { Ok(()) } else { Err(msg.to_string()) };
        check(matches!(self.theme.as_str(), "dark" | "light"), "theme must be dark or light")?;
        check((1..=3650).contains(&self.retention_days), "retention must be 1-3650 days")?;
        check((5..=3600).contains(&self.quality_interval_s), "quality interval must be 5-3600 s")?;
        check((2..=300).contains(&self.connections_interval_s), "connection interval must be 2-300 s")?;
        check(self.ping_target.parse::<std::net::Ipv4Addr>().is_ok(), "ping target must be an IPv4 address")?;
        // Exports stay inside the user profile: Core may be running elevated.
        if !self.export_dir.is_empty() {
            let profile = std::env::var_os("USERPROFILE").ok_or("user profile unavailable")?;
            let profile = std::path::PathBuf::from(profile).canonicalize()
                .map_err(|_| "user profile path is unavailable")?;
            let export = std::path::PathBuf::from(&self.export_dir).canonicalize()
                .map_err(|_| "export folder must already exist")?;
            check(export.starts_with(&profile), "export folder must resolve inside your user profile")?;
        }
        check(self.custom_dns.len() <= 4, "at most 4 custom DNS servers")?;
        check(
            self.custom_dns.iter().all(|s| s.parse::<std::net::IpAddr>().is_ok()),
            "custom DNS servers must be IP addresses",
        )?;
        check(crate::platform::ui::parse_hotkey(&self.hotkey).is_some(), "hotkey must look like Ctrl+Alt+N")
    }
}
