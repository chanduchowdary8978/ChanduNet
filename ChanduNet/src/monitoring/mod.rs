//! Application-level traffic: interface totals, per-process attribution and persistence.
use crate::{database::Db, platform::system};
use rusqlite::params;
use std::{collections::HashMap, time::Instant};

pub struct Process {
    pub name: String,
    pub path: String,
    pub started_at: i64,
    pub rx_total: u64,
    pub tx_total: u64,
    pub rx_bps: f64,
    pub tx_bps: f64,
    pending: (u64, u64),
    idle: u32,
}

#[derive(Default)]
pub struct Traffic {
    pub processes: HashMap<u32, Process>,
    pub rx_bps: f64,
    pub tx_bps: f64,
    pub online: bool,
    last: Option<(u64, u64, Instant)>,
    pending_day: (u64, u64),
}

impl Traffic {
    /// Updates speeds from the adapter counters.
    pub fn sample_interfaces(&mut self, totals: Option<(u64, u64, bool)>) {
        let now = Instant::now();
        let Some((rx, tx, up)) = totals else { return };
        self.online = up;
        if let Some((last_rx, last_tx, at)) = self.last {
            let seconds = now.duration_since(at).as_secs_f64().max(0.001);
            // Counters reset when adapters change; a negative delta counts as zero.
            let (drx, dtx) = (rx.saturating_sub(last_rx), tx.saturating_sub(last_tx));
            // An adapter appearing would add its lifetime counters in one step; ignore such jumps.
            let plausible = |d: u64| (d as f64 / seconds) < 12.5e9;
            let drx = if plausible(drx) { drx } else { 0 };
            let dtx = if plausible(dtx) { dtx } else { 0 };
            self.rx_bps = drx as f64 / seconds;
            self.tx_bps = dtx as f64 / seconds;
            self.pending_day.0 = self.pending_day.0.saturating_add(drx).min(i64::MAX as u64);
            self.pending_day.1 = self.pending_day.1.saturating_add(dtx).min(i64::MAX as u64);
        }
        self.last = Some((rx, tx, now));
    }

    /// Adds per-process bytes gathered over the last `seconds`.
    pub fn attribute(&mut self, bytes: HashMap<u32, (u64, u64)>, seconds: f64) {
        for p in self.processes.values_mut() {
            p.rx_bps = 0.0;
            p.tx_bps = 0.0;
            p.idle += 1;
        }
        let mut names = None;
        for (pid, (rx, tx)) in bytes {
            // PIDs are reused. After a quiet spell (longer than one flush) confirm it is the same process.
            let reused = self.processes.get(&pid).is_some_and(|p| {
                p.idle > 11 && system::process_info(pid).is_some_and(|i| i.started_at != p.started_at)
            });
            if reused {
                self.processes.remove(&pid);
            }
            let process = self.processes.entry(pid).or_insert_with(|| {
                let (name, path, started_at) = match system::process_info(pid) {
                    Some(i) => (i.name, i.path, i.started_at),
                    None => {
                        let names = names.get_or_insert_with(system::process_names);
                        let name = match pid {
                            0 | 4 => "System".to_string(),
                            _ => names.get(&pid).cloned().unwrap_or_else(|| "Unattributed (exited)".into()),
                        };
                        (name, String::new(), 0)
                    }
                };
                Process {
                    name,
                    path,
                    started_at,
                    rx_total: 0,
                    tx_total: 0,
                    rx_bps: 0.0,
                    tx_bps: 0.0,
                    pending: (0, 0),
                    idle: 0,
                }
            });
            process.idle = 0;
            process.rx_total = process.rx_total.saturating_add(rx);
            process.tx_total = process.tx_total.saturating_add(tx);
            process.pending.0 = process.pending.0.saturating_add(rx).min(i64::MAX as u64);
            process.pending.1 = process.pending.1.saturating_add(tx).min(i64::MAX as u64);
            process.rx_bps = rx as f64 / seconds;
            process.tx_bps = tx as f64 / seconds;
        }
    }

    /// Writes pending counters without clearing them. The engine clears them only after
    /// the surrounding SQLite transaction commits, so transient DB failures do not lose usage.
    pub fn flush(&self, db: &Db) -> rusqlite::Result<()> {
        let hour = crate::now() / 3600 * 3600;
        let (rx, tx) = self.pending_day;
        if rx.saturating_add(tx) > 0 {
            db.conn.execute(
                "INSERT INTO daily_usage(day,rx,tx) VALUES(date('now','localtime'),?1,?2)
                 ON CONFLICT(day) DO UPDATE SET rx=rx+?1, tx=tx+?2",
                params![rx as i64, tx as i64],
            )?;
        }
        for (pid, p) in &self.processes {
            let (rx, tx) = p.pending;
            if rx.saturating_add(tx) == 0 {
                continue;
            }
            db.conn
                .prepare_cached("INSERT OR IGNORE INTO applications(name,path) VALUES(?1,?2)")?
                .execute(params![p.name, p.path])?;
            let app: i64 = db
                .conn
                .prepare_cached("SELECT id FROM applications WHERE name=?1 AND path=?2")?
                .query_row(params![p.name, p.path], |r| r.get(0))?;
            db.conn
                .prepare_cached(
                    "INSERT INTO process_usage(app_id,pid,started_at,hour,rx,tx) VALUES(?1,?2,?3,?4,?5,?6)
                     ON CONFLICT(app_id,pid,started_at,hour) DO UPDATE SET rx=rx+?5, tx=tx+?6",
                )?
                .execute(params![app, pid, p.started_at, hour, rx as i64, tx as i64])?;
        }
        Ok(())
    }

    /// Called only after the transaction containing `flush` commits successfully.
    pub fn commit_flush(&mut self) {
        self.pending_day = (0, 0);
        for process in self.processes.values_mut() {
            process.pending = (0, 0);
        }
        // Forget processes idle for about five minutes so memory stays bounded and PIDs can be reused.
        self.processes.retain(|_, p| p.idle < 300);
    }
}
