# Run in PowerShell 7 on the Windows release account after building ram.cc.
# The private P-256 key stays in the user's Windows CNG key store.
param([Parameter(Mandatory)][string]$Executable, [Parameter(Mandatory)][string]$Destination)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = (Get-Content -LiteralPath "$root/app/src-tauri/tauri.conf.json" -Raw | ConvertFrom-Json).version
$file = Get-Item -LiteralPath $Executable
if ($file.VersionInfo.ProductVersion -ne $version -or $version -notmatch '^\d+\.\d+\.\d+$') { throw 'Build and release versions must match' }
$log = Get-Content -LiteralPath "$root/CHANGELOG.md" -Raw
$notes = [regex]::Match($log, "(?ms)^## $([regex]::Escape($version))\s*\r?\n(.*?)(?=^## |\z)").Groups[1].Value.Trim()
if (!$notes) { throw 'Missing release notes' }
$key = [Security.Cryptography.CngKey]::Open('ram.cc release signing v1')
$signer = [Security.Cryptography.ECDsaCng]::new($key)
try {
    $blob = $key.Export([Security.Cryptography.CngKeyBlobFormat]::EccPublicBlob)
    $public = [Convert]::ToHexString([byte[]](@(4) + $blob[8..71]))
    if (!(Get-Content -LiteralPath "$root/app/src-tauri/src/cmd_update.rs" -Raw).Contains($public)) { throw 'Wrong signing key' }
    $payload = [ordered]@{
        version = $version
        notes = $notes
        date = [DateTime]::UtcNow.ToString('yyyy-MM-dd')
        sha256 = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash
        size = $file.Length
    } | ConvertTo-Json -Compress
    $sig = $signer.SignData([Text.Encoding]::UTF8.GetBytes($payload), [Security.Cryptography.HashAlgorithmName]::SHA256)
    [ordered]@{payload=$payload;signature=[Convert]::ToHexString($sig)} | ConvertTo-Json -Compress | Set-Content -LiteralPath $Destination -Encoding utf8NoBOM
} finally {
    $signer.Dispose()
    $key.Dispose()
}
