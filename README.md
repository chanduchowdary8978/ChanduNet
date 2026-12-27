# ChanduNet — Human-Designed Network Intelligence, AI-Assisted Implementation

**A Windows 11 network-monitoring system with a native Core, browser companion, local IPC, SQLite storage and a Tauri dashboard.**

> **Engineering approach:** The project owner directed the product requirements, system architecture, process boundaries, browser integration, data flows, privacy expectations, feature behaviour and iterative remediation. AI coding tools generated the source code under that direction. This is human-directed system design with AI-assisted implementation—not a claim of manually authored source code.

## What it is

The application is designed to bring together Windows network telemetry, browser-level domain/tab usage, DNS tools, connection visibility and a local desktop dashboard. It is built as multiple cooperating processes rather than a single monolithic UI.

The active source tree is under ChanduNet/. The detailed source README and technical documents are there.

## Architecture

    Browser extension
          |
          | Native Messaging
          v
    chandunet-host.exe
          |
          | current-user named pipe
          v
    chandunet-core.exe  <---- ETW / IP Helper / ICMP / WLAN
          |
          +---- SQLite
          ^
          |
    Tauri + React dashboard

The Core owns monitoring and persistence. The browser extension observes browser request metadata and sends bounded batches through a native-messaging host. The dashboard uses a typed IPC request surface. The design uses a current-user-only named pipe and a closed request enum rather than exposing a local HTTP API.

## Designed capabilities

- Adapter-level traffic and throughput.
- Browser, tab and registrable-domain usage from browser extensions.
- Separate measured, estimated, cached and unknown-size counters.
- Network quality, latency, jitter, packet loss, disconnections and Wi-Fi information.
- TCP/UDP connection snapshots with process association where supported.
- DNS resolver benchmarking, Windows DNS cache flush and reversible system DNS configuration.
- Local SQLite history and CSV export.
- Background Core lifecycle, crash supervision, global shortcut and optional tray.
- Chromium-family and Firefox extension manifests with Native Messaging integration.

## Critical implementation boundaries

This source revision deliberately disables ETW per-process byte attribution and DNS event parsing because the previous implementation relied on assumed event IDs and fixed offsets without runtime TDH schema decoding. Their absence must not be interpreted as zero traffic. Browser Chromium sizes may be estimates; unknown sizes are reported separately. The system does not implement a transparent DNS cache/proxy.

The repository README explicitly says this revision has not been built, run, tested or benchmarked as a complete Windows release. It records static type-checking only. RAM/CPU targets are unmeasured, and the MSVC release build and installer scripts were not executed. See ChanduNet/docs/REMEDIATION_STATUS.md.

## Technology

Rust/Tokio, windows-sys, SQLite, Tauri 2, React, TypeScript, Tailwind, Recharts, Vite, browser WebExtensions and PowerShell installation scripts.

## Documentation

- ChanduNet/README.md — source project overview and limitations
- ChanduNet/docs/ARCHITECTURE.md — process, runtime, IPC and data design
- ChanduNet/docs/REMEDIATION_STATUS.md — corrections and deliberately disabled features
- ChanduNet/docs/PRIVACY.md — data collection and local storage boundaries
- ChanduNet/docs/DNS_CONFIGURATION.md — DNS capabilities and limits
- docs/ARCHITECTURE.md — portfolio-level architecture overview
- docs/IMPLEMENTATION.md — feature and implementation map
- docs/AI_ASSISTED_DEVELOPMENT.md — project-owner contribution model
- docs/DEVELOPMENT.md and docs/TESTING.md — setup and verification

## Project positioning

**Human-designed systems architecture · AI-assisted Rust, browser and desktop implementation.**
