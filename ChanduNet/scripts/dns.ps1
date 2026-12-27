# Applies or restores DNS servers on connected physical adapters. Runs elevated.
# Exit codes: 0 ok, 1 error, 2 VPN active, 3 domain joined, 4 no backup.
param(
    [Parameter(Mandatory)][ValidateSet('Apply', 'Restore')][string]$Action,
    [string]$Servers = '',
    [switch]$Doh
)
$ErrorActionPreference = 'Stop'
$key = 'HKLM:\SOFTWARE\ChanduNet'   # writable by administrators only
$templates = @{
    '1.1.1.1' = 'https://cloudflare-dns.com/dns-query'; '1.0.0.1' = 'https://cloudflare-dns.com/dns-query'
    '8.8.8.8' = 'https://dns.google/dns-query';         '8.8.4.4' = 'https://dns.google/dns-query'
    '9.9.9.9' = 'https://dns.quad9.net/dns-query';      '149.112.112.112' = 'https://dns.quad9.net/dns-query'
}

function Get-StaticServers($guid) {
    $v4 = (Get-ItemProperty "HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\$guid" -ErrorAction SilentlyContinue).NameServer
    $v6 = (Get-ItemProperty "HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters\Interfaces\$guid" -ErrorAction SilentlyContinue).NameServer
    @("$v4,$v6" -split '[,\s]+' | Where-Object { $_ })
}

try {
    $backup = @{ adapters = @{}; doh = @{} }
    $saved = (Get-ItemProperty $key -ErrorAction SilentlyContinue).DnsBackup
    if ($saved) {
        $json = $saved | ConvertFrom-Json
        $json.adapters.PSObject.Properties | ForEach-Object { $backup.adapters[$_.Name] = @($_.Value) }
        $json.doh.PSObject.Properties | ForEach-Object { $backup.doh[$_.Name] = $_.Value }
    }

    if ($Action -eq 'Restore') {
        if (-not $saved) { exit 4 }
        foreach ($adapter in Get-NetAdapter -Physical) {
            $guid = $adapter.InterfaceGuid
            if (-not $backup.adapters.ContainsKey($guid)) { continue }
            $old = @($backup.adapters[$guid] | Where-Object { $_ })
            if ($old.Count) { Set-DnsClientServerAddress -InterfaceIndex $adapter.ifIndex -ServerAddresses $old }
            else { Set-DnsClientServerAddress -InterfaceIndex $adapter.ifIndex -ResetServerAddresses }
        }
        foreach ($ip in $backup.doh.Keys) {
            Set-DnsClientDohServerAddress -ServerAddress $ip -AutoUpgrade ([bool]$backup.doh[$ip]) -ErrorAction SilentlyContinue
        }
        Remove-ItemProperty $key -Name DnsBackup
        Clear-DnsClientCache
        exit 0
    }

    $list = @($Servers -split ',' | ForEach-Object { [System.Net.IPAddress]::Parse($_.Trim()).ToString() })
    if ($list.Count -lt 1 -or $list.Count -gt 4) { exit 1 }

    # Never override DNS chosen by a VPN or an organisation.
    $vpn = Get-NetAdapter | Where-Object { $_.Status -eq 'Up' -and $_.InterfaceDescription -match 'VPN|TAP-|Wintun|WireGuard|AnyConnect|Fortinet|PANGP|Juniper' }
    $ras = Get-VpnConnection -ErrorAction SilentlyContinue | Where-Object ConnectionStatus -eq 'Connected'
    if ($vpn -or $ras) { exit 2 }
    if ((Get-CimInstance Win32_ComputerSystem).PartOfDomain) { exit 3 }

    $adapters = @(Get-NetAdapter -Physical | Where-Object Status -eq 'Up')
    if (-not $adapters.Count) { exit 1 }
    if ($Doh) {
        if (-not (Get-Command Add-DnsClientDohServerAddress -ErrorAction SilentlyContinue)) { exit 1 }
        if ($list | Where-Object { -not $templates.ContainsKey($_) }) { exit 1 }
    }

    # Keep the first (original) value for each adapter.
    foreach ($adapter in $adapters) {
        $guid = $adapter.InterfaceGuid
        if (-not $backup.adapters.ContainsKey($guid)) { $backup.adapters[$guid] = @(Get-StaticServers $guid) }
    }
    if ($Doh) {
        foreach ($ip in $list) {
            $existing = Get-DnsClientDohServerAddress -ServerAddress $ip -ErrorAction SilentlyContinue
            if (-not $backup.doh.ContainsKey($ip)) { $backup.doh[$ip] = [bool]$existing.AutoUpgrade }
        }
    }
    New-Item $key -Force | Out-Null
    Set-ItemProperty $key -Name DnsBackup -Value ($backup | ConvertTo-Json -Compress -Depth 4)

    if ($Doh) {
        foreach ($ip in $list) {
            if (Get-DnsClientDohServerAddress -ServerAddress $ip -ErrorAction SilentlyContinue) {
                Set-DnsClientDohServerAddress -ServerAddress $ip -AutoUpgrade $true -AllowFallbackToUdp $true
            } else {
                Add-DnsClientDohServerAddress -ServerAddress $ip -DohTemplate $templates[$ip] -AutoUpgrade $true -AllowFallbackToUdp $true
            }
        }
    }
    foreach ($adapter in $adapters) { Set-DnsClientServerAddress -InterfaceIndex $adapter.ifIndex -ServerAddresses $list }
    Clear-DnsClientCache
    exit 0
} catch {
    Write-Error $_
    exit 1
}
