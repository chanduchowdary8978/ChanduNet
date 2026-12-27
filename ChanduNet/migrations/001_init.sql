CREATE TABLE applications (
  id INTEGER PRIMARY KEY, name TEXT NOT NULL, path TEXT NOT NULL DEFAULT '', UNIQUE(name, path));
CREATE TABLE process_usage (
  app_id INTEGER NOT NULL REFERENCES applications(id), pid INTEGER NOT NULL, started_at INTEGER NOT NULL,
  hour INTEGER NOT NULL, rx INTEGER NOT NULL DEFAULT 0, tx INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (app_id, pid, started_at, hour));
CREATE INDEX idx_process_usage_hour ON process_usage(hour);

CREATE TABLE browsers (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE);
CREATE TABLE browser_instances (
  id INTEGER PRIMARY KEY, browser_id INTEGER NOT NULL REFERENCES browsers(id), instance TEXT NOT NULL UNIQUE,
  ext_version TEXT, first_seen INTEGER NOT NULL, last_seen INTEGER NOT NULL, last_error TEXT);
CREATE TABLE browser_tabs (
  id INTEGER PRIMARY KEY, instance_id INTEGER NOT NULL REFERENCES browser_instances(id), tab_id INTEGER NOT NULL,
  domain TEXT NOT NULL DEFAULT '', opened_at INTEGER NOT NULL, closed_at INTEGER, close_reason TEXT);
CREATE INDEX idx_tabs_open ON browser_tabs(instance_id, closed_at);

CREATE TABLE domains (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE);
CREATE TABLE tab_usage (
  tab_ref INTEGER NOT NULL REFERENCES browser_tabs(id) ON DELETE CASCADE, domain_id INTEGER NOT NULL, hour INTEGER NOT NULL,
  requests INTEGER NOT NULL, cached INTEGER NOT NULL, unsized_requests INTEGER NOT NULL,
  rx_measured INTEGER NOT NULL, rx_estimated INTEGER NOT NULL, tx_measured INTEGER NOT NULL, tx_estimated INTEGER NOT NULL,
  PRIMARY KEY (tab_ref, domain_id, hour));
CREATE TABLE domain_usage (
  domain_id INTEGER NOT NULL REFERENCES domains(id), browser_id INTEGER NOT NULL REFERENCES browsers(id), hour INTEGER NOT NULL,
  requests INTEGER NOT NULL, cached INTEGER NOT NULL, unsized_requests INTEGER NOT NULL,
  rx_measured INTEGER NOT NULL, rx_estimated INTEGER NOT NULL, tx_measured INTEGER NOT NULL, tx_estimated INTEGER NOT NULL,
  PRIMARY KEY (domain_id, browser_id, hour));
CREATE INDEX idx_domain_usage_hour ON domain_usage(hour);

CREATE TABLE dns_queries (
  id INTEGER PRIMARY KEY, ts INTEGER NOT NULL, name TEXT NOT NULL, qtype INTEGER NOT NULL,
  outcome TEXT NOT NULL, latency_ms REAL, source TEXT NOT NULL, provider TEXT NOT NULL DEFAULT '');
CREATE INDEX idx_dns_ts ON dns_queries(ts);
CREATE TABLE dns_cache_statistics (
  hour INTEGER PRIMARY KEY, lookups INTEGER NOT NULL DEFAULT 0, sent_to_server INTEGER NOT NULL DEFAULT 0);

CREATE TABLE network_samples (
  ts INTEGER PRIMARY KEY, rx_bps REAL NOT NULL, tx_bps REAL NOT NULL, latency_ms REAL, jitter_ms REAL,
  loss_pct REAL, online INTEGER NOT NULL, wifi_ssid TEXT, wifi_signal INTEGER);
CREATE TABLE network_events (ts INTEGER NOT NULL, kind TEXT NOT NULL);
CREATE TABLE network_connections (
  id INTEGER PRIMARY KEY, proto TEXT NOT NULL, local_addr TEXT NOT NULL, local_port INTEGER NOT NULL,
  remote_addr TEXT NOT NULL, remote_port INTEGER NOT NULL, state TEXT NOT NULL, pid INTEGER NOT NULL,
  process TEXT NOT NULL, first_seen INTEGER NOT NULL, last_seen INTEGER NOT NULL);
CREATE INDEX idx_connections_last ON network_connections(last_seen);

CREATE TABLE daily_usage (day TEXT PRIMARY KEY, rx INTEGER NOT NULL DEFAULT 0, tx INTEGER NOT NULL DEFAULT 0);
CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE monitoring_sessions (
  id INTEGER PRIMARY KEY, started_at INTEGER NOT NULL, last_seen INTEGER NOT NULL, clean INTEGER NOT NULL DEFAULT 0);

