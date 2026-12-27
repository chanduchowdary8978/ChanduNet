# DNS intelligence and configuration

ChanduNet can display the system DNS servers, benchmark selected public resolvers, flush the Windows DNS client cache, and apply/restore DNS server settings with explicit administrator consent.

## Important implementation boundary

This revision does **not** implement a transparent DNS proxy or an independent ChanduNet DNS cache. Windows and browsers maintain their own caches. The dashboard must not describe inferred resolver behaviour as a measured cache-hit rate. DNS event history is currently unavailable because ETW payload parsing is disabled until runtime TDH schemas are decoded safely.

## Benchmark

Runs only when requested. Fixed domains are resolved against the system resolver, Cloudflare, Google and Quad9 (UDP and DoH). This measures resolver lookup time, not bandwidth or general internet speed.

## Changing system DNS

Nothing changes unless the user presses Apply and approves the UAC prompt. `scripts/dns.ps1` backs up previous settings and refuses recognised VPN/domain-managed environments. VPN detection cannot identify every product.

## Restore and flush

Use Restore to revert the recorded adapter settings. Flush runs `ipconfig /flushdns`.
