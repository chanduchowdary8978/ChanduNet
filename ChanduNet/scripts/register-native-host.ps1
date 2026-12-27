# Registers the Native Messaging host for the current user. No administrator rights needed.
param(
    [ValidateSet('Chrome', 'Edge', 'Brave', 'Firefox', 'Opera', 'Vivaldi')]
    [string[]]$Browsers = @('Chrome', 'Edge', 'Brave', 'Firefox', 'Opera', 'Vivaldi'),
    [string]$InstallDir = (Split-Path $PSScriptRoot -Parent),
    # Extra Chromium extension IDs, e.g. the ID assigned by a browser store.
    [ValidatePattern('^[a-p]{32}$')][string[]]$ExtensionId = @()
)
$ErrorActionPreference = 'Stop'
$name = 'com.chandunet.host'
$hostExe = Join-Path $InstallDir 'chandunet-host.exe'
if (-not (Test-Path $hostExe)) { throw "chandunet-host.exe not found in $InstallDir" }

$dir = Join-Path $env:LOCALAPPDATA 'ChanduNet\native-messaging'
New-Item $dir -ItemType Directory -Force | Out-Null

# Fixed ID produced by the "key" field of the unpacked Chromium extension.
$ids = @('dfhdhiogcoamelfkmkhcdanfgleadbhj') + $ExtensionId
$common = @{ name = $name; description = 'ChanduNet native messaging host'; path = $hostExe; type = 'stdio' }
$chromium = $common + @{ allowed_origins = @($ids | ForEach-Object { "chrome-extension://$_/" }) }
$firefox = $common + @{ allowed_extensions = @('companion@chandunet.local') }

$utf8 = New-Object System.Text.UTF8Encoding $false
[IO.File]::WriteAllText("$dir\chromium.json", ($chromium | ConvertTo-Json), $utf8)
[IO.File]::WriteAllText("$dir\firefox.json", ($firefox | ConvertTo-Json), $utf8)

# Brave, Opera and Vivaldi also read Chrome's key.
$roots = @{
    Chrome  = @('Software\Google\Chrome')
    Edge    = @('Software\Microsoft\Edge')
    Brave   = @('Software\BraveSoftware\Brave-Browser')
    Opera   = @('Software\Opera Software')
    Vivaldi = @('Software\Vivaldi')
    Firefox = @('Software\Mozilla')
}
foreach ($browser in $Browsers) {
    $manifest = if ($browser -eq 'Firefox') { "$dir\firefox.json" } else { "$dir\chromium.json" }
    foreach ($root in $roots[$browser]) {
        $key = "HKCU:\$root\NativeMessagingHosts\$name"
        New-Item $key -Force | Out-Null
        Set-Item $key -Value $manifest
    }
    Write-Host "Registered for $browser"
}
