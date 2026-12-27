# ChanduNet — Testing and Verification

## Current source-reported status

The nested project README and REMEDIATION_STATUS.md state that the source revision has **not** been built, run, tested or benchmarked as a complete Windows release. It records cargo check for x86_64-pc-windows-gnu and TypeScript checking, but MSVC release linking, PowerShell scripts and installer execution have not been performed.

No RAM, CPU, startup-latency or high-tab performance target has been measured.

## Verification tasks

On a Windows 11 x64 development machine:

1. Run the MSVC Cargo release build and preserve complete logs.
2. Run the frontend TypeScript check and Vite production build.
3. Package and install the Tauri dashboard, Core and Native Messaging host.
4. Register Chromium-family and Firefox native messaging manifests.
5. Load the browser extensions and validate Native Messaging handshake/reconnect behaviour.
6. Verify named-pipe ACL, remote-client rejection, message bounds and command parsing.
7. Validate SQLite migrations, batch deduplication, crash recovery and history deletion.
8. Test adapter totals, connection snapshots, quality monitoring and DNS utilities independently.
9. Confirm disabled ETW attribution remains reported as unavailable rather than zero.
10. Validate privacy behaviour: hostnames/counters only, no full URLs, titles, page contents or incognito capture.
11. Test startup supervision, global shortcut, tray lifecycle and clean shutdown.
12. Record performance measurements only after reproducible runs with hardware and workload details.

## Browser extension test cases

Test reconnect with delayed old-port disconnect, duplicate batch delivery, Core restart between batch send and acknowledgement, tab creation/update/removal, unknown response sizes, cached responses and upload-size estimates.

## Verification policy

Do not convert static source inspection into a runtime pass claim. Do not publish performance numbers until they have been measured. See ChanduNet/docs/REMEDIATION_STATUS.md for deliberately disabled capabilities and unresolved items.
