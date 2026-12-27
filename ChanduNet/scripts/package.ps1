# Builds extension packages, Core, dashboard and the NSIS installer. Run on Windows.
# Requires: Rust (MSVC toolchain), Visual Studio C++ Build Tools, Node.js 20+.
param([switch]$ExtensionsOnly)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
function Invoke-Checked([scriptblock]$command) {
    & $command
    if ($LASTEXITCODE -ne 0) { throw "Command failed: $command" }
}

$out = "$root\dist\extensions"
Remove-Item $out -Recurse -Force -ErrorAction SilentlyContinue
foreach ($target in 'chromium', 'firefox', 'chrome', 'edge') {
    $source = if ($target -eq 'firefox') { 'firefox' } else { 'chromium' }
    New-Item "$out\$target\icons" -ItemType Directory -Force | Out-Null
    Copy-Item "$root\extensions\shared\*", "$root\extensions\popup\*", "$root\extensions\$source\manifest.json" "$out\$target"
    Copy-Item "$root\assets\icons\*.png" "$out\$target\icons"
    if ($target -in 'chrome', 'edge') {
        # Stores assign their own ID and reject the development "key".
        $manifest = Get-Content "$out\$target\manifest.json" -Raw | ConvertFrom-Json
        $manifest.PSObject.Properties.Remove('key')
        [IO.File]::WriteAllText("$out\$target\manifest.json", ($manifest | ConvertTo-Json -Depth 8))
    }
    Push-Location "$out\$target"
    Invoke-Checked { & "$env:SystemRoot\System32\tar.exe" -a -cf "$out\chandunet-$target.zip" (Get-ChildItem -Name) }
    Pop-Location
}
if ($ExtensionsOnly) { return }

Push-Location $root
try {
    Invoke-Checked { cargo build --release -p chandunet --locked }
    $bin = "$root\frontend\src-tauri\binaries"
    New-Item $bin -ItemType Directory -Force | Out-Null
    foreach ($name in 'chandunet-core', 'chandunet-host') {
        Copy-Item "$root\target\release\$name.exe" "$bin\$name-x86_64-pc-windows-msvc.exe" -Force
    }
    Set-Location "$root\frontend"
    Invoke-Checked { npm ci }
    Invoke-Checked { npm run tauri build -- --config src-tauri/tauri.bundle.conf.json }
    Write-Host "Installer: $root\target\release\bundle\nsis"
} finally {
    Pop-Location
}
