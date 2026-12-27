# Removes ChanduNet. Your database and settings are kept unless -RemoveData is given.
param([switch]$RemoveData)
$installDir = "$env:ProgramFiles\ChanduNet"
if (Test-Path "$installDir\chandunet-core.exe") {
    & "$installDir\chandunet-core.exe" --remove-autostart | Out-Null
    & "$installDir\chandunet-core.exe" --stop | Out-Null
    Start-Sleep 2
}
& "$PSScriptRoot\unregister-native-host.ps1"
if (Get-ScheduledTask -TaskName 'ChanduNet Core' -ErrorAction SilentlyContinue) {
    Start-Process powershell.exe -Verb RunAs -Wait -ArgumentList "-NoProfile -Command `"Unregister-ScheduledTask -TaskName 'ChanduNet Core' -Confirm:`$false`""
}
if (Test-Path "$installDir\uninstall.exe") { Start-Process "$installDir\uninstall.exe" -Wait }
if ($RemoveData) {
    Remove-Item "$env:LOCALAPPDATA\ChanduNet" -Recurse -Force -ErrorAction SilentlyContinue
    Write-Host 'User data deleted.'
}
Write-Host 'If you changed DNS with ChanduNet and did not restore it first, reset it in Windows network settings.'
