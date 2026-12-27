//! Browser, tab and domain analytics fed by extension batches.
use crate::{
    config::Config,
    database::Db,
    ipc::{BrowserMessage, Counters, TabInfo, UsageDelta},
    now,
};
use rusqlite::params;
use std::collections::HashMap;

const MAX_INSTANCES: usize = 32;
const MAX_TABS: usize = 1000;
const MAX_BATCH: usize = 2000;
/// Extensions ping every 30 s; after this long they are shown as disconnected.
pub const CONNECTED_SECS: i64 = 90;
const LOST_SECS: i64 = 300;

#[derive(Clone)]
pub struct Tab {
    row: i64,
    pub domain: String,
    pub active: bool,
    pub opened_at: i64,
    pub counters: Counters,
}

#[derive(Clone)]
pub struct Instance {
    row: i64,
    browser_row: i64,
    pub browser: String,
    pub version: String,
    pub ext_version: String,
    pub last_seen: i64,
    pub tabs: HashMap<i64, Tab>,
    /// Traffic the browser could not tie to a tab (service workers, browser internals).
    pub untabbed: Counters,
}

#[derive(Default)]
pub struct Browsers {
    pub instances: HashMap<String, Instance>,
    pending_lost: Vec<String>,
}

/// Lower-cases and validates a hostname; anything URL-like is rejected.
pub fn clean_host(host: &str) -> Option<String> {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let ok = !host.is_empty()
        && host.len() <= 253
        && host.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '.' | '_' | ':' | '[' | ']'));
    ok.then_some(host)
}

/// Groups subdomains under the registrable domain (public suffix aware).
pub fn registrable(host: &str) -> String {
    if host.parse::<std::net::IpAddr>().is_ok() || host.starts_with('[') {
        return host.to_string();
    }
    psl::domain_str(host).unwrap_or(host).to_string()
}

fn label(text: &str, max: usize) -> String {
    text.chars().filter(|c| !c.is_control()).take(max).collect()
}

fn domain_for(host: &str, config: &Config) -> Option<String> {
    let host = clean_host(host)?;
    Some(if config.store_full_hostnames { host } else { registrable(&host) })
}

fn close_row(db: &Db, row: i64, reason: &str) -> rusqlite::Result<()> {
    db.conn
        .prepare_cached("UPDATE browser_tabs SET closed_at=?2, close_reason=?3 WHERE id=?1")?
        .execute(params![row, now(), reason])?;
    Ok(())
}

impl Browsers {
    pub fn handle(&mut self, db: &Db, config: &Config, message: BrowserMessage) -> Result<(), String> {
        let e = |e: rusqlite::Error| e.to_string();
        match message {
            BrowserMessage::Hello { instance, browser, browser_version, ext_version } => {
                if instance.is_empty() || instance.len() > 64 {
                    return Err("invalid instance".into());
                }
                if self.instances.len() >= MAX_INSTANCES && !self.instances.contains_key(&instance) {
                    return Err("too many browser instances".into());
                }
                let tx = db.conn.unchecked_transaction().map_err(e)?;
                let browser = label(&browser, 32);
                let browser_row = db.name_id("browsers", &browser).map_err(e)?;
                db.conn
                    .execute(
                        "INSERT INTO browser_instances(browser_id,instance,ext_version,first_seen,last_seen)
                         VALUES(?1,?2,?3,?4,?4)
                         ON CONFLICT(instance) DO UPDATE SET browser_id=?1, ext_version=?3, last_seen=?4",
                        params![browser_row, instance, label(&ext_version, 16), now()],
                    )
                    .map_err(e)?;
                let row: i64 = db
                    .conn
                    .query_row("SELECT id FROM browser_instances WHERE instance=?1", [&instance], |r| r.get(0))
                    .map_err(e)?;
                if !self.instances.contains_key(&instance) {
                    // Rows still open belong to a previous run that crashed or was killed.
                    db.conn
                        .execute(
                            "UPDATE browser_tabs SET closed_at=?2, close_reason='lost'
                             WHERE instance_id=?1 AND closed_at IS NULL",
                            params![row, now()],
                        )
                        .map_err(e)?;
                }
                tx.commit().map_err(e)?;
                let entry = self.instances.entry(instance).or_insert_with(|| Instance {
                    row,
                    browser_row,
                    browser: String::new(),
                    version: String::new(),
                    ext_version: String::new(),
                    last_seen: 0,
                    tabs: HashMap::new(),
                    untabbed: Counters::default(),
                });
                entry.row = row;
                entry.browser_row = browser_row;
                entry.browser = browser;
                entry.version = label(&browser_version, 32);
                entry.ext_version = label(&ext_version, 16);
                entry.last_seen = now();
                Ok(())
            }
            BrowserMessage::Ping { instance } => {
                self.instances.get_mut(&instance).ok_or("unknown_instance")?.last_seen = now();
                Ok(())
            }
            BrowserMessage::Error { instance, message } => {
                db.conn
                    .execute(
                        "UPDATE browser_instances SET last_error=?2 WHERE instance=?1",
                        params![instance, label(&message, 200)],
                    )
                    .map_err(e)?;
                Ok(())
            }
            BrowserMessage::Batch { instance, batch_id, full, tabs, closed, usage } => {
                if tabs.len() > MAX_TABS || closed.len() > MAX_BATCH || usage.len() > MAX_BATCH {
                    return Err("batch too large".into());
                }
                if batch_id.as_ref().is_some_and(|id| id.is_empty() || id.len() > 80) {
                    return Err("invalid batch id".into());
                }
                // Work against a private copy. Database errors must not leave partially
                // applied counters or tab mutations in memory when the extension retries.
                let mut state = self.instances.get(&instance).cloned().ok_or("unknown_instance")?;
                state.last_seen = now();
                let mut domain_deltas: HashMap<(String, i64), Counters> = HashMap::new();
                let mut tab_deltas: HashMap<(i64, String), Counters> = HashMap::new();
                let tx = db.conn.unchecked_transaction().map_err(e)?;
                if let Some(id) = batch_id {
                    let inserted = db.conn.execute(
                        "INSERT OR IGNORE INTO browser_batches(instance,batch_id,received_at) VALUES(?1,?2,?3)",
                        params![instance, id, now()],
                    ).map_err(e)?;
                    if inserted == 0 {
                        tx.commit().map_err(e)?;
                        return Ok(());
                    }
                }
                if full {
                    let open: std::collections::HashSet<i64> = tabs.iter().map(|t| t.id).collect();
                    let gone: Vec<i64> = state.tabs.keys().filter(|id| !open.contains(id)).copied().collect();
                    for id in gone {
                        if let Some(tab) = state.tabs.remove(&id) {
                            close_row(db, tab.row, "closed").map_err(e)?;
                        }
                    }
                }
                for tab in tabs {
                    Self::upsert_tab(db, config, &mut state, tab).map_err(e)?;
                }
                for UsageDelta { tab_id, host, mut counters } in usage {
                    counters.clamp();
                    let Some(domain) = domain_for(&host, config) else { continue };
                    domain_deltas.entry((domain.clone(), state.browser_row)).or_default().add(&counters);
                    match state.tabs.get_mut(&tab_id) {
                        Some(tab) => {
                            tab.counters.add(&counters);
                            if config.tab_history {
                                tab_deltas.entry((tab.row, domain)).or_default().add(&counters);
                            }
                        }
                        None => state.untabbed.add(&counters),
                    }
                }
                for id in closed {
                    if let Some(tab) = state.tabs.remove(&id) {
                        close_row(db, tab.row, "closed").map_err(e)?;
                    }
                }
                // Persist usage in the same transaction as the batch ID. If Core crashes
                // after acknowledging this batch, a retry is safely deduplicated without
                // losing counters that were only waiting in RAM for the next periodic flush.
                for ((domain, browser), counters) in domain_deltas {
                    let domain_id = db.name_id("domains", &domain).map_err(e)?;
                    db.conn
                        .prepare_cached(
                            "INSERT INTO domain_usage VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)
                             ON CONFLICT(domain_id,browser_id,hour) DO UPDATE SET requests=requests+?4, cached=cached+?5,
                             unsized_requests=unsized_requests+?6, rx_measured=rx_measured+?7, rx_estimated=rx_estimated+?8,
                             tx_measured=tx_measured+?9, tx_estimated=tx_estimated+?10",
                        )
                        .map_err(e)?
                        .execute(params![
                            domain_id, browser, now() / 3600 * 3600, counters.requests as i64,
                            counters.cached as i64, counters.unsized_requests as i64, counters.rx_measured as i64,
                            counters.rx_estimated as i64, counters.tx_measured as i64, counters.tx_estimated as i64
                        ])
                        .map_err(e)?;
                }
                for ((tab, domain), counters) in tab_deltas {
                    let domain_id = db.name_id("domains", &domain).map_err(e)?;
                    db.conn
                        .prepare_cached(
                            "INSERT INTO tab_usage SELECT ?1,?2,?3,?4,?5,?6,?7,?8,?9,?10
                             WHERE EXISTS (SELECT 1 FROM browser_tabs WHERE id=?1)
                             ON CONFLICT(tab_ref,domain_id,hour) DO UPDATE SET requests=requests+?4, cached=cached+?5,
                             unsized_requests=unsized_requests+?6, rx_measured=rx_measured+?7, rx_estimated=rx_estimated+?8,
                             tx_measured=tx_measured+?9, tx_estimated=tx_estimated+?10",
                        )
                        .map_err(e)?
                        .execute(params![
                            tab, domain_id, now() / 3600 * 3600, counters.requests as i64,
                            counters.cached as i64, counters.unsized_requests as i64, counters.rx_measured as i64,
                            counters.rx_estimated as i64, counters.tx_measured as i64, counters.tx_estimated as i64
                        ])
                        .map_err(e)?;
                }
                tx.commit().map_err(e)?;

                // Commit in-memory state only after SQLite has accepted the whole batch.
                self.instances.insert(instance, state);
                Ok(())
            }
        }
    }

    fn upsert_tab(db: &Db, config: &Config, state: &mut Instance, info: TabInfo) -> rusqlite::Result<()> {
        let domain = domain_for(&info.host, config).unwrap_or_default();
        if let Some(tab) = state.tabs.get_mut(&info.id) {
            tab.active = info.active;
            if tab.domain != domain {
                tab.domain = domain;
                db.conn
                    .prepare_cached("UPDATE browser_tabs SET domain=?2 WHERE id=?1")?
                    .execute(params![tab.row, if config.tab_history { tab.domain.as_str() } else { "" }])?;
            }
        } else if state.tabs.len() < MAX_TABS {
            db.conn
                .prepare_cached("INSERT INTO browser_tabs(instance_id,tab_id,domain,opened_at) VALUES(?1,?2,?3,?4)")?
                .execute(params![state.row, info.id, if config.tab_history { domain.as_str() } else { "" }, now()])?;
            state.tabs.insert(
                info.id,
                Tab {
                    row: db.conn.last_insert_rowid(),
                    domain,
                    active: info.active,
                    opened_at: now(),
                    counters: Counters::default(),
                },
            );
        }
        Ok(())
    }

    /// Closes stale tabs in the caller's SQLite transaction. Browser usage itself is
    /// persisted atomically with each acknowledged batch, not deferred in RAM.
    pub fn flush(&mut self, db: &Db) -> rusqlite::Result<()> {
        self.pending_lost.clear();
        let cutoff = now() - LOST_SECS;
        for (key, instance) in self.instances.iter().filter(|(_, i)| i.last_seen < cutoff) {
            for tab in instance.tabs.values() {
                close_row(db, tab.row, "lost")?;
            }
            self.pending_lost.push(key.clone());
        }
        Ok(())
    }

    /// Called only after the transaction containing `flush` commits successfully.
    pub fn commit_flush(&mut self) {
        for key in self.pending_lost.drain(..) {
            self.instances.remove(&key);
        }
    }
}
