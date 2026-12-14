# Save a test network for this Windows account. The ESP8266 receives it over USB.
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$folder = Join-Path $root '.birchvm'
New-Item -ItemType Directory -Force -Path $folder | Out-Null
$ssid = Read-Host '2.4 GHz Wi-Fi name (SSID)'
if ([Text.Encoding]::UTF8.GetByteCount($ssid) -notin 1..32) {
    throw 'Expected 1 to 32 UTF-8 bytes for the network name.'
}
$key = Read-Host 'Wi-Fi password' -AsSecureString
if ($key.Length -notin 8..63) { throw 'Expected 8 to 63 characters.' }
$confirm = Read-Host 'Repeat Wi-Fi password' -AsSecureString
$credential = [PSCredential]::new($ssid, $key)
if ($credential.GetNetworkCredential().Password -cne [PSCredential]::new($ssid, $confirm).GetNetworkCredential().Password) {
    throw 'Passwords differ. Saved settings have not changed.'
}
$credential | Export-Clixml -LiteralPath (Join-Path $folder 'wifi.xml')
Write-Host 'Saved for the current Windows user. No credentials sent to the board yet.'
