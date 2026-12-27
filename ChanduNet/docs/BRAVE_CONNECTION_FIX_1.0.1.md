# ChanduNet Browser Companion 1.0.1 — connection lifecycle fix

## Changes

- Native-port event handlers now capture the specific port they belong to. A delayed `onDisconnect` from an old port cannot clear a newer connection.
- Reconnect scheduling is centralized and deduplicated. The previous implementation could schedule reconnects from both `disconnect()` and `onDisconnect`, creating overlapping retries.
- Stale messages from superseded ports are ignored.
- Native-host launch/disconnect and Core rejection errors are logged without logging browsing data.
- Chromium manifest now declares `<all_urls>` in `host_permissions` so `webRequest` listeners have the required host access at service-worker startup.
- Extension version bumped to 1.0.1.

## Evidence and scope

The user verified that the native host can launch under Brave and return `{ ok: true }` through Native Messaging, and separately verified that the Core named pipe accepts the same `hello` request. The extension's global `port` variable could be overwritten by a late disconnect callback from an older port. The identity guard and single reconnect scheduler address that lifecycle race.

This is a source-level remediation. No build, browser test, load test, or performance benchmark was run in this environment. The installed app binaries have not been rebuilt.
