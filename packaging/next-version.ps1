[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][ValidateSet('beta','tag')][string]$Channel,
    [Parameter(Mandatory=$true)][string]$CargoVersion,
    [string]$Tag = '',
    [int]$RunNumber = 0,
    [string]$Root = '.'
)
$ErrorActionPreference = 'Stop'
$channels = Get-Content -LiteralPath (Join-Path $Root 'packaging\channels.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$def = $channels.PSObject.Properties[$Channel].Value
if (-not $def) { throw "Unknown channel: $Channel" }
$parts = $CargoVersion.Split('.')
if ($parts.Count -ne 3) { throw "Cargo version must have three numeric parts: $CargoVersion" }
$base = @()
foreach ($p in $parts) {
    if ($p -notmatch '^[0-9]+$') { throw "Cargo version must be numeric: $CargoVersion" }
    $base += [int]$p
}
$explicitRevision = $null
if ($Channel -eq 'tag') {
    if ([string]::IsNullOrWhiteSpace($Tag)) { throw 'Tag channel requires -Tag' }
    $tm = [regex]::Match($Tag, '^v([0-9]+)\.([0-9]+)\.([0-9]+)(?:\.([0-9]+))?$')
    if (-not $tm.Success) { throw "Tag must look like vX.Y.Z or vX.Y.Z.W: $Tag" }
    $tagBase = @([int]$tm.Groups[1].Value, [int]$tm.Groups[2].Value, [int]$tm.Groups[3].Value)
    if ($tagBase[0] -ne $base[0] -or $tagBase[1] -ne $base[1] -or $tagBase[2] -ne $base[2]) {
        throw "Tag $Tag must match Cargo version v$CargoVersion"
    }
    if ($tm.Groups[4].Success) { $explicitRevision = [int]$tm.Groups[4].Value }
}
$feedPath = Join-Path $Root ([string]$def.feed_file)
$prev = $null
if (Test-Path -LiteralPath $feedPath) {
    $raw = Get-Content -LiteralPath $feedPath -Raw -Encoding UTF8
    $m = [regex]::Match($raw, '<MainPackage\b[^>]*\bVersion="([0-9]+\.[0-9]+\.[0-9]+\.[0-9]+)"')
    if (-not $m.Success) { throw "Existing feed has no four-part MainPackage Version: $feedPath" }
    $prev = @()
    foreach ($p in $m.Groups[1].Value.Split('.')) { $prev += [int]$p }
}
if ($null -ne $explicitRevision) {
    if ($explicitRevision -gt 65535) { throw "Package revision out of range: $explicitRevision" }
    $version = "$($base[0]).$($base[1]).$($base[2]).$explicitRevision"
    $newV = @($base[0], $base[1], $base[2], $explicitRevision)
} else {
    $rev = 1
    if ($prev) {
        $cmp = 0
        for ($i = 0; $i -lt 3; $i++) {
            if ($base[$i] -lt $prev[$i]) { $cmp = -1; break }
            if ($base[$i] -gt $prev[$i]) { $cmp = 1; break }
        }
        if ($cmp -lt 0) { throw "Refusing to publish older version $CargoVersion than published $($prev -join '.')" }
        if ($cmp -eq 0) { $rev = [int]$prev[3] + 1 } else { $rev = 0 }
    }
    if ($Channel -eq 'beta') {
        $veloFloor = 0
        $veloFeed = Join-Path $Root ([string]$def.velopack_feed_file)
        if (Test-Path -LiteralPath $veloFeed) {
            $rawVelo = Get-Content -LiteralPath $veloFeed -Raw -Encoding UTF8
            foreach ($vm in [regex]::Matches($rawVelo, '"Version"\s*:\s*"([0-9]+)\.([0-9]+)\.([0-9]+)-beta\.([0-9]+)"')) {
                if ([int]$vm.Groups[1].Value -eq $base[0] -and [int]$vm.Groups[2].Value -eq $base[1] -and [int]$vm.Groups[3].Value -eq $base[2]) {
                    $floor = [int]$vm.Groups[4].Value + 1
                    if ($floor -gt $veloFloor) { $veloFloor = $floor }
                }
            }
        }
        if ($RunNumber -gt $rev) { $rev = $RunNumber }
        if ($veloFloor -gt $rev) { $rev = $veloFloor }
    }
    if ($rev -lt 0 -or $rev -gt 65535) { throw "Package revision out of range: $rev" }
    $version = "$($base[0]).$($base[1]).$($base[2]).$rev"
    $newV = @($base[0], $base[1], $base[2], $rev)
}
if ($prev) {
    $greater = $false
    for ($i = 0; $i -lt 4; $i++) {
        if ($newV[$i] -gt $prev[$i]) { $greater = $true; break }
        if ($newV[$i] -lt $prev[$i]) { break }
    }
    if (-not $greater) { throw "Refusing duplicate or older version $version (published $($prev -join '.'))" }
}
Write-Output $version
if ($env:GITHUB_OUTPUT) {
    "package_version=$version" | Out-File -FilePath $env:GITHUB_OUTPUT -Append -Encoding utf8
}
