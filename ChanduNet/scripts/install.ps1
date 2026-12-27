# Installs the built package and performs the optional setup steps you ask for.
param(
    # Adds you to "Performance Log Users" so Core can read per-process traffic (sign out afterwards).
    [switch]$PerProcessAttribution,
    # Alternative if the group is not enough: start Core elevated at sign-in via Task Scheduler.
    [switch]$ElevatedTask,
    [switch]$SkipInstaller
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$installDir = "$env:ProgramFiles\ChanduNet"

if (-not $SkipInstaller) {
    $setup = Get-ChildItem "$root\target\release\bundle\nsis\*-setup.exe" -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $setup) { throw 'No installer found. Run scripts\package.ps1 first.' }
    Start-Process $setup.FullName -Wait
}
if (-not (Test-Path "$installDir\chandunet-core.exe")) { throw "ChanduNet is not installed in $installDir" }

& "$installDir\scripts\configure-browsers.ps1" -InstallDir $installDir
Start-Process "$installDir\chandunet-core.exe" -ArgumentList '--supervise'

if ($PerProcessAttribution) {
    $user = [Security.Principal.WindowsIdentity]::GetCurrent().Name
    Start-Process powershell.exe -Verb RunAs -Wait -ArgumentList "-NoProfile -Command `"Add-LocalGroupMember -SID S-1-5-32-559 -Member '$user'`""
    Write-Host 'Sign out and back in for the new group membership to apply.'
}

if ($ElevatedTask) {
    # Turn off the per-user Run entry so the non-elevated copy cannot start first.
    function Send-Core($request) {
        $pipe = New-Object IO.Pipes.NamedPipeClientStream('.', "chandunet-$($env:USERNAME -replace '[^A-Za-z0-9]', '')", 'InOut')
        $pipe.Connect(5000)
        $writer = New-Object IO.StreamWriter($pipe); $writer.AutoFlush = $true
        $reader = New-Object IO.StreamReader($pipe)
        $writer.Write(($request | ConvertTo-Json -Compress -Depth 5) + "`n")
        $reader.ReadLine() | ConvertFrom-Json
        $pipe.Dispose()
    }
    Start-Sleep 2
    $config = (Send-Core @{ cmd = 'get_config' }).data
    $config.start_with_windows = $false
    Send-Core @{ cmd = 'set_config'; config = $config } | Out-Null
    Send-Core @{ cmd = 'shutdown' } | Out-Null

    $user = [Security.Principal.WindowsIdentity]::GetCurrent().Name
    $task = @"
`$a = New-ScheduledTaskAction -Execute '$installDir\chandunet-core.exe' -Argument '--supervise'
`$t = New-ScheduledTaskTrigger -AtLogOn -User '$user'
`$p = New-ScheduledTaskPrincipal -UserId '$user' -LogonType Interactive -RunLevel Highest
`$s = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit 0
Register-ScheduledTask -TaskName 'ChanduNet Core' -Action `$a -Trigger `$t -Principal `$p -Settings `$s -Force
Start-ScheduledTask -TaskName 'ChanduNet Core'
"@
    $encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($task))
    Start-Process powershell.exe -Verb RunAs -Wait -ArgumentList "-NoProfile -EncodedCommand $encoded"
}
Write-Host 'Done. Open ChanduNet from the Start menu or press Ctrl+Alt+N.'
