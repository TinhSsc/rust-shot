[CmdletBinding()]
param(
    [string]$LockFile = '',
    [Parameter(Mandatory=$true)][string]$OutDir,
    [string]$CacheDir = ''
)
$ErrorActionPreference = 'Stop'
if ([string]::IsNullOrWhiteSpace($LockFile)) { $LockFile = Join-Path $PSScriptRoot 'ffmpeg.lock.json' }
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$lock = Get-Content -LiteralPath $LockFile -Raw -Encoding UTF8 | ConvertFrom-Json
$outAbs = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutDir)
$target = Join-Path $outAbs 'ffmpeg'
$stamp = Join-Path $target '.installed'
if ((Test-Path -LiteralPath $stamp) -and ((Get-Content -LiteralPath $stamp -Raw).Trim() -eq $lock.sha256)) {
    Write-Output "FFmpeg $($lock.version) already present at $target"
    exit 0
}
if ([string]::IsNullOrWhiteSpace($CacheDir)) { $CacheDir = Join-Path ([IO.Path]::GetTempPath()) 'rust-shot-ffmpeg-cache' }
New-Item -ItemType Directory -Force -Path $CacheDir | Out-Null
$zip = Join-Path $CacheDir ("ffmpeg-" + $lock.version + ".zip")
$need = -not (Test-Path -LiteralPath $zip) -or ((Get-Item -LiteralPath $zip).Length -ne [int64]$lock.size)
if ($need) {
    $part = "$zip.part"
    if (Test-Path -LiteralPath $part) { [IO.File]::Delete($part) }
    Write-Output "Downloading $($lock.url)"
    $curl = Get-Command curl.exe -ErrorAction SilentlyContinue
    if ($curl) {
        & $curl.Source -fL --retry 3 --retry-delay 2 -o $part $lock.url
        if ($LASTEXITCODE -ne 0) { throw "curl failed ($LASTEXITCODE)" }
    } else {
        Invoke-WebRequest -Uri $lock.url -OutFile $part -UseBasicParsing
    }
    $hash = (Get-FileHash -LiteralPath $part -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($hash -ne $lock.sha256.ToLowerInvariant()) {
        [IO.File]::Delete($part)
        throw "SHA-256 mismatch: got $hash, expected $($lock.sha256)"
    }
    Move-Item -LiteralPath $part -Destination $zip -Force
}
$hash = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
if ($hash -ne $lock.sha256.ToLowerInvariant()) { throw "Cached archive SHA-256 mismatch: $hash" }

Add-Type -AssemblyName System.IO.Compression.FileSystem
$tmp = Join-Path $outAbs ('.ffmpeg-stage-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $tmp | Out-Null
try {
    $z = [IO.Compression.ZipFile]::OpenRead($zip)
    try {
        $map = @{
            'bin/ffmpeg.exe' = 'ffmpeg.exe'
            'bin/ffprobe.exe' = 'ffprobe.exe'
            'LICENSE' = 'LICENSE.txt'
            'README.txt' = 'README.txt'
        }
        foreach ($rel in $map.Keys) {
            $entryName = $lock.archive_root + '/' + $rel
            $entry = $z.Entries | Where-Object { $_.FullName -eq $entryName } | Select-Object -First 1
            if (-not $entry) { throw "Archive is missing $entryName" }
            $dest = Join-Path $tmp $map[$rel]
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $dest, $true)
        }
    } finally { $z.Dispose() }
    $source = @(
        "FFmpeg $($lock.version) ($($lock.build))"
        "License: $($lock.license)"
        "Source: $($lock.source_url)"
        "Source archive: $($lock.source_archive)"
        "Vendor: $($lock.vendor)"
        "Archive SHA-256: $($lock.sha256)"
    ) -join "`n"
    [IO.File]::WriteAllText((Join-Path $tmp 'SOURCE.txt'), $source + "`n", (New-Object System.Text.UTF8Encoding($false)))
    [IO.File]::WriteAllText((Join-Path $tmp '.installed'), $lock.sha256, (New-Object System.Text.UTF8Encoding($false)))
    if (Test-Path -LiteralPath $target) { [IO.Directory]::Delete($target, $true) }
    Move-Item -LiteralPath $tmp -Destination $target
} catch {
    if (Test-Path -LiteralPath $tmp) { [IO.Directory]::Delete($tmp, $true) }
    throw
}
Write-Output "FFmpeg $($lock.version) ready at $target"