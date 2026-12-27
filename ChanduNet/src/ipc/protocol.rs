//! Every message accepted by Core. Unknown commands fail to deserialize and are rejected.
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Request {
    Status,
    Overview,
    Applications { range: Range },
    AppHistory { app_id: i64 },
    Browsers,
    Domains { range: Range },
    TabHistory,
    Dns,
    DnsBenchmark,
    DnsFlush,
    DnsApply { servers: Vec<String>, doh: bool },
    DnsRestore,
    Quality { minutes: u32 },
    Connections,
    ConnectionHistory,
    Usage { days: u32 },
    GetConfig,
    SetConfig { config: serde_json::Value },
    Export { dataset: String, range: Range },
    ClearHistory,
    SetMonitoring { enabled: bool },
    Shutdown,
    BrowserEvent { message: BrowserMessage },
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Range {
    Day,
    Week,
    Month,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BrowserMessage {
    /// Sent on (re)connect, followed by a full tab snapshot.
    #[serde(rename_all = "camelCase")]
    Hello { instance: String, browser: String, browser_version: String, ext_version: String },
    Batch {
        instance: String,
        /// Stable id used for at-least-once delivery and Core-side deduplication.
        #[serde(default, rename = "batchId")]
        batch_id: Option<String>,
        /// When true `tabs` is the complete list of open tabs.
        #[serde(default)]
        full: bool,
        #[serde(default)]
        tabs: Vec<TabInfo>,
        #[serde(default)]
        closed: Vec<i64>,
        #[serde(default)]
        usage: Vec<UsageDelta>,
    },
    Ping { instance: String },
    Error { instance: String, message: String },
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TabInfo {
    pub id: i64,
    /// Hostname only. Full URLs are never sent.
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub active: bool,
}

#[derive(Debug, Default, Clone, Copy, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Counters {
    pub requests: u64,
    pub cached: u64,
    /// Requests whose size the browser did not expose.
    pub unsized_requests: u64,
    pub rx_measured: u64,
    pub rx_estimated: u64,
    pub tx_measured: u64,
    pub tx_estimated: u64,
}

impl Counters {
    pub fn add(&mut self, o: &Counters) {
        // Browser/native-messaging input is untrusted. Saturation keeps long-running
        // counters valid even if a faulty extension repeatedly reports large deltas.
        const MAX_SQLITE_INT: u64 = i64::MAX as u64;
        self.requests = self.requests.saturating_add(o.requests).min(MAX_SQLITE_INT);
        self.cached = self.cached.saturating_add(o.cached).min(MAX_SQLITE_INT);
        self.unsized_requests = self.unsized_requests.saturating_add(o.unsized_requests).min(MAX_SQLITE_INT);
        self.rx_measured = self.rx_measured.saturating_add(o.rx_measured).min(MAX_SQLITE_INT);
        self.rx_estimated = self.rx_estimated.saturating_add(o.rx_estimated).min(MAX_SQLITE_INT);
        self.tx_measured = self.tx_measured.saturating_add(o.tx_measured).min(MAX_SQLITE_INT);
        self.tx_estimated = self.tx_estimated.saturating_add(o.tx_estimated).min(MAX_SQLITE_INT);
    }

    /// Bounds untrusted values so sums cannot overflow SQLite's i64.
    pub fn clamp(&mut self) {
        const MAX: u64 = 1 << 40;
        for v in [
            &mut self.requests,
            &mut self.cached,
            &mut self.unsized_requests,
            &mut self.rx_measured,
            &mut self.rx_estimated,
            &mut self.tx_measured,
            &mut self.tx_estimated,
        ] {
            *v = (*v).min(MAX);
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageDelta {
    /// -1 when the browser could not attribute the request to a tab.
    pub tab_id: i64,
    pub host: String,
    #[serde(flatten)]
    pub counters: Counters,
}
