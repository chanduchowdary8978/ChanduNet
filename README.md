# ChanduNet — Human-Designed Windows Network Intelligence System

**I designed the multi-process architecture, telemetry model, browser integration, IPC boundaries, persistence flows, privacy rules and desktop experience. AI coding tools generated the implementation under my direction.**

ChanduNet is a Windows network-monitoring and DNS-intelligence application designed as a collection of cooperating processes: a Rust monitoring Core, browser extensions, a Native Messaging host, a local IPC contract, SQLite persistence and a Tauri/React dashboard.

The engineering focus is on how measurements from different layers of a Windows machine and its browsers can be collected, represented, persisted and presented without pretending that unlike metrics are directly interchangeable.

## What I designed

I defined the system as distinct components with explicit responsibilities:

- **Core runtime:** owns monitoring tasks, local state, telemetry collection, IPC and persistence.
- **Browser companion:** observes browser request metadata and tab/domain usage through extension APIs.
- **Native Messaging host:** bridges browser extension messages to the local Core.
- **Local IPC:** provides a bounded, typed command surface for the dashboard and browser integration.
- **SQLite layer:** persists usage aggregates, browser batches and local history.
- **Desktop dashboard:** exposes overview, network, traffic and settings workflows.
- **Windows platform layer:** integrates network interfaces, connection tables, ICMP, WLAN, ETW and lifecycle facilities where supported.

## System architecture

ChanduNet is designed as a local, multi-process system. Each process has a narrow responsibility, and the Core is the authority for monitoring state, IPC commands and durable records.

```mermaid
flowchart TB
    subgraph BROWSER["Browser layer"]
      EXT["Chromium / Firefox extensions<br/>Tabs · Request metadata · Byte state"]
      NM["Native Messaging transport"]
      HOST["chandunet-host.exe<br/>Message relay"]
      EXT --> NM --> HOST
    end
    subgraph CORE["Windows Core · Rust / Tokio"]
      INGEST["Browser batch ingestion"]
      ROUTER["Typed command router"]
      MON["Monitoring scheduler"]
      PLATFORM["Windows telemetry adapters<br/>Interfaces · Connections · WLAN · ICMP"]
      MODEL["Telemetry model<br/>Measured · Estimated · Unknown · Unavailable"]
      STORE[("SQLite persistence<br/>Batches · Aggregates · History")]
      INGEST --> MODEL
      MON --> PLATFORM --> MODEL
      ROUTER --> MON
      MODEL <--> STORE
    end
    subgraph DESKTOP["Desktop client"]
      UI["Tauri + React dashboard<br/>Overview · Network · Traffic · Settings"]
      IPC["Current-user named pipe<br/>Bounded, length-framed messages"]
      UI <--> IPC <--> ROUTER
    end
    HOST -->|Validated browser messages| INGEST
    STORE -->|Aggregates and history| UI
    classDef browser fill:#e8f1ff,stroke:#356ac3,color:#142b4d
    classDef core fill:#f1eaff,stroke:#7952b3,color:#30204b
    classDef desktop fill:#e6f5ed,stroke:#27835a,color:#153d2b
    class EXT,NM,HOST browser
    class INGEST,ROUTER,MON,PLATFORM,MODEL,STORE core
    class UI,IPC desktop
```

## Telemetry data flow and trust boundaries

```mermaid
flowchart LR
    B["Browser extension events<br/>Tab / hostname / request bytes"]
    W["Windows telemetry APIs<br/>Adapter / connection / WLAN"]
    BATCH["Stable browser batches<br/>IDs · Retry · Acknowledgement"]
    IPC["Core ingestion and typed IPC"]
    NORMALIZE["Normalize with provenance<br/>Source · Scope · Confidence"]
    DB[("SQLite<br/>Deduplicated durable records")]
    QUERY["Dashboard query model"]
    VIEW["Overview · Network · Traffic"]
    B --> BATCH --> IPC
    W --> IPC
    IPC --> NORMALIZE --> DB --> QUERY --> VIEW
    NOTE["Do not equate adapter totals,<br/>browser request bytes and estimates"]
    NORMALIZE -. measurement semantics .-> NOTE
    classDef source fill:#e8f1ff,stroke:#356ac3,color:#142b4d
    classDef process fill:#f1eaff,stroke:#7952b3,color:#30204b
    classDef data fill:#e6f5ed,stroke:#27835a,color:#153d2b
    class B,W source
    class BATCH,IPC,NORMALIZE,QUERY process
    class DB,VIEW data
```

**Data semantics:** telemetry retains its source and confidence. Missing or unsupported measurements remain unknown/unavailable—not silently converted to zero. Browser-level and adapter-level measurements are complementary, not additive.
## Main data flows

### Browser usage flow
The extension observes tab and request lifecycle events, collects hostname-level metadata and byte counters, distinguishes measured, estimated and unknown sizes, batches updates and sends them through Native Messaging. The host relays the messages to the Core. Stable batch IDs and transactional persistence are used to make retries idempotent.

### Windows telemetry flow
The Core samples adapter-level traffic and collects supported connection, quality and Wi-Fi information through Windows facilities. These measurements have different scopes: adapter totals, browser request bytes and future per-process telemetry should not be treated as the same quantity or expected to sum exactly.

### Dashboard flow
The dashboard sends typed commands through the local IPC interface. The Core owns monitoring state and persistence; the dashboard is a client, not the authority for telemetry or stored records.

## Engineering decisions and why they matter

### 1. Multi-process design instead of one monolithic desktop app
I separated the Core's monitoring lifetime from the dashboard lifetime. Closing the UI should not inherently terminate background monitoring. A supervised Core process can be restarted independently, while the browser host has a lifecycle tied to its browser profile.

### 2. Named-pipe IPC instead of a local HTTP server
The design uses a current-user Windows named pipe, a closed Rust request enum, bounded messages and remote-client rejection. This keeps the control interface local and avoids exposing a listening HTTP endpoint for internal desktop communication. The pipe is still accessible to processes running as the same user; it is not a sandbox.

### 3. Browser APIs complement operating-system telemetry
Windows adapter counters cannot identify which browser tab or domain generated a request. Browser extension APIs add tab/domain context, while Windows APIs provide machine-level network information. The two sources are complementary, not interchangeable.

### 4. Explicit measured, estimated, unknown and unavailable states
Browser transfer sizes can be estimated from response metadata; some requests do not expose a size. ETW parsing for per-process attribution and DNS event history is deliberately disabled in this source revision until runtime TDH schema decoding is implemented and validated. Missing telemetry must not be reported as zero.

### 5. Durable batch acknowledgement
Browser usage is sent in batches. Stable IDs, Core-side deduplication and transactional persistence are designed to prevent duplicate counting and loss around acknowledgement/retry boundaries. The extension retains an in-flight batch until the Core acknowledges it.

### 6. Bounded runtime and IPC
The architecture places limits on clients, message sizes, tabs, pending rows, DNS events and tracked connections. This reduces the chance that one browser profile, large message or noisy event source can cause unbounded memory growth.

### 7. Local-first persistence and privacy
SQLite stores local history and aggregates. The documented privacy model avoids full URLs, query strings, page contents, cookies and form data. The system does not use accounts or upload telemetry.

### 8. Fail closed when telemetry schemas are uncertain
The previous ETW parsing approach used assumed event IDs and fixed offsets. Rather than continue presenting potentially incorrect measurements, this revision disables per-process ETW and DNS event parsing until schema-aware decoding can be implemented and validated. This is a deliberate correctness decision, not a claim that those features currently work.

## Implementation structure

| Area | Responsibility |
|---|---|
| `src/engine/`, `src/main.rs` | Core lifecycle, runtime and command handling |
| `src/ipc/` | Named-pipe protocol and typed request messages |
| `src/platform/` | Windows-specific APIs and lifecycle |
| `src/monitoring/`, `src/network/` | Sampling, quality and connection information |
| `src/browser/`, `extensions/` | Browser message ingestion and extension logic |
| `src/database/`, `migrations/` | SQLite schema and persistence |
| `native-messaging/` | Browser host registration and manifests |
| `frontend/` | Tauri/React desktop dashboard |
| `scripts/`, `installer/` | Packaging, installation and Windows configuration |

## Technology choices

Rust, Tokio, windows-sys, SQLite, Tauri 2, React, TypeScript, Tailwind, Recharts, Vite, browser WebExtensions and PowerShell.

## AI-assisted implementation

I directed the product requirements, process boundaries, telemetry model, browser integration, IPC design, persistence behaviour, privacy expectations and remediation priorities. AI coding tools generated the Rust, TypeScript, JavaScript and PowerShell implementation from those specifications. I refined the design and implementation through source review and iterative corrections. I do not claim to have manually authored every line.

## Build and verification status

The current source revision has not been built, run, tested or benchmarked as a complete Windows release. Static checks are not runtime validation. Per-process ETW attribution and DNS query history are deliberately unavailable pending schema-aware decoding; RAM, CPU, startup and high-tab performance targets are unmeasured. See [ChanduNet remediation status](ChanduNet/docs/REMEDIATION_STATUS.md) and [Testing](docs/TESTING.md).

## Detailed engineering notes

- [System architecture](docs/ARCHITECTURE.md)
- [Feature implementation map](docs/IMPLEMENTATION.md)
- [AI-assisted development and my contribution](docs/AI_ASSISTED_DEVELOPMENT.md)
- [Development guide](docs/DEVELOPMENT.md)
- [Testing and verification](docs/TESTING.md)
- [Privacy model](ChanduNet/docs/PRIVACY.md)
- [Remediation status](ChanduNet/docs/REMEDIATION_STATUS.md)

**Portfolio theme: I design systems across process, platform and data boundaries; AI coding tools help turn those designs into software.**
