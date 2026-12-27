# ChanduNet — Development Guide

## Target platform and prerequisites

The source README targets Windows 11 x64. Required development tools:
- Rust stable with the MSVC toolchain.
- Visual Studio Build Tools with Desktop development with C++.
- Node.js 20 or later.
- WebView2, available as part of Windows 11.
- PowerShell for packaging, browser registration and install scripts.

## Source layout

The application source is nested under ChanduNet/ in this repository:
- src/: Rust Core, engine, platform, monitoring, browser, DNS, network, analytics, database, configuration and IPC.
- frontend/: React/TypeScript dashboard and Tauri shell.
- extensions/: Chromium/Firefox WebExtensions and shared background logic.
- native-messaging/: browser host manifests.
- migrations/: SQLite schema changes.
- scripts/ and installer/: packaging, registration, DNS and install lifecycle.

## Build and install

Open PowerShell in the ChanduNet source directory:

    Set-ExecutionPolicy -Scope Process Bypass
    .\scripts\package.ps1
    .\scripts\install.ps1

The packaging script builds extension packages, Core, native host, dashboard and NSIS installer. Use -ExtensionsOnly for extension packages only.

To configure browser extensions, follow docs/BROWSER_SETUP.md. Full installation instructions are in docs/INSTALLATION.md.

## Frontend development

The dashboard package is in frontend/. Its package scripts include Vite development and a TypeScript check plus production build. The Tauri CLI is also declared.

## Configuration and data

Dashboard settings are in config/default-settings.json. Local data is stored under %LOCALAPPDATA%\ChanduNet, including the SQLite database, Core log and native messaging manifests. Review docs/PRIVACY.md before using the app.

## Development caution

This source revision has not completed a Windows MSVC release build, installer run, runtime test or benchmark. A GNU cross-target check and TypeScript check are not substitutes for the target Windows build. See docs/REMEDIATION_STATUS.md.
