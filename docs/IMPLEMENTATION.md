# ChanduNet — Feature and Implementation Map

## Core monitoring

The Core entry point is ChanduNet/src/main.rs. It supports supervised startup, stop and autostart-removal command paths. The engine owns the current-thread Tokio runtime and coordinates sampling, network quality, connection snapshots and named-pipe IPC.

## Browser companion

ChanduNet/extensions/shared/background.js observes browser tab and webRequest events. It stores hostname-level context and request/byte counters, distinguishes measured/estimated/unknown sizes, batches changes and forwards them to the Native Messaging host. It does not inject page scripts or read page content. The Chromium and Firefox manifests declare browser-specific permissions and host setup.

## Native Messaging and IPC

ChanduNet/src/bin/chandunet-host.rs is the native host entry point. The Core named-pipe server uses a current-user DACL, rejects remote clients and parses requests into the closed enum in src/ipc/protocol.rs. Message size and client count are bounded.

## Dashboard

The React frontend contains Overview, Network, Traffic and Settings pages, shared charts/components, polling hooks and a Core service wrapper. Tauri 2 hosts the frontend and forwards typed commands to the Core. The dashboard builds the Core library without the engine feature and acts as an IPC client.

## Monitoring and data

The Rust source is separated into analytics, browser, config, database, DNS, engine, IPC, monitoring, network and platform modules. SQLite migrations define persistent schema. Usage is aggregated into hourly buckets with daily aggregate retention. CSV export and history clearing are exposed through the command protocol.

## DNS tools

The source includes resolver benchmarking, Windows resolver-cache flush and reversible system DNS configuration with explicit elevation. It does not implement a transparent DNS proxy/cache. DNS query history remains unavailable because ETW event parsing is disabled pending schema-aware decoding.

## Windows integration

Platform modules cover system lifecycle, tray/hotkey/UI messages, network interfaces, process/connection information and ETW. PowerShell scripts configure DNS, browsers, native-host registration, install/package and uninstall.

## Current telemetry limitations

- Per-process ETW attribution is disabled until runtime TDH metadata and provider schemas are decoded and validated.
- DNS ETW parsing is disabled; DNS query history and directly measured cache-hit rate are unavailable.
- Chromium transfer sizes use Content-Length estimates; unsized requests are counted separately.
- WebSocket frames, WebRTC and QUIC overhead are not exposed through the extension path.
- No incognito/private-window monitoring.
- Adapter totals include physical-adapter traffic, including local-network traffic.
- RAM/CPU/startup and high-tab performance claims are unmeasured.

## Design principle

The implementation prefers explicit unknown/unavailable states over presenting guessed measurements as facts.
