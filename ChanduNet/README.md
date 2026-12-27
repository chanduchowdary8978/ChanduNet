# ChanduNet

Privacy-first network monitoring and DNS intelligence for Windows 11 x64.

> **Status:** remediation source revision. It has not been built, run, tested or benchmarked. See [Remediation status](docs/REMEDIATION_STATUS.md) before relying on any figure.

## Features
- Overall adapter traffic, per-browser, per-tab and per-domain usage, with history.
- Measured, estimated, cached and unknown-size browser traffic are shown separately.
- Per-application ETW attribution is currently fail-closed and unavailable until runtime TDH schema decoding is implemented and validated.
- DNS: provider benchmark (UDP and DoH), Windows resolver-cache flush, and reversible system DNS configuration. System DNS lookup history is currently unavailable because ETW DNS parsing is disabled.
- Latency, jitter, packet loss, disconnections, Wi-Fi signal.
- TCP connections and UDP sockets with owning process.
- Background Core without window or taskbar button, global shortcut, optional tray icon.
- Local SQLite storage, CSV export. No account, no telemetry.

## Build and install (on your Windows PC)
1. Install [Rust](https://rustup.rs) (MSVC toolchain), Visual Studio Build Tools with "Desktop development with C++", and Node.js 20 or later. WebView2 is part of Windows 11.
2. Extract the ZIP, open PowerShell in the `ChanduNet` folder.
3. `Set-ExecutionPolicy -Scope Process Bypass`
4. `.\scripts\package.ps1`
5. `.\scripts\install.ps1 -PerProcessAttribution`
6. Load the browser extension as the script describes ([BROWSER_SETUP](docs/BROWSER_SETUP.md)).

Details: [INSTALLATION](docs/INSTALLATION.md).

## Architecture
```
Browser extension --native messaging--> chandunet-host.exe --named pipe--> chandunet-core.exe --> SQLite
                                                   Dashboard (Tauri) ------^        ^-- ETW, IP Helper, ICMP, WLAN
```
See [ARCHITECTURE](docs/ARCHITECTURE.md).

## Dependencies
Rust: tokio, rusqlite (bundled SQLite), windows-sys (part of windows-rs), hickory-resolver, psl, serde, tracing, Tauri 2, winresource.
Web: React, TypeScript, Tailwind CSS, Recharts, Vite. Versions are pinned in `Cargo.lock` and `frontend/package-lock.json`.

## Project structure
| Path | Contents |
|---|---|
| `src/` | Core: `engine` (runtime and commands), `platform` (all Win32 code, startup, tray, hotkey), `monitoring`, `browser`, `dns`, `network`, `analytics`, `database`, `config`, `ipc` |
| `frontend/` | Dashboard UI and Tauri shell |
| `extensions/` | Shared WebExtension code and per-browser manifests |
| `migrations/`, `config/` | Database schema and default settings |
| `scripts/`, `installer/`, `native-messaging/` | Packaging, registration, DNS |
| `docs/` | Guides |

## Configuration
Change settings in the dashboard. Defaults are in `config/default-settings.json`. "Start Core with Windows" is **on** by default.

## Startup behaviour
A per-user `Run` entry launches `chandunet-core.exe --supervise`, which restarts Core after a crash (up to five quick failures).
Closing the dashboard does not stop monitoring. **Settings** has Stop monitoring and Exit.
If the shortcut (Ctrl+Alt+N) is taken by another program, open ChanduNet from the Start menu; that also starts Core.

## DNS and privacy
See [DNS_CONFIGURATION](docs/DNS_CONFIGURATION.md) and [PRIVACY](docs/PRIVACY.md).

## Known limitations
- **Unverified at runtime.** Type-checked with `cargo check` for `x86_64-pc-windows-gnu` and `tsc`. The MSVC release build, linking, PowerShell and NSIS scripts have not been executed.
- **RAM and CPU targets are unmeasured.** Check the Core's private working set (both `chandunet-core.exe` processes) in Task Manager.
- **Per-application bytes are currently unavailable.** ETW collection is disabled until runtime TDH schema decoding and provider-specific validation are implemented. The installer switches for Performance Log Users and elevated collection do not enable attribution in this revision.
- Traffic of shared service hosts (`svchost.exe`) is not split by service.
- **Chromium sizes are estimates** from `Content-Length`; responses without it are counted as "unknown size". Firefox reports sizes. Uploads in Chromium are request-body estimates.
- WebSocket frames, WebRTC and QUIC overhead are not visible to the extension. Service-worker requests appear as "not tied to a tab".
- Incognito/private windows are not monitored.
- ChanduNet does not implement a transparent DNS cache/proxy. Windows and browsers keep using their own DNS caches. DNS ETW history is disabled until schema-aware event parsing is implemented.
- "Total usage" counts physical adapters, including local-network traffic.
- Connection duration starts when ChanduNet first sees it. UDP peers are not available.
- Ping is IPv4 only. Wi-Fi details may require Windows location access.
- Extensions are not store-published or signed. Firefox temporary add-ons disappear on restart.
- Windows 11 x64 only; Windows 10 is untested (system DoH needs Windows 11).

See [REMEDIATION_STATUS](docs/REMEDIATION_STATUS.md) for the exact changes and remaining limitations.
