# Detects installed browsers, asks before registering each, then explains how to load the extension.
param([string]$InstallDir = (Split-Path $PSScriptRoot -Parent))
$apps = [ordered]@{
    Chrome = 'chrome.exe'; Edge = 'msedge.exe'; Brave = 'brave.exe'
    Firefox = 'firefox.exe'; Opera = 'opera.exe'; Vivaldi = 'vivaldi.exe'
}
$pages = @{
    Chrome = 'chrome://extensions'; Edge = 'edge://extensions'; Brave = 'brave://extensions'
    Firefox = 'about:debugging#/runtime/this-firefox'; Opera = 'opera://extensions'; Vivaldi = 'vivaldi://extensions'
}
foreach ($browser in $apps.Keys) {
    $exe = $apps[$browser]
    $candidatePaths = switch ($browser) {
        'Chrome' { @("$env:ProgramFiles\Google\Chrome\Application\chrome.exe", "${env:ProgramFiles(x86)}\Google\Chrome\Application\chrome.exe", "$env:LOCALAPPDATA\Google\Chrome\Application\chrome.exe") }
        'Edge' { @("$env:ProgramFiles(x86)\Microsoft\Edge\Application\msedge.exe", "$env:ProgramFiles\Microsoft\Edge\Application\msedge.exe") }
        'Brave' { @("$env:ProgramFiles\BraveSoftware\Brave-Browser\Application\brave.exe", "$env:LOCALAPPDATA\BraveSoftware\Brave-Browser\Application\brave.exe") }
        'Firefox' { @("$env:ProgramFiles\Mozilla Firefox\firefox.exe", "${env:ProgramFiles(x86)}\Mozilla Firefox\firefox.exe", "$env:LOCALAPPDATA\Mozilla Firefox\firefox.exe") }
        'Opera' { @("$env:LOCALAPPDATA\Programs\Opera\opera.exe", "$env:ProgramFiles\Opera\opera.exe") }
        'Vivaldi' { @("$env:LOCALAPPDATA\Vivaldi\Application\vivaldi.exe", "$env:ProgramFiles\Vivaldi\Application\vivaldi.exe") }
    }
    $found = @($candidatePaths | Where-Object { $_ -and (Test-Path $_) })
    if ($found.Count -eq 0) { continue }
    if ((Read-Host "Connect $browser to ChanduNet? (y/N)") -ne 'y') { continue }
    & "$PSScriptRoot\register-native-host.ps1" -Browsers $browser -InstallDir $InstallDir
    if ($browser -eq 'Firefox') {
        Write-Host "  Open $($pages[$browser]), choose 'Load Temporary Add-on', select $InstallDir\extensions\firefox\manifest.json"
    } else {
        Write-Host "  Open $($pages[$browser]), enable Developer mode, 'Load unpacked', select $InstallDir\extensions\chromium"
    }
    Write-Host "  Then open the extension popup and click 'Allow network measurement'."
}
