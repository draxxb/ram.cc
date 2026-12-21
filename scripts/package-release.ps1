# PowerShell 7. Build an allowlisted Windows ZIP from build products and
# tracked documentation. Never enumerate the user's installation or profile.
param(
    [Parameter(Mandatory)][string]$BuildDir,
    [Parameter(Mandatory)][string]$Destination
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = (Get-Content -LiteralPath "$root/app/src-tauri/tauri.conf.json" -Raw | ConvertFrom-Json).version
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Invalid release version' }
$source = Get-Item -LiteralPath "$BuildDir/ram-cc.exe"
if ($source.VersionInfo.ProductVersion -ne $version) { throw "Wrong version of ram-cc.exe" }
$loader = Get-Item -LiteralPath "$BuildDir/WebView2Loader.dll"
$signature = Get-AuthenticodeSignature -LiteralPath $loader.FullName
if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'CN=Microsoft Corporation,') {
    throw 'Expected an authentic Microsoft WebView2Loader.dll'
}

function Assert-ReleaseContent([string]$Name, [byte[]]$Bytes) {
    # Check ASCII/UTF-8 and both possible UTF-16 offsets. Ignore short
    # developer examples and compiled header names without cookie values.
    if (!$Bytes.Length) {return}
    $patterns = @(
        '_\|WARNING:-DO-NOT-SHARE-THIS\.[^\s"''\x00]{40,}_\|[a-z0-9+/=_-]{32,}',
        '\.ROBLOSECURITY\s*=\s*[a-z0-9_+/=-]{40,}',
        '(?:gh[pousr]_|github[_]pat_)[a-zA-Z0-9_]{30,}',
        '-{5}BEGIN [A-Z ]*PRIVATE KEY-{5}',
        '[A-Z]:[\\/]+Users[\\/]+(?!Public[\\/]|Default[\\/])[\w.-]+[\\/]'
    )
    foreach ($text in @([Text.Encoding]::Latin1.GetString($Bytes),[Text.Encoding]::Unicode.GetString($Bytes),[Text.Encoding]::Unicode.GetString($Bytes,1,$Bytes.Length-1))) {
        foreach ($pattern in $patterns) {
            if ($text -match $pattern) { throw "Possible private data in $Name. Publishing blocked." }
        }
    }
}

if (Test-Path -LiteralPath $Destination) {throw 'A new empty output path is required.'}
$dir = (New-Item -ItemType Directory -Path $Destination).FullName
$exe = Join-Path $dir 'ram.cc.exe'
$manifest = Join-Path $dir 'latest.json'
$archive = Join-Path $dir "ram.cc-v$version-windows-x64.zip"
$files = [ordered]@{
    'ram.cc.exe' = $source.FullName
    'WebView2Loader.dll' = $loader.FullName
    'ram.cc.ico' = "$root/app/src-tauri/icons/icon.ico"
    'LICENSE' = "$root/LICENSE"
    'NOTICE.md' = "$root/NOTICE.md"
    'Guide.md' = "$root/README.md"
    'CHANGELOG.md' = "$root/CHANGELOG.md"
    'ram.cc.fresh' = $null
}
$expected = @{}
$zip = [IO.Compression.ZipFile]::Open($archive, [IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($pair in $files.GetEnumerator()) {
        $name = $pair.Key
        [byte[]]$bytes = @()
        if ($pair.Value) {
            $item = Get-Item -LiteralPath $pair.Value
            if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Unexpected link for $name" }
            $bytes = [IO.File]::ReadAllBytes($item.FullName)
            Assert-ReleaseContent $name $bytes
        }
        if ($name -eq 'ram.cc.exe') { [IO.File]::WriteAllBytes($exe,$bytes) }
        $entry = "ram.cc/$name"
        $expected[$entry] = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes))
        $stream = $zip.CreateEntry($entry).Open()
        try { $stream.Write($bytes,0,$bytes.Length) } finally { $stream.Dispose() }
    }
} finally { $zip.Dispose() }

$zip = [IO.Compression.ZipFile]::OpenRead($archive)
try {
    foreach ($entry in $zip.Entries) {
        if (!$expected.ContainsKey($entry.FullName)) {throw 'Unexpected or duplicate ZIP entry'}
        $stream = $entry.Open()
        try { $hash = (Get-FileHash -Algorithm SHA256 -InputStream $stream).Hash } finally { $stream.Dispose() }
        if ($hash -ne $expected[$entry.FullName]) {throw 'ZIP entry mismatch'}
        $expected.Remove($entry.FullName)
    }
    if ($expected.Count) { throw 'Missing ZIP files' }
} finally { $zip.Dispose() }

& "$PSScriptRoot/sign-release.ps1" -Executable $exe -Destination $manifest
Assert-ReleaseContent 'latest.json' ([IO.File]::ReadAllBytes($manifest))
$release = (Get-Content -LiteralPath $manifest -Raw | ConvertFrom-Json).payload | ConvertFrom-Json
if ($release.version -ne $version -or $release.sha256 -ne (Get-FileHash -LiteralPath $exe).Hash) {throw 'Manifest mismatch'}
$allowed = @('ram.cc.exe','latest.json',[IO.Path]::GetFileName($archive))
if (Compare-Object $allowed @(Get-ChildItem -LiteralPath $dir -Force -Name)) {throw 'Unexpected release files'}
Get-FileHash -LiteralPath $archive,$exe,$manifest
