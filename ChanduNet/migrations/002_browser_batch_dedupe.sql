-- Browser batches are delivered at least once; this table makes retries idempotent.
CREATE TABLE browser_batches (
  instance TEXT NOT NULL, batch_id TEXT NOT NULL, received_at INTEGER NOT NULL,
  PRIMARY KEY(instance, batch_id)
);
CREATE INDEX idx_browser_batches_received ON browser_batches(received_at);
