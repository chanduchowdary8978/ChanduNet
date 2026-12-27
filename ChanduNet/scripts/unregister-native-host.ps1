# Removes ChanduNet Native Messaging registrations for the current user.
$name = 'com.chandunet.host'
$roots = @(
    'Google\Chrome',
    'Microsoft\Edge',
    'BraveSoftware\Brave-Browser',
    'Opera Software',
    'Vivaldi',
    'Mozilla'
)
foreach ($root in $roots) {
    Remove-Item "HKCU:\Software\$root\NativeMessagingHosts\$name" -ErrorAction SilentlyContinue
}
Remove-Item (Join-Path $env:LOCALAPPDATA 'ChanduNet\native-messaging') -Recurse -Force -ErrorAction SilentlyContinue
Write-Host 'Native messaging registration removed.'
