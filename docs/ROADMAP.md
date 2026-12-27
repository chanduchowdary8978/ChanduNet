# ChanduNet — Roadmap

## Current architecture baseline

Multi-process Windows monitoring system with Rust Core, named-pipe IPC, SQLite persistence, browser Native Messaging companion, Tauri/React dashboard, DNS utilities and Windows installation scripts.

## Priority engineering work

1. Complete the Windows 11 MSVC release build and full installer lifecycle.
2. Validate Core startup/supervision, named-pipe permissions and browser host registration on clean Windows accounts.
3. Implement runtime TDH schema-aware ETW decoding and validate provider schemas before re-enabling per-process attribution.
4. Implement schema-aware DNS ETW parsing and correlation before reporting DNS query history or cache-hit measurements.
5. Add end-to-end browser batch durability tests covering extension suspension, Core restart and acknowledgement loss.
6. Measure RAM, CPU, startup time and high-tab workloads on documented hardware.
7. Validate Chromium-family and Firefox behaviour with extension packaging and store-assigned IDs.
8. Test network adapter changes, Wi-Fi transitions, DNS restore and VPN/domain-managed environments.
9. Commission an independent privacy/security review of local IPC, extension data handling, DNS changes and privilege boundaries.

These are proposed work items. Do not represent disabled or unmeasured capabilities as completed.
