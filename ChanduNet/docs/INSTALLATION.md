# Installation

## Build
`.\scripts\package.ps1` builds the extension packages (`dist\extensions`), Core, the native host, the
dashboard and an NSIS installer in `target\release\bundle\nsis`. Use `-ExtensionsOnly` for just the extensions.

## Install
Run `.\scripts\install.ps1`, or run the installer yourself (it installs to `C:\Program Files\ChanduNet` and
asks for administrator approval once). If you run the installer directly, then start ChanduNet from the
Start menu and run `scripts\configure-browsers.ps1` from the install folder.

## Privileges
| Feature | Administrator needed |
|---|---|
| Totals, connections, ping, Wi-Fi, browser tabs | No |
| Per-application bytes and system DNS history | Currently unavailable; ETW schema-aware parsing is disabled. Neither group membership nor elevation enables it in this revision. |
| Changing or restoring DNS | Yes, UAC prompt each time |
| Installing to Program Files | Yes, once |

The optional elevated-Core task is not a substitute for the disabled ETW implementation. An elevated Core also increases the impact of any same-user process able to access its IPC endpoint; use it only when a feature explicitly requires it.

## Data location
`%LOCALAPPDATA%\ChanduNet` holds `chandunet.db`, `core.log` and native messaging manifests.

## Uninstall
`.\scripts\uninstall.ps1` (add `-RemoveData` to delete history). Restore DNS first if you changed it.
