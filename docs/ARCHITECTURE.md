# ChanduNet Architecture

## Inspected source tree
```text
ChanduNet\.gitignore
ChanduNet\build.rs
ChanduNet\Cargo.lock
ChanduNet\Cargo.toml
ChanduNet\README.md
ChanduNet\assets\icons\128x128.png
ChanduNet\assets\icons\16x16.png
ChanduNet\assets\icons\256x256.png
ChanduNet\assets\icons\32x32.png
ChanduNet\assets\icons\48x48.png
ChanduNet\assets\icons\512x512.png
ChanduNet\assets\icons\icon.ico
ChanduNet\config\default-settings.json
ChanduNet\docs\ARCHITECTURE.md
ChanduNet\docs\BRAVE_CONNECTION_FIX_1.0.1.md
ChanduNet\docs\BROWSER_SETUP.md
ChanduNet\docs\DNS_CONFIGURATION.md
ChanduNet\docs\INSTALLATION.md
ChanduNet\docs\PRIVACY.md
ChanduNet\docs\REMEDIATION_STATUS.md
ChanduNet\docs\TROUBLESHOOTING.md
ChanduNet\extensions\chromium\manifest.json
ChanduNet\extensions\firefox\manifest.json
ChanduNet\extensions\popup\popup.css
ChanduNet\extensions\popup\popup.html
ChanduNet\extensions\popup\popup.js
ChanduNet\extensions\shared\background.js
ChanduNet\frontend\index.html
ChanduNet\frontend\package-lock.json
ChanduNet\frontend\package.json
ChanduNet\frontend\postcss.config.js
ChanduNet\frontend\tailwind.config.js
ChanduNet\frontend\tsconfig.json
ChanduNet\frontend\vite.config.ts
ChanduNet\frontend\src\index.css
ChanduNet\frontend\src\main.tsx
ChanduNet\frontend\src\vite-env.d.ts
ChanduNet\frontend\src\charts\Charts.tsx
ChanduNet\frontend\src\components\ui.tsx
ChanduNet\frontend\src\hooks\usePoll.ts
ChanduNet\frontend\src\pages\Network.tsx
ChanduNet\frontend\src\pages\Overview.tsx
ChanduNet\frontend\src\pages\Settings.tsx
ChanduNet\frontend\src\pages\Traffic.tsx
ChanduNet\frontend\src\services\core.ts
ChanduNet\frontend\src-tauri\build.rs
ChanduNet\frontend\src-tauri\Cargo.toml
ChanduNet\frontend\src-tauri\tauri.bundle.conf.json
ChanduNet\frontend\src-tauri\tauri.conf.json
ChanduNet\frontend\src-tauri\capabilities\default.json
ChanduNet\frontend\src-tauri\icons\128x128.png
ChanduNet\frontend\src-tauri\icons\32x32.png
ChanduNet\frontend\src-tauri\icons\icon.ico
ChanduNet\frontend\src-tauri\src\main.rs
ChanduNet\installer\windows\enterprise-policy.example.reg
ChanduNet\installer\windows\hooks.nsh
ChanduNet\migrations\001_init.sql
ChanduNet\migrations\002_browser_batch_dedupe.sql
ChanduNet\native-messaging\manifests\com.chandunet.host.chromium.template.json
ChanduNet\native-messaging\manifests\com.chandunet.host.firefox.template.json
ChanduNet\scripts\configure-browsers.ps1
ChanduNet\scripts\dns.ps1
ChanduNet\scripts\install.ps1
ChanduNet\scripts\package.ps1
ChanduNet\scripts\register-native-host.ps1
ChanduNet\scripts\uninstall.ps1
ChanduNet\scripts\unregister-native-host.ps1
ChanduNet\src\lib.rs
ChanduNet\src\main.rs
ChanduNet\src\analytics\mod.rs
ChanduNet\src\bin\chandunet-host.rs
ChanduNet\src\browser\mod.rs
ChanduNet\src\config\mod.rs
ChanduNet\src\database\mod.rs
ChanduNet\src\dns\mod.rs
ChanduNet\src\engine\commands.rs
ChanduNet\src\engine\mod.rs
ChanduNet\src\engine\server.rs
ChanduNet\src\ipc\mod.rs
ChanduNet\src\ipc\protocol.rs
ChanduNet\src\monitoring\mod.rs
ChanduNet\src\network\mod.rs
ChanduNet\src\platform\etw.rs
ChanduNet\src\platform\mod.rs
ChanduNet\src\platform\net.rs
ChanduNet\src\platform\system.rs
ChanduNet\src\platform\ui.rs
``` 

## Dependency manifests
### Cargo.toml
```text
[workspace]
members = [".", "frontend/src-tauri"]
resolver = "2"

[workspace.package]
version = "1.0.0"
edition = "2021"

[profile.release]
opt-level = "s"
lto = true
codegen-units = 1
strip = true
panic = "abort"

[package]
name = "chandunet"
version.workspace = true
edition.workspace = true
description = "ChanduNet Core: privacy-first Windows network monitoring"

[lib]
path = "src/lib.rs"

[[bin]]
name = "chandunet-core"
path = "src/main.rs"
required-features = ["engine"]

[[bin]]
name = "chandunet-host"
path = "src/bin/chandunet-host.rs"

[features]
default = ["engine"]
# Monitoring engine. The dashboard builds the library without it (IPC client only).
engine = ["dep:tokio", "dep:rusqlite", "dep:hickory-resolver", "dep:psl", "dep:tracing", "dep:tracing-subscriber"]

[build-dependencies]
winresource = "0.1"

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["rt", "net", "time", "sync", "macros", "io-util"], optional = true }
rusqlite = { version = "0.37", features = ["bundled"], optional = true }
hickory-resolver = { version = "0.25", default-features = false, features = ["tokio", "system-config", "https-ring", "webpki-roots"], optional = true }
psl = { version = "2", optional = true }
tracing = { version = "0.1", optional = true }
tracing-subscriber = { version = "0.3", default-features = false, features = ["fmt"], optional = true }

[target.'cfg(windows)'.dependencies.windows-sys]
version = "0.59"
features = [
  "Win32_Foundation",
  "Win32_Security",
  "Win32_Security_Authorization",
  "Win32_System_Threading",
  "Win32_System_LibraryLoader",
  "Win32_System_Registry",
  "Win32_System_Time",
  "Win32_System_IO",
  "Win32_System_Diagnostics_Etw",
  "Win32_System_Diagnostics_ToolHelp",
  "Win32_NetworkManagement_IpHelper",
  "Win32_NetworkManagement_Ndis",
  "Win32_NetworkManagement_WiFi",
  "Win32_Networking_WinSock",
  "Win32_Storage_FileSystem",
  "Win32_Graphics_Gdi",
  "Win32_UI_Shell",
  "Win32_UI_WindowsAndMessaging",
  "Win32_UI_Input_KeyboardAndMouse",
]

```
### package.json
```text
{
  "name": "chandunet-dashboard",
  "private": true,
  "version": "1.0.0",
  "type": "module",
  "scripts": {
    "dev": "vite",
    "build": "tsc --noEmit && vite build",
    "tauri": "tauri"
  },
  "dependencies": {
    "@tauri-apps/api": "^2",
    "react": "^18.3.1",
    "react-dom": "^18.3.1",
    "recharts": "^3.11.0",
    "react-is": "^18.3.1"
  },
  "devDependencies": {
    "@tauri-apps/cli": "^2",
    "@types/react": "^18.3.0",
    "@types/react-dom": "^18.3.0",
    "@vitejs/plugin-react": "^4.3.0",
    "autoprefixer": "^10.4.0",
    "postcss": "^8.4.0",
    "tailwindcss": "^3.4.0",
    "typescript": "~5.7.0",
    "vite": "^6.0.0"
  }
}

```
### Cargo.toml
```text
[package]
name = "chandunet-dashboard"
version.workspace = true
edition.workspace = true

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = [] }
tauri-plugin-single-instance = "2"
serde_json = "1"
chandunet = { path = "../..", default-features = false }

[features]
custom-protocol = ["tauri/custom-protocol"]

```

Document verified component responsibilities, interfaces, data flow and design decisions here.
