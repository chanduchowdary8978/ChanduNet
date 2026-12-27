//! One function per IPC command. State is never borrowed across an await.
use super::{request_stop, Shared, State};
use crate::{
    analytics, browser,
    config::Config,
    dns,
    ipc::{Range, Request},
    now,
    platform::{system, ui},
};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;

fn e(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn status(s: &State) -> Value {
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "monitoring": s.config.monitoring_enabled,
        "attribution_error": s.attribution_error,
        "hotkey_failed": ui::HOTKEY_FAILED.load(Ordering::SeqCst),
        "online": s.traffic.online,
    })
}

fn browser_list(s: &State) -> Vec<Value> {
    s.browsers
        .instances
        .iter()
        .map(|(id, i)| {
            let tabs: Vec<Value> = i
                .tabs
                .iter()
                .map(|(tab_id, t)| {
                    let c = t.counters;
                    json!({
                        "tab_id": tab_id, "domain": t.domain, "active": t.active, "opened_at": t.opened_at,
                        "requests": c.requests, "cached": c.cached, "unsized_requests": c.unsized_requests,
                        "rx_measured": c.rx_measured, "rx_estimated": c.rx_estimated,
                        "tx_measured": c.tx_measured, "tx_estimated": c.tx_estimated,
                        "rx": c.rx_measured + c.rx_estimated, "tx": c.tx_measured + c.tx_estimated,
                    })
                })
                .collect();
            json!({
                "instance": id, "browser": i.browser, "version": i.version, "ext_version": i.ext_version,
                "connected": now() - i.last_seen <= browser::CONNECTED_SECS,
                "untabbed": i.untabbed, "tabs": tabs,
            })
        })
        .collect()
}

fn overview(s: &State) -> Result<Value, String> {
    let mut top_apps = analytics::applications(&s.db, Range::Day).map_err(e)?;
    top_apps.truncate(5);
    let mut top_domains = analytics::domains(&s.db, Range::Day).map_err(e)?;
    top_domains.truncate(5);
    let today = s
        .db
        .rows("SELECT rx, tx FROM daily_usage WHERE day=date('now','localtime')", [])
        .map_err(e)?;
    let dns_avg = s
        .db
        .rows(
            "SELECT AVG(latency_ms) AS avg_ms FROM dns_queries WHERE ts>=?1 AND source='server'",
            [now() - 3600],
        )
        .map_err(e)?;
    let connected: Vec<_> =
        s.browsers.instances.values().filter(|i| now() - i.last_seen <= browser::CONNECTED_SECS).collect();
    Ok(json!({
        "status": status(s),
        "rx_bps": s.traffic.rx_bps,
        "tx_bps": s.traffic.tx_bps,
        "quality": s.quality,
        "connections": s.connections.established(),
        "browsers": connected.len(),
        "tabs": connected.iter().map(|i| i.tabs.len()).sum::<usize>(),
        "today": today.first(),
        "top_applications": top_apps,
        "top_domains": top_domains,
        "dns_avg_ms": dns_avg.first().map(|r| r["avg_ms"].clone()),
    }))
}

fn applications(s: &State, range: Range) -> Result<Value, String> {
    let live: Vec<Value> = s
        .traffic
        .processes
        .iter()
        .map(|(pid, p)| {
            json!({
                "pid": pid, "name": p.name, "path": p.path, "started_at": p.started_at,
                "rx_bps": p.rx_bps, "tx_bps": p.tx_bps,
                "rx": p.rx_total, "tx": p.tx_total, "total": p.rx_total + p.tx_total,
            })
        })
        .collect();
    Ok(json!({
        "attribution_error": s.attribution_error,
        "running": live,
        "history": analytics::applications(&s.db, range).map_err(e)?,
    }))
}

fn set_config(s: &mut State, value: Value) -> Result<Value, String> {
    let config: Config = serde_json::from_value(value).map_err(e)?;
    config.validate()?;
    if config.start_with_windows != s.config.start_with_windows {
        system::set_autostart(config.start_with_windows)?;
    }
    ui::configure(&config.hotkey, config.tray_enabled);
    s.db.save_config(&config).map_err(e)?;
    s.config = config;
    Ok(Value::Null)
}

fn export(s: &State, dataset: &str, range: Range) -> Result<Value, String> {
    let rows = match dataset {
        "applications" => analytics::applications(&s.db, range),
        "domains" => analytics::domains(&s.db, range),
        "usage" => analytics::usage(&s.db, 3650),
        "connections" => analytics::connection_history(&s.db),
        "tabs" => analytics::tab_history(&s.db),
        _ => return Err("unknown dataset".into()),
    }
    .map_err(e)?;
    let profile = std::path::PathBuf::from(std::env::var_os("USERPROFILE").ok_or("no user profile")?)
        .canonicalize().map_err(e)?;
    let requested = if s.config.export_dir.is_empty() {
        profile.join("Downloads")
    } else {
        s.config.export_dir.clone().into()
    };
    let dir = requested.canonicalize().map_err(e)?;
    if !dir.starts_with(&profile) || !dir.is_dir() {
        return Err("export directory must resolve to an existing folder inside the current user profile".into());
    }
    // The file name is built from the validated dataset only; existing files are not overwritten.
    let path = dir.join(format!("chandunet-{dataset}-{}.csv", now()));
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&path).map_err(e)?;
    std::io::Write::write_all(&mut file, analytics::to_csv(&rows).as_bytes()).map_err(e)?;
    Ok(json!({ "path": path }))
}

async fn blocking<F>(work: F) -> Result<Value, String>
where
    F: FnOnce() -> Result<(), String> + Send + 'static,
{
    tokio::task::spawn_blocking(work).await.map_err(e)??;
    Ok(Value::Null)
}

pub async fn execute(state: &Shared, request: Request) -> Result<Value, String> {
    match request {
        Request::DnsBenchmark => {
            let config = state.borrow().config.clone();
            let probes = dns::benchmark(config).await;
            dns::store_probes(&state.borrow().db, &probes).map_err(e)?;
            Ok(json!(probes.len()))
        }
        Request::DnsFlush => blocking(dns::flush_cache).await,
        Request::DnsApply { servers, doh } => {
            blocking(move || dns::configure_system(Some((&servers, doh)))).await
        }
        Request::DnsRestore => blocking(|| dns::configure_system(None)).await,
        other => execute_now(&mut state.borrow_mut(), other),
    }
}

fn execute_now(s: &mut State, request: Request) -> Result<Value, String> {
    Ok(match request {
        Request::Status => status(s),
        Request::Overview => overview(s)?,
        Request::Applications { range } => applications(s, range)?,
        Request::AppHistory { app_id } => json!(analytics::app_history(&s.db, app_id).map_err(e)?),
        Request::Browsers => json!({
            "browsers": browser_list(s),
            "process_bytes": analytics::browser_process_bytes(&s.db).map_err(e)?,
        }),
        Request::Domains { range } => json!(analytics::domains(&s.db, range).map_err(e)?),
        Request::TabHistory => json!(analytics::tab_history(&s.db).map_err(e)?),
        Request::Dns => {
            let (history, providers, cache) = analytics::dns(&s.db).map_err(e)?;
            let servers = dns::system_servers();
            json!({
                "provider": dns::provider_name(&servers),
                "servers": servers,
                "available": dns::PROVIDERS.iter()
                    .map(|p| json!({ "name": p.name, "servers": p.servers })).collect::<Vec<_>>(),
                "custom": s.config.custom_dns,
                "history": history,
                "benchmarks": providers,
                "cache": cache.first(),
                "observing": s.config.dns_observe && s.attribution_error.is_none(),
            })
        }
        Request::Quality { minutes } => {
            let (samples, events) = analytics::quality(&s.db, minutes).map_err(e)?;
            json!({ "current": s.quality, "samples": samples, "events": events })
        }
        Request::Connections => json!(s.connections.list()),
        Request::ConnectionHistory => json!(analytics::connection_history(&s.db).map_err(e)?),
        Request::Usage { days } => json!(analytics::usage(&s.db, days).map_err(e)?),
        Request::GetConfig => json!(s.config),
        Request::SetConfig { config } => set_config(s, config)?,
        Request::Export { dataset, range } => export(s, &dataset, range)?,
        Request::ClearHistory => {
            s.traffic = Default::default();
            s.browsers = Default::default();
            s.connections = Default::default();
            s.db.clear_history().map_err(e)?;
            Value::Null
        }
        Request::SetMonitoring { enabled } => {
            s.config.monitoring_enabled = enabled;
            s.db.save_config(&s.config).map_err(e)?;
            Value::Null
        }
        Request::Shutdown => {
            request_stop();
            Value::Null
        }
        Request::BrowserEvent { message } => {
            if !s.config.monitoring_enabled {
                return Err("monitoring_paused".into());
            }
            let batch_id = match &message {
                crate::ipc::BrowserMessage::Batch { batch_id, .. } => batch_id.clone(),
                _ => None,
            };
            s.browsers.handle(&s.db, &s.config, message)?;
            json!({ "monitoring": true, "batch_id": batch_id })
        }
        Request::DnsBenchmark | Request::DnsFlush | Request::DnsApply { .. } | Request::DnsRestore => {
            return Err("handled asynchronously".into())
        }
    })
}
