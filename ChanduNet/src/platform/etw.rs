//! ETW integration is deliberately fail-closed until provider payloads are decoded from
//! their runtime TDH schemas. The previous implementation assumed fixed offsets and event IDs;
//! those assumptions can silently misattribute bytes and DNS outcomes across Windows builds.
//!
//! Interface-level traffic, TCP/UDP connection snapshots, ICMP quality and Wi-Fi information
//! remain available through IP Helper / ICMP / WLAN APIs. Per-process ETW and observed DNS
//! history are explicitly unavailable in this revision rather than displaying fabricated data.

use std::collections::HashMap;

pub struct DnsEvent {
    pub name: String,
    pub qtype: u32,
    pub status: u32,
    pub latency_ms: Option<f64>,
    pub sent_to_server: bool,
}

/// No ETW data is exposed until TDH schema-based parsing is implemented and validated.
pub fn drain() -> (HashMap<u32, (u64, u64)>, Vec<DnsEvent>) {
    (HashMap::new(), Vec::new())
}

pub fn stop() {}

pub fn start(_dns: bool) -> Result<(), String> {
    Err("ETW process/DNS attribution is disabled in this revision: provider payloads must be decoded using runtime TDH schemas before trustworthy attribution can be enabled".into())
}
