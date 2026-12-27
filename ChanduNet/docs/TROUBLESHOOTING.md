# Troubleshooting

| Symptom | Check |
|---|---|
| "Core is not running" | Press Start Core; read `%LOCALAPPDATA%\ChanduNet\core.log` |
| "Access denied" for applications | `install.ps1 -SkipInstaller -PerProcessAttribution`, sign out and in; otherwise `-ElevatedTask` |
| Popup: native host not connected | Run `configure-browsers.ps1`; confirm the extension ID matches `%LOCALAPPDATA%\ChanduNet\native-messaging\chromium.json` |
| Popup: Core not connected | Start ChanduNet; check monitoring is not paused |
| No tab data | Click "Allow network measurement" in the popup |
| Shortcut does nothing | Choose another in Settings; use the Start menu meanwhile |
| Latency empty or 100% loss | Your network may block ICMP; change the ping target |
| No Wi-Fi name | Enable Windows location access, or you are on Ethernet |
| Build fails in `tauri build` | Run `package.ps1` rather than `tauri build` alone; it places the sidecar binaries |

Running Core from the build folder registers that path for startup; turn off "Start Core with Windows" afterwards.
