//! Core runtime: one current-thread Tokio loop that owns all state, plus the pipe server.
mod commands;
mod server;

use crate::{
    browser::Browsers,
    config::Config,
    database::Db,
    monitoring::Traffic,
    network::{self, Connections, Quality},
    now,
    platform::{etw, net, system, ui},
};
use rusqlite::params;
use std::{cell::RefCell, rc::Rc, time::Duration};
use tokio::sync::Notify;

pub struct State {
    pub db: Db,
    pub config: Config,
    pub traffic: Traffic,
    pub browsers: Browsers,
    pub connections: Connections,
    pub quality: Quality,
    /// None while ETW is running, otherwise why per-process data is unavailable.
    pub attribution_error: Option<String>,
    pub session: i64,
    was_online: bool,
}

pub type Shared = Rc<RefCell<State>>;

static STOP: Notify = Notify::const_new();

pub fn request_stop() {
    STOP.notify_one();
}

const FLUSH_EVERY: u64 = 10;

fn flush(state: &mut State) -> rusqlite::Result<()> {
    let tx = state.db.conn.unchecked_transaction()?;
    state.traffic.flush(&state.db)?;
    state.browsers.flush(&state.db)?;
    state
        .db
        .conn
        .execute("UPDATE monitoring_sessions SET last_seen=?2 WHERE id=?1", params![state.session, now()])?;
    tx.commit()?;
    state.traffic.commit_flush();
    state.browsers.commit_flush();
    Ok(())
}

fn log_error(what: &str, result: rusqlite::Result<()>) {
    if let Err(e) = result {
        tracing::warn!("{what}: {e}");
    }
}

pub fn run() -> Result<(), String> {
    let dir = system::data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("chandunet.db");
    let db = match Db::open(&path) {
        Ok(db) if db.quick_check() => db,
        _ => {
            // Keep the damaged file for the user and start fresh.
            tracing::error!("database failed integrity check; moving it aside");
            let _ = std::fs::rename(&path, dir.join(format!("chandunet.corrupt-{}.db", now())));
            Db::open(&path).map_err(|e| e.to_string())?
        }
    };
    let config = db.load_config();
    let e = |e: rusqlite::Error| e.to_string();
    db.conn
        .execute("INSERT INTO monitoring_sessions(started_at,last_seen) VALUES(?1,?1)", [now()])
        .map_err(e)?;
    let session = db.conn.last_insert_rowid();
    db.conn
        .execute("UPDATE browser_tabs SET closed_at=?1, close_reason='lost' WHERE closed_at IS NULL", [now()])
        .map_err(e)?;
    log_error("prune", db.prune(config.retention_days));
    db.conn.set_prepared_statement_cache_capacity(24);

    // Keep the Run entry in step with the setting (on by default).
    if let Err(error) = system::set_autostart(config.start_with_windows) {
        tracing::warn!("autostart: {error}");
    }
    let attribution_error = etw::start(config.dns_observe).err();
    ui::configure(&config.hotkey, config.tray_enabled);
    ui::start(request_stop);

    let state: Shared = Rc::new(RefCell::new(State {
        db,
        config,
        traffic: Traffic::default(),
        browsers: Browsers::default(),
        connections: Connections::default(),
        quality: Quality::default(),
        attribution_error,
        session,
        was_online: true,
    }));

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(2)
        .thread_keep_alive(Duration::from_secs(5))
        .build()
        .map_err(|e| e.to_string())?;
    let local = tokio::task::LocalSet::new();
    local.block_on(&runtime, async {
        tokio::task::spawn_local(sampler(state.clone()));
        tokio::task::spawn_local(quality(state.clone()));
        tokio::task::spawn_local(connections(state.clone()));
        tokio::select! {
            result = server::serve(state.clone()) => result,
            _ = STOP.notified() => Ok(()),
        }
    })?;

    etw::stop();
    let mut s = state.borrow_mut();
    log_error("final flush", flush(&mut s));
    log_error(
        "session end",
        s.db.conn
            .execute("UPDATE monitoring_sessions SET clean=1 WHERE id=?1", [s.session])
            .map(drop),
    );
    Ok(())
}

/// Once a second: speeds and ETW counters. Every ten seconds: batched writes.
async fn sampler(state: Shared) {
    let mut tick = tokio::time::interval(Duration::from_secs(1));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut count = 0u64;
    let mut last = std::time::Instant::now();
    loop {
        tick.tick().await;
        count += 1;
        let mut s = state.borrow_mut();
        let (bytes, dns) = etw::drain();
        let seconds = last.elapsed().as_secs_f64().max(0.001);
        last = std::time::Instant::now();
        if s.config.monitoring_enabled {
            s.traffic.sample_interfaces(net::interface_totals());
            s.traffic.attribute(bytes, seconds);
            if s.config.dns_observe {
                let result = crate::dns::store_observed(&s.db, &s.config, dns);
                log_error("dns", result);
            }
        } else {
            // Paused: discard, and forget the baseline so the pause is not counted on resume.
            s.traffic = Traffic::default();
        }
        if count % FLUSH_EVERY == 0 {
            let result = flush(&mut s);
            log_error("flush", result);
        }
        if count % 3600 == 0 {
            let days = s.config.retention_days;
            log_error("prune", s.db.prune(days));
        }
    }
}

async fn quality(state: Shared) {
    loop {
        let (interval, enabled, target) = {
            let s = state.borrow();
            (
                s.config.quality_interval_s,
                s.config.monitoring_enabled,
                s.config.quality_enabled.then(|| s.config.ping_target.parse().ok()).flatten(),
            )
        };
        if enabled {
            let quality = tokio::task::spawn_blocking(move || network::measure(target)).await.unwrap_or_default();
            let mut s = state.borrow_mut();
            let online = s.traffic.online && quality.loss_pct.map_or(true, |l| l < 100.0);
            if online != s.was_online {
                s.was_online = online;
                let kind = if online { "reconnected" } else { "disconnected" };
                log_error(
                    "event",
                    s.db.conn.execute("INSERT INTO network_events VALUES(?1,?2)", params![now(), kind]).map(drop),
                );
            }
            let result = s.db.conn.execute(
                "INSERT OR REPLACE INTO network_samples VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![
                    now(),
                    s.traffic.rx_bps,
                    s.traffic.tx_bps,
                    quality.latency_ms,
                    quality.jitter_ms,
                    quality.loss_pct,
                    online,
                    quality.wifi_ssid,
                    quality.wifi_signal
                ],
            );
            log_error("sample", result.map(drop));
            s.quality = quality;
        }
        tokio::time::sleep(Duration::from_secs(interval.max(5))).await;
    }
}

async fn connections(state: Shared) {
    loop {
        let interval = {
            let mut s = state.borrow_mut();
            let s = &mut *s;
            if s.config.monitoring_enabled {
                let result = s.connections.refresh(&s.db, s.config.connection_history);
                log_error("connections", result);
            }
            s.config.connections_interval_s
        };
        tokio::time::sleep(Duration::from_secs(interval.max(2))).await;
    }
}
