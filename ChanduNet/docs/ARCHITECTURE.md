# Human-Directed System Design · AI-Assisted Implementation

This architecture was specified and directed by the project owner; AI coding tools generated the implementation. Runtime and performance claims remain subject to the verification boundaries documented below.

# Architecture

## Processes
| Process | Role | Lifetime |
|---|---|---|
| `chandunet-core.exe --supervise` | Waits on Core and restarts it after a crash | Sign-in to exit |
| `chandunet-core.exe` | All monitoring, storage and IPC | Same |
| `chandunet-host.exe` | Native messaging relay, one per browser profile | With the browser |
| `ChanduNet.exe` | UI (WebView2; explicit Tauri `mainBinaryName`) | While open |

## Core runtime
One current-thread Tokio runtime owns all state (`Rc<RefCell<State>>`), so there are no locks between tasks:
sampler (1 s; writes every 10 s), quality, connections and the pipe server. Blocking work (ping, DNS scripts)
uses at most two temporary threads. Two more long-lived threads exist: ETW consumer and UI messages.
No thread is created per tab.

Memory is bounded: caps on clients, message size, tabs, pending rows, DNS events and tracked connections;
idle processes are forgotten; SQLite page cache is 1 MB.

## IPC
`\\.\pipe\chandunet-<user>`: DACL grants only the current user SID, remote clients are rejected, the first
instance flag prevents name takeover, requests are newline-delimited JSON parsed into a closed enum
(`src/ipc/protocol.rs`), maximum 1 MB. Browser messages use the standard 4-byte length framing.

Any program running as you can use the pipe, including settings, history deletion and shutdown. DNS changes
still require a UAC confirmation.

## Data
Usage is aggregated into hourly buckets; `daily_usage` is a long-term aggregate that retention does not prune.
Schema: `migrations/001_init.sql`, versioned by `PRAGMA user_version`. WAL mode. A database failing
`quick_check` is renamed aside and a new one created.

## Attribution sources
| Figure | Source |
|---|---|
| Total and speed | `GetIfTable2`, physical adapters |
| Per process | ETW Microsoft-Windows-Kernel-Network |
| Tab and domain | Browser `webRequest` events |
| DNS history | ETW Microsoft-Windows-DNS-Client |
| Connections | `GetExtendedTcpTable` / `GetExtendedUdpTable` |

These sources measure different things and are not expected to add up.


## Remediation note

ETW process and DNS attribution is fail-closed and disabled in this source revision pending TDH schema-aware decoding. Do not interpret the absence of these figures as zero traffic. See [REMEDIATION_STATUS](REMEDIATION_STATUS.md).
