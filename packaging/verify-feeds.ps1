[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][string]$BaseUrl,
    [string]$Root = 'docs',
    [int]$TimeoutMinutes = 5
)
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$root = (Resolve-Path -LiteralPath $Root).Path
$base = $BaseUrl.TrimEnd('/')
$files = Get-ChildItem -LiteralPath $root -Recurse -File | Where-Object { $_.Name -like '*.appinstaller' -or $_.Name -eq 'releases.win.json' }
if (-not $files) { throw "No feed files found in $root" }
foreach ($f in $files) {
    $rel = $f.FullName.Substring($root.Length).TrimStart([char]92, [char]47).Replace([char]92, [char]47)
    $url = "$base/$rel"
    $expected = ((Get-Content -LiteralPath $f.FullName -Raw) -replace "`r`n", "`n").Trim()
    $deadline = (Get-Date).AddMinutes($TimeoutMinutes)
    $ok = $false
    $last = 'no attempt yet'
    while ((Get-Date) -lt $deadline) {
        try {
            $resp = Invoke-WebRequest -Uri $url -UseBasicParsing -TimeoutSec 20
            $raw = if ($resp.Content -is [byte[]]) { [Text.Encoding]::UTF8.GetString($resp.Content) } else { [string]$resp.Content }
            $body = ($raw.TrimStart([char]0xFEFF) -replace "`r`n", "`n").Trim()
            if ($body -eq $expected) { $ok = $true; break }
            $last = 'content mismatch'
        } catch { $last = $_.Exception.Message }
        Write-Host "Waiting for $url ($last)"
        Start-Sleep -Seconds 10
    }
    if (-not $ok) { throw "Feed not verified at $url ($last)" }
    Write-Host "Feed verified: $url"
}
