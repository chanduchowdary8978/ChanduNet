//! Network quality sampling and connection intelligence. Visibility only: nothing is blocked.
use crate::{
    database::Db,
    now,
    platform::{net, system},
};
use rusqlite::params;
use std::{collections::HashMap, net::Ipv4Addr};

#[derive(Default, Clone, serde::Serialize)]
pub struct Quality {
    pub latency_ms: Option<f64>,
    pub jitter_ms: Option<f64>,
    pub loss_pct: Option<f64>,
    pub wifi_ssid: Option<String>,
    pub wifi_signal: Option<u32>,
}

/// Four pings plus Wi-Fi details. Blocking for at most four seconds.
pub fn measure(target: Option<Ipv4Addr>) -> Quality {
    let mut quality = Quality::default();
    if let Some((ssid, signal)) = net::wifi() {
        quality.wifi_ssid = Some(ssid);
        quality.wifi_signal = Some(signal);
    }
    let Some(target) = target else { return quality };
    const COUNT: usize = 4;
    let replies: Vec<f64> = (0..COUNT).filter_map(|_| net::ping(target, 1000)).collect();
    quality.loss_pct = Some((COUNT - replies.len()) as f64 * 100.0 / COUNT as f64);
    if !replies.is_empty() {
        quality.latency_ms = Some(replies.iter().sum::<f64>() / replies.len() as f64);
    }
    if replies.len() > 1 {
        let deltas: f64 = replies.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
        quality.jitter_ms = Some(deltas / (replies.len() - 1) as f64);
    }
    quality
}

#[derive(Clone, serde::Serialize)]
pub struct Connection {
    pub proto: &'static str,
    pub local_addr: String,
    pub local_port: u16,
    pub remote_addr: String,
    pub remote_port: u16,
    pub state: &'static str,
    pub pid: u32,
    pub process: String,
    /// When ChanduNet first saw it; the OS does not expose the real open time here.
    pub first_seen: i64,
}

#[derive(Clone)]
struct Seen {
    connection: Connection,
    row: Option<i64>,
    saved_at: i64,
}

#[derive(Default)]
pub struct Connections {
    seen: HashMap<net::Endpoint, Seen>,
}

const MAX_CONNECTIONS: usize = 4000;

impl Connections {
    pub fn refresh(&mut self, db: &Db, history: bool) -> rusqlite::Result<()> {
        let snapshot = net::connections();
        let names = system::process_names();
        let time = now();
        let mut current = HashMap::with_capacity(snapshot.len().min(MAX_CONNECTIONS));
        let tx = db.conn.unchecked_transaction()?;
        for (endpoint, state) in snapshot.into_iter().take(MAX_CONNECTIONS) {
            let mut seen = self.seen.get(&endpoint).cloned().unwrap_or_else(|| Seen {
                connection: Connection {
                    proto: if endpoint.udp { "UDP" } else { "TCP" },
                    local_addr: endpoint.local.to_string(),
                    local_port: endpoint.local_port,
                    remote_addr: endpoint.remote.map(|r| r.to_string()).unwrap_or_default(),
                    remote_port: endpoint.remote_port,
                    state,
                    pid: endpoint.pid,
                    process: names.get(&endpoint.pid).cloned().unwrap_or_else(|| "Unknown".into()),
                    first_seen: time,
                },
                row: None,
                saved_at: 0,
            });
            let changed = seen.connection.state != state;
            seen.connection.state = state;
            let remote = endpoint.remote.is_some_and(|r| !r.is_loopback() && !r.is_unspecified());
            // History: only remote TCP peers, written on change or once a minute.
            if history && remote && (changed || time - seen.saved_at >= 60) {
                let c = &seen.connection;
                match seen.row {
                    Some(row) => {
                        db.conn
                            .prepare_cached("UPDATE network_connections SET state=?2,last_seen=?3 WHERE id=?1")?
                            .execute(params![row, state, time])?;
                    }
                    None => {
                        db.conn
                            .prepare_cached(
                                "INSERT INTO network_connections(proto,local_addr,local_port,remote_addr,remote_port,
                                 state,pid,process,first_seen,last_seen) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                            )?
                            .execute(params![
                                c.proto, c.local_addr, c.local_port, c.remote_addr, c.remote_port, state, c.pid,
                                c.process, c.first_seen, time
                            ])?;
                        seen.row = Some(db.conn.last_insert_rowid());
                    }
                }
                seen.saved_at = time;
            }
            current.insert(endpoint, seen);
        }
        tx.commit()?;
        self.seen = current;
        Ok(())
    }

    pub fn list(&self) -> Vec<Connection> {
        self.seen.values().map(|s| s.connection.clone()).collect()
    }

    pub fn established(&self) -> usize {
        self.seen.values().filter(|s| s.connection.state == "ESTABLISHED").count()
    }
}
