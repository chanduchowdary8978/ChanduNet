# ChanduNet remediation status

This source revision applies static safety corrections. It has **not** been executed, built, tested or benchmarked as requested.

## Corrected in source
- Dashboard launch now targets `ChanduNet.exe`, matching the explicit `mainBinaryName` in the Tauri configuration; the previous `chandunet-dashboard.exe` path did not match the configured executable name.
- Browser, process and interface counters use saturating arithmetic and are bounded before SQLite integer persistence.
- Browser usage aggregates and their batch-deduplication ID are persisted in the same SQLite transaction before acknowledgement. A Core crash after acknowledgement cannot discard counters that were waiting in an in-memory flush queue.
- Browser batch state is applied to a private copy and published to memory only after the SQLite transaction commits, so a failed batch can be retried without double-applying in-memory counters.
- Interface/process traffic remains queued until the enclosing SQLite transaction commits; a transient database error does not drain those queues.
- Connection snapshots are assembled from a cloned previous state and replace the live map only after their database transaction commits.
- Clear History also removes browser batch-deduplication records and monitoring-session history.
- Browser batches now carry stable IDs; Core persists batch IDs transactionally to make retries idempotent. A forward migration (`002_browser_batch_dedupe.sql`) is included for existing databases.
- Extension now retains an in-flight batch until Core acknowledges it, and does not clear pending counters merely because `postMessage` returned.
- Native Messaging registry roots are browser-specific for Chrome, Edge, Brave, Opera, Vivaldi and Firefox; unregistration covers the same roots.
- Browser discovery uses known installation locations instead of relying on an incorrect generic App Paths lookup.
- Export paths are canonicalized and constrained to an existing directory inside the current user profile.
- DNS UI language no longer labels inferred resolver behaviour as a direct cache-hit measurement.

## Deliberately disabled rather than guessed
- ETW per-process and DNS event payload parsing is disabled. The previous code used assumed event IDs and fixed byte offsets without runtime TDH schema decoding. Keeping it enabled could silently report incorrect process byte counts and DNS outcomes. Interface totals and IP Helper connection snapshots remain separate capabilities.

## Still not implemented / not certified
- Reliable ETW process byte attribution using runtime TDH metadata and validated provider schemas.
- Reliable ETW DNS query correlation and directly measured DNS cache hit rate.
- A transparent ChanduNet DNS cache/proxy. Windows' existing DNS client cache remains in use; resolver benchmarking and optional system DNS configuration are separate features.
- RAM below 40 MB, CPU targets, startup latency, 50+ tab load, and cross-browser compatibility have not been measured.
- Extension packages are unsigned and not published to browser stores. Store-assigned IDs must be registered after publication.

This is a source-hardening revision, not a production-certified release. It has not been built, tested, run, signed, or benchmarked in this workflow. Per-application ETW attribution and DNS query history remain unavailable; browser service-worker crash durability for unacknowledged in-memory usage is not fully guaranteed. Complete target-machine build, installer, permissions, browser-profile, crash-recovery, load, and performance validation is still required before production deployment.
