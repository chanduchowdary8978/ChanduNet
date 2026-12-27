# ChanduNet — Source and Design Audit

## Repository identity
- Repository: chanduchowdary8978/ChanduNet
- Main application source is nested under ChanduNet/.
- Target: Windows 11 x64.
- Architecture: Rust Core + Tauri/React dashboard + browser extensions + Native Messaging host.

## System design
Browser extension -> Native Messaging host -> current-user named pipe -> Core runtime -> SQLite. Tauri dashboard sends typed commands over the same local IPC boundary. Core collects Windows telemetry and coordinates monitoring, storage, DNS and network commands.

## Major implementation areas
- Core entry points: ChanduNet/src/main.rs and src/bin/chandunet-host.rs
- Engine and IPC: src/engine/, src/ipc/
- Windows integration: src/platform/
- Monitoring and data: src/monitoring/, src/network/, src/database/, migrations/
- Browser companion: extensions/
- Desktop UI: frontend/
- Install and browser registration: scripts/, installer/, native-messaging/

## Technology baseline
Rust/Tokio, windows-sys, SQLite, hickory-resolver, Tauri 2, React, TypeScript, Tailwind, Recharts and Vite.

## Design contribution and implementation authorship
The project owner directed product requirements, process boundaries, browser integration, feature flows, privacy expectations and remediation. AI coding tools generated the source code. See AI_ASSISTED_DEVELOPMENT.md.

## Verification boundary
The nested README and REMEDIATION_STATUS.md explicitly say this revision has not been built, run, tested or benchmarked as a complete Windows release. ETW per-process attribution and DNS event parsing are deliberately disabled pending schema-aware decoding. Performance targets are unmeasured.

## Important technical limitation
Telemetry sources measure different scopes. Browser estimates, adapter totals and any future process-level measurements must not be conflated or expected to sum to one exact total.
