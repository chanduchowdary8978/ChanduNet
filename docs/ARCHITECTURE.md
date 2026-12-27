# ChanduNet — Portfolio-Level System Architecture

## Design objective

ChanduNet is designed as a Windows network-intelligence system that combines low-level host telemetry, browser-observed usage, DNS utilities, local persistence and a desktop dashboard. The architecture separates the monitoring Core, browser companion, native-messaging bridge and UI process.

## Process topology

    Browser extension
       | browser webRequest events
       v
    Native Messaging host
       | 4-byte length-framed JSON
       v
    Browser message handler in Core
       |
       v
    Current-thread Tokio runtime
       |-- sampler
       |-- quality monitor
       |-- connection snapshots
       |-- named-pipe server
       |-- SQLite persistence
       |
       +---- ETW / IP Helper / ICMP / WLAN / DNS tools

    Tauri + React dashboard
       | typed commands over Tauri IPC
       v
    Core named pipe

## Process responsibilities

| Process | Responsibility |
|---|---|
| chandunet-core.exe --supervise | Starts Core and restarts after rapid crashes, with a bounded retry count |
| chandunet-core.exe | Monitoring runtime, telemetry, persistence and local IPC |
| chandunet-host.exe | Browser Native Messaging relay, one per browser profile |
| ChanduNet.exe | Tauri/WebView2 dashboard |

## Core runtime design

The architecture document describes a current-thread Tokio runtime owning state through Rc<RefCell<State>>, avoiding cross-task locks. Sampling, quality, connection and pipe tasks share that runtime. Blocking work is bounded to a small number of temporary threads; ETW and UI-message handling use dedicated threads. No thread is created per browser tab.

The runtime applies caps to clients, message sizes, tabs, pending rows, DNS events and tracked connections. Idle processes are forgotten and SQLite page cache is constrained.

## IPC contract

The Core exposes a named pipe scoped to the current Windows user. The pipe DACL is built for the current user SID, remote clients are rejected, first-instance creation prevents name takeover, and the request protocol is newline-delimited JSON parsed into a closed Rust enum. Message size is bounded. Browser messages use Native Messaging's length framing.

The dashboard and any other same-user process can access the pipe. It is a local user boundary, not a sandbox against processes already running as that user.

## Persistence

SQLite stores hourly usage aggregates and long-term daily usage. Schema migrations are versioned through PRAGMA user_version. WAL mode is used. Database integrity is checked; a database failing quick_check is renamed aside and a new database is created.

## Telemetry sources and interpretation

| Measurement | Source |
|---|---|
| Adapter totals and speed | Windows GetIfTable2 |
| Per-process traffic | ETW Kernel-Network provider (currently disabled pending safe schema decoding) |
| Tab/domain usage | Browser webRequest events |
| DNS history | ETW DNS-Client provider (currently disabled pending safe schema decoding) |
| TCP/UDP connections | GetExtendedTcpTable / GetExtendedUdpTable |
| Network quality | ICMP and WLAN-related Windows APIs |

These sources measure different scopes and are not expected to sum to one total. Browser sizes may be estimated or unknown. Disabled ETW data is unavailable, not zero.

## Browser data path

The extension observes request lifecycle events without modifying or delaying requests. It records hostnames and byte counters, not full URLs, titles or page contents. It batches tab and usage deltas, retains an in-flight batch until acknowledged and uses stable batch IDs for Core-side deduplication. Native-port identity checks prevent delayed disconnect events from corrupting a newer connection.

## Design trade-offs

- Process separation isolates UI lifetime from monitoring lifetime.
- Named-pipe IPC keeps the Core local and avoids a listening HTTP service.
- Closed enums and bounded messages constrain the IPC contract.
- SQLite provides local history without accounts or cloud sync.
- Browser APIs provide tab/domain context unavailable from adapter totals.
- ETW schema uncertainty is handled by disabling unsafe attribution rather than reporting guessed values.

## Current implementation boundary

This architecture describes the source design. Per-process ETW and DNS parsing are deliberately disabled. The source revision has not been built, run, tested or benchmarked as a complete Windows release. See ChanduNet/docs/REMEDIATION_STATUS.md.
