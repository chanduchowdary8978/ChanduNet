//! SQLite persistence: migrations, retention and a generic JSON query helper.
use crate::config::Config;
use rusqlite::{params, types::ValueRef, Connection, Params};
use serde_json::{Map, Value};
use std::path::Path;

const MIGRATIONS: &[&str] = &[
    include_str!("../../migrations/001_init.sql"),
    include_str!("../../migrations/002_browser_batch_dedupe.sql"),
];

pub struct Db {
    pub conn: Connection,
}

impl Db {
    pub fn open(path: &Path) -> rusqlite::Result<Db> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA foreign_keys=ON;
             PRAGMA cache_size=-1024; PRAGMA journal_size_limit=4194304; PRAGMA busy_timeout=2000;",
        )?;
        let version: usize = conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? as usize;
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(version) {
            conn.execute_batch(&format!("BEGIN; {sql}; PRAGMA user_version={}; COMMIT;", i + 1))?;
        }
        Ok(Db { conn })
    }

    pub fn quick_check(&self) -> bool {
        self.conn
            .query_row("PRAGMA quick_check(1)", [], |r| r.get::<_, String>(0))
            .map(|s| s == "ok")
            .unwrap_or(false)
    }

    /// Rows as JSON objects keyed by column name.
    pub fn rows(&self, sql: &str, p: impl Params) -> rusqlite::Result<Vec<Value>> {
        let mut statement = self.conn.prepare_cached(sql)?;
        let names: Vec<String> = statement.column_names().iter().map(|s| s.to_string()).collect();
        let rows = statement.query_map(p, |row| {
            let mut object = Map::new();
            for (i, name) in names.iter().enumerate() {
                let value = match row.get_ref(i)? {
                    ValueRef::Integer(n) => Value::from(n),
                    ValueRef::Real(f) => Value::from(f),
                    ValueRef::Text(t) => Value::from(String::from_utf8_lossy(t).into_owned()),
                    _ => Value::Null,
                };
                object.insert(name.clone(), value);
            }
            Ok(Value::Object(object))
        })?;
        rows.collect()
    }

    pub fn load_config(&self) -> Config {
        self.conn
            .query_row("SELECT value FROM settings WHERE key='config'", [], |r| r.get::<_, String>(0))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_config(&self, config: &Config) -> rusqlite::Result<()> {
        let json = serde_json::to_string(config).unwrap_or_default();
        self.conn
            .execute("INSERT OR REPLACE INTO settings(key,value) VALUES('config',?1)", [json])?;
        Ok(())
    }

    /// Returns the id of `name`, inserting it when missing. `table` is a fixed literal.
    pub fn name_id(&self, table: &str, name: &str) -> rusqlite::Result<i64> {
        self.conn
            .prepare_cached(&format!("INSERT OR IGNORE INTO {table}(name) VALUES(?1)"))?
            .execute([name])?;
        self.conn
            .prepare_cached(&format!("SELECT id FROM {table} WHERE name=?1"))?
            .query_row([name], |r| r.get(0))
    }

    /// Deletes data older than the retention window. Daily totals are kept as long-term aggregates.
    pub fn prune(&self, retention_days: u32) -> rusqlite::Result<()> {
        let cutoff = crate::now() - i64::from(retention_days) * 86_400;
        for sql in [
            "DELETE FROM process_usage WHERE hour < ?1",
            "DELETE FROM tab_usage WHERE hour < ?1",
            "DELETE FROM domain_usage WHERE hour < ?1",
            "DELETE FROM browser_tabs WHERE closed_at IS NOT NULL AND closed_at < ?1",
            "DELETE FROM dns_queries WHERE ts < ?1",
            "DELETE FROM dns_cache_statistics WHERE hour < ?1",
            "DELETE FROM network_samples WHERE ts < ?1",
            "DELETE FROM network_events WHERE ts < ?1",
            "DELETE FROM network_connections WHERE last_seen < ?1",
            "DELETE FROM monitoring_sessions WHERE last_seen < ?1",
            "DELETE FROM browser_batches WHERE received_at < ?1",
        ] {
            self.conn.execute(sql, params![cutoff])?;
        }
        self.conn.execute_batch(
            "DELETE FROM domains WHERE id NOT IN (SELECT domain_id FROM domain_usage)
               AND id NOT IN (SELECT domain_id FROM tab_usage);",
        )
    }

    pub fn clear_history(&self) -> rusqlite::Result<()> {
        self.conn.execute_batch(
            "BEGIN;
             DELETE FROM process_usage; DELETE FROM applications; DELETE FROM tab_usage; DELETE FROM domain_usage;
             DELETE FROM browser_tabs; DELETE FROM browser_instances; DELETE FROM browsers; DELETE FROM domains;
             DELETE FROM dns_queries; DELETE FROM dns_cache_statistics; DELETE FROM network_samples;
             DELETE FROM network_events; DELETE FROM network_connections; DELETE FROM daily_usage;
             DELETE FROM browser_batches; DELETE FROM monitoring_sessions;
             COMMIT; VACUUM;",
        )
    }
}
