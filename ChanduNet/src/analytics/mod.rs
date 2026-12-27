//! Read-side queries for the dashboard and CSV export.
use crate::{database::Db, ipc::Range};
use rusqlite::params;
use serde_json::Value;

/// SQLite modifier for the start of the range, in local time.
fn since(range: Range) -> &'static str {
    match range {
        Range::Day => "-0 days",
        Range::Week => "-6 days",
        Range::Month => "-29 days",
    }
}

const SINCE: &str = "CAST(strftime('%s','now','localtime','start of day',?1,'utc') AS INTEGER)";

pub fn applications(db: &Db, range: Range) -> rusqlite::Result<Vec<Value>> {
    db.rows(
        &format!(
            "SELECT a.id, a.name, a.path, SUM(u.rx) AS rx, SUM(u.tx) AS tx, SUM(u.rx+u.tx) AS total
             FROM process_usage u JOIN applications a ON a.id=u.app_id WHERE u.hour >= {SINCE}
             GROUP BY a.id ORDER BY total DESC LIMIT 200"
        ),
        [since(range)],
    )
}

pub fn app_history(db: &Db, app_id: i64) -> rusqlite::Result<Vec<Value>> {
    db.rows(
        "SELECT date(hour,'unixepoch','localtime') AS day, SUM(rx) AS rx, SUM(tx) AS tx
         FROM process_usage WHERE app_id=?1 GROUP BY day ORDER BY day DESC LIMIT 90",
        [app_id],
    )
}

pub fn domains(db: &Db, range: Range) -> rusqlite::Result<Vec<Value>> {
    db.rows(
        &format!(
            "SELECT d.name AS domain, b.name AS browser, SUM(u.requests) AS requests, SUM(u.cached) AS cached,
             SUM(u.unsized_requests) AS unsized_requests,
             SUM(u.rx_measured) AS rx_measured, SUM(u.rx_estimated) AS rx_estimated,
             SUM(u.tx_measured) AS tx_measured, SUM(u.tx_estimated) AS tx_estimated,
             SUM(u.rx_measured+u.rx_estimated+u.tx_measured+u.tx_estimated) AS total
             FROM domain_usage u JOIN domains d ON d.id=u.domain_id JOIN browsers b ON b.id=u.browser_id
             WHERE u.hour >= {SINCE} GROUP BY d.id, b.id ORDER BY total DESC LIMIT 500"
        ),
        [since(range)],
    )
}

pub fn tab_history(db: &Db) -> rusqlite::Result<Vec<Value>> {
    db.rows(
        "SELECT b.name AS browser, t.domain, t.opened_at, t.closed_at, t.close_reason,
         COALESCE(SUM(u.requests),0) AS requests,
         COALESCE(SUM(u.rx_measured+u.rx_estimated),0) AS rx, COALESCE(SUM(u.tx_measured+u.tx_estimated),0) AS tx
         FROM browser_tabs t JOIN browser_instances i ON i.id=t.instance_id JOIN browsers b ON b.id=i.browser_id
         LEFT JOIN tab_usage u ON u.tab_ref=t.id
         WHERE t.closed_at IS NOT NULL GROUP BY t.id ORDER BY t.closed_at DESC LIMIT 300",
        [],
    )
}

pub fn dns(db: &Db) -> rusqlite::Result<(Vec<Value>, Vec<Value>, Vec<Value>)> {
    let history = db.rows(
        "SELECT ts, name, qtype, outcome, latency_ms, source FROM dns_queries
         WHERE source!='benchmark' ORDER BY id DESC LIMIT 200",
        [],
    )?;
    let providers = db.rows(
        "SELECT provider, COUNT(*) AS probes, AVG(latency_ms) AS avg_ms, MIN(latency_ms) AS min_ms,
         SUM(outcome='failed') AS failures, SUM(outcome='timeout') AS timeouts, MAX(ts) AS last_run
         FROM dns_queries WHERE source='benchmark' AND ts >= ?1 GROUP BY provider ORDER BY avg_ms IS NULL, avg_ms",
        [crate::now() - 86_400],
    )?;
    let cache = db.rows(
        "SELECT COALESCE(SUM(lookups),0) AS lookups, COALESCE(SUM(sent_to_server),0) AS sent_to_server,
         (SELECT COUNT(*) FROM dns_queries WHERE source!='benchmark' AND outcome IN ('failed','timeout') AND ts>=?1)
           AS failures
         FROM dns_cache_statistics WHERE hour >= ?1",
        [crate::now() - 86_400],
    )?;
    Ok((history, providers, cache))
}

pub fn quality(db: &Db, minutes: u32) -> rusqlite::Result<(Vec<Value>, Vec<Value>)> {
    let minutes = minutes.clamp(5, 60 * 24 * 30);
    let from = crate::now() - i64::from(minutes) * 60;
    // Down-sample to at most ~300 points.
    let bucket = i64::from(minutes * 60 / 300).max(1);
    let samples = db.rows(
        "SELECT (ts/?2)*?2 AS ts, AVG(rx_bps) AS rx_bps, AVG(tx_bps) AS tx_bps, AVG(latency_ms) AS latency_ms,
         AVG(jitter_ms) AS jitter_ms, AVG(loss_pct) AS loss_pct, AVG(wifi_signal) AS wifi_signal
         FROM network_samples WHERE ts >= ?1 GROUP BY ts/?2 ORDER BY ts",
        params![from, bucket],
    )?;
    let events = db.rows("SELECT ts, kind FROM network_events ORDER BY ts DESC LIMIT 100", [])?;
    Ok((samples, events))
}

pub fn connection_history(db: &Db) -> rusqlite::Result<Vec<Value>> {
    db.rows(
        "SELECT proto, process, pid, local_port, remote_addr, remote_port, state, first_seen, last_seen
         FROM network_connections ORDER BY last_seen DESC LIMIT 500",
        [],
    )
}

pub fn usage(db: &Db, days: u32) -> rusqlite::Result<Vec<Value>> {
    db.rows(
        "SELECT day, rx, tx, rx+tx AS total FROM daily_usage ORDER BY day DESC LIMIT ?1",
        [days.clamp(1, 3650)],
    )
}

/// Bytes per known browser process today, to show how much the extension could not attribute.
pub fn browser_process_bytes(db: &Db) -> rusqlite::Result<Vec<Value>> {
    db.rows(
        &format!(
            "SELECT lower(a.name) AS process, SUM(u.rx) AS rx, SUM(u.tx) AS tx FROM process_usage u
             JOIN applications a ON a.id=u.app_id WHERE u.hour >= {SINCE}
             AND lower(a.name) IN ('chrome.exe','msedge.exe','brave.exe','firefox.exe','opera.exe','vivaldi.exe')
             GROUP BY lower(a.name)"
        ),
        [since(Range::Day)],
    )
}

fn csv_cell(value: &Value) -> String {
    let mut text = match value {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    // Stop spreadsheet applications from treating a cell as a formula.
    if value.is_string() && text.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        text.insert(0, '\'');
    }
    if text.contains([',', '"', '\n', '\r']) {
        text = format!("\"{}\"", text.replace('"', "\"\""));
    }
    text
}

pub fn to_csv(rows: &[Value]) -> String {
    let Some(first) = rows.first().and_then(Value::as_object) else { return String::new() };
    let columns: Vec<&String> = first.keys().collect();
    let mut out = columns.iter().map(|c| c.as_str()).collect::<Vec<_>>().join(",") + "\r\n";
    for row in rows {
        let line: Vec<String> = columns.iter().map(|c| csv_cell(&row[c.as_str()])).collect();
        out.push_str(&line.join(","));
        out.push_str("\r\n");
    }
    out
}
