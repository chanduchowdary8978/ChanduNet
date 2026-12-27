# ChanduNet — Human-Designed Network Intelligence · AI-Assisted Implementation

**Privacy-first network monitoring and DNS intelligence for Windows 11 x64.**

> The project owner directed the product concept, architecture, process boundaries, browser integration, feature requirements, data flows, privacy expectations and iterative remediation. AI coding tools generated the source code under that direction. This is a human-directed system design with AI-assisted code generation.

## What the system is designed to do

- Overall adapter traffic and throughput.
- Browser, tab and domain usage with history.
- Separate measured, estimated, cached and unknown-size browser traffic.
- Network quality: latency, jitter, packet loss, disconnections and Wi-Fi signal.
- TCP connections and UDP sockets with owning process where available.
- DNS resolver benchmark, Windows resolver-cache flush and reversible system DNS configuration.
- Local SQLite storage and CSV export.
- Background Core, crash supervision, global shortcut and optional tray.
- Browser extension integration through Native Messaging.

## Architecture

    Browser extension
       -> Native Messaging host
       -> current-user named pipe
       -> Core runtime
       -> SQLite

    Tauri dashboard
       -> typed IPC client
       -> Core named pipe

See docs/ARCHITECTURE.md for process lifetimes, bounded runtime, IPC protocol, storage and telemetry sources.

## Important current limitations

- Per-application ETW attribution is fail-closed and unavailable until runtime TDH schema decoding is implemented and validated.
- System DNS query history is unavailable because ETW DNS parsing is disabled.
- No transparent DNS proxy/cache is implemented.
- Chromium response sizes are estimates from Content-Length; missing sizes remain unknown.
- WebSocket frames, WebRTC and QUIC overhead are not visible to the extension; incognito/private windows are ignored.
- RAM, CPU, startup and large-tab performance targets are unmeasured.
- The source revision has not been built, run, tested or benchmarked as a complete Windows release. Static checks are not runtime validation.
- Extensions are unsigned and not store-published. Windows 11 x64 is the intended platform; Windows 10 is untested.

Read docs/REMEDIATION_STATUS.md, docs/PRIVACY.md and docs/DNS_CONFIGURATION.md before relying on the measurements or exposing the system to a network.

## Build and install

Requirements: Rust MSVC toolchain, Visual Studio Build Tools with Desktop development with C++, Node.js 20+, and WebView2.

From this project directory:

    Set-ExecutionPolicy -Scope Process Bypass
    .\scripts\package.ps1
    .\scripts\install.ps1

Load the browser extension as described in docs/BROWSER_SETUP.md. See docs/INSTALLATION.md for the full procedure.

## Project positioning

**Human-directed system design · AI-generated implementation · explicitly documented runtime boundaries.**
