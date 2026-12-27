# Privacy

**Stored locally:** browser hostnames (reduced to the registrable domain by default); byte and request
counts; tab open and close times; DNS benchmark domains and results; remote IP addresses and ports;
network quality; Wi-Fi network name. Per-process telemetry and system DNS query history are unavailable
in this source revision because ETW parsing is disabled.

**Never collected:** full URLs, query strings, page titles, page content, cookies or form data. The popup shows
the current tab title but does not send or store it. In Chromium the extension reads request-body *lengths*
only. Incognito windows are ignored.

**Network traffic ChanduNet itself creates:**
- ICMP ping to `1.1.1.1` by default (change or disable in Settings);
- DNS benchmark queries, only when you run them.

No telemetry, accounts or uploads. Logs contain no domains or addresses.

**Control:** pause monitoring, shorten retention, turn off per-tab or connection history, or delete all
history in Settings. Daily totals are kept beyond the retention period until you delete history. The database
is not encrypted; it is protected by your Windows account.
