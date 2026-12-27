# Browser setup

First register the native host: run `scripts\configure-browsers.ps1` from the install folder. Then:

| Browser | Page | Steps |
|---|---|---|
| Chrome | `chrome://extensions` | Developer mode, Load unpacked, `extensions\chromium` |
| Edge | `edge://extensions` | Developer mode, Load unpacked, `extensions\chromium` |
| Brave | `brave://extensions` | Developer mode, Load unpacked, `extensions\chromium` |
| Opera | `opera://extensions` | Developer mode, Load unpacked, `extensions\chromium` |
| Vivaldi | `vivaldi://extensions` | Developer mode, Load unpacked, `extensions\chromium`; then pick "Vivaldi" in the popup |
| Firefox 128+ | `about:debugging#/runtime/this-firefox` | Load Temporary Add-on, `extensions\firefox\manifest.json` |

Finally open the popup and click **Allow network measurement**. Repeat for each browser profile.

## Permissions
| Permission | Purpose |
|---|---|
| `nativeMessaging` | Talk to the local ChanduNet host |
| `webRequest` | Observe request sizes; nothing is blocked or changed |
| `storage` | Random profile ID, browser name, popup totals |
| `alarms` | Heartbeat and reconnection |
| `<all_urls>` (optional, you grant it) | `webRequest` reports nothing without host access, and tab hostnames are hidden |

There is no `tabs` permission and there are no content scripts. Ad blockers are neither required nor affected.

## Distribution
- **Chrome Web Store / Edge Add-ons:** upload `dist\extensions\chandunet-chrome.zip` or `-edge.zip` with your own
  developer account. After publishing, run `register-native-host.ps1 -ExtensionId <id from the store>`.
- **Firefox:** standard Firefox installs permanent add-ons only if signed by Mozilla. Submit `chandunet-firefox.zip`
  to addons.mozilla.org (unlisted is fine).
- **Managed devices:** see `installer\windows\enterprise-policy.example.reg`.

The `key` in the development manifest fixes the unpacked extension ID. It is a public key, not a signing
credential; its private half was not kept or shipped.
