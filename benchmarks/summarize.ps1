#requires -Version 5.1
<#
.SYNOPSIS
  Aggregates benchmark CSVs/JSONs into summary.json and summary.md.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][string]$RunDir
)
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch {}
if (!(Test-Path -LiteralPath $RunDir)) { throw "RunDir not found: $RunDir" }
$RunDir = (Resolve-Path -LiteralPath $RunDir).Path
$repo = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
if (!(Test-Path -LiteralPath (Join-Path $repo 'benchmarks'))) { $repo = Split-Path -Parent $PSScriptRoot }
$scenarioFile = Join-Path $PSScriptRoot 'scenarios/scenarios.json'
$scenarios = @()
if (Test-Path -LiteralPath $scenarioFile) { $scenarios = (Get-Content -LiteralPath $scenarioFile -Raw -Encoding UTF8 | ConvertFrom-Json).scenarios }

$perfFiles = @(Get-ChildItem -LiteralPath $RunDir -Filter 'perf-*.json' -ErrorAction SilentlyContinue)
$byState = @{}
foreach ($f in $perfFiles) {
    try {
        $j = Get-Content -LiteralPath $f.FullName -Raw | ConvertFrom-Json
        $st = [string]$j.meta.state
        if ($st) {
            if (!$byState.ContainsKey($st) -or ([datetime]$j.meta.measured_at) -ge ([datetime]$byState[$st].meta.measured_at)) {
                $byState[$st] = $j
            }
        }
    } catch {}
}
$metaFile = Join-Path $RunDir 'meta.json'
$meta = $null
if (Test-Path -LiteralPath $metaFile) { $meta = Get-Content -LiteralPath $metaFile -Raw | ConvertFrom-Json }

function Fmt([object]$v, [string]$fmt = '0.##') {
    if ($null -eq $v) { return 'NOT_MEASURED' }
    return ([double]$v).ToString($fmt, [System.Globalization.CultureInfo]::InvariantCulture)
}
function Val($m, [string]$k, [string]$stat) {
    if (!$m -or !$m.metrics) { return $null }
    $s = $m.metrics.$k
    if (!$s) { return $null }
    return $s.$stat
}

$order = @()
foreach ($sc in $scenarios) { $order += [string]$sc.id }
foreach ($k in ($byState.Keys | Sort-Object)) { if ($order -notcontains $k) { $order += $k } }

$rows = @()
$md = New-Object System.Collections.Generic.List[string]
$md.Add('# Rust Shot Performance Benchmark')
$md.Add('')
if ($meta) {
    $md.Add('- Run: ' + $meta.run_id)
    $md.Add('- Measured at: ' + $meta.measured_at)
    $md.Add('- OS: ' + $meta.os)
    $md.Add('- CPU: ' + $meta.cpu + ' (' + $meta.logical_cpus + ' logical CPUs)')
    $md.Add('- RAM: ' + $meta.total_ram_mb + ' MB')
    $md.Add('- Screen: ' + $meta.screen)
    $md.Add('- App: ' + $meta.exe + ' | sha256=' + $meta.exe_sha256 + ' | commit=' + $meta.git_commit)
    if ($null -ne $meta.startup_ms) { $md.Add('- Startup: ' + $meta.startup_ms + ' ms') }
    $md.Add('- Scope: process tree (Rust Shot + child processes such as FFmpeg); CPU% = one logical core unless noted')
    $md.Add('')
}
$md.Add('| Scenario | Samples | CPU avg/max (% core) | CPU machine avg (%) | RAM private avg/max (MB) | RAM WS avg/max (MB) | GPU avg (%) | FFmpeg child CPU avg (% core) | Child RAM max (MB) | I/O read/write max (KB/s) | GDI max | Handles max | Threads max | Probe |')
$md.Add('|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|')

foreach ($state in $order) {
    if (!$byState.ContainsKey($state)) {
        $title = $state
        foreach ($sc in $scenarios) { if ($sc.id -eq $state) { $title = $sc.title } }
        $rows += [ordered]@{ id=$state; title=$title; measured=$false; samples=0 }
        $md.Add('| ' + $title + ' (' + $state + ') | 0 | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED |')
        continue
    }
    $m = $byState[$state]
    $title = $state
    foreach ($sc in $scenarios) { if ($sc.id -eq $state) { $title = $sc.title } }
    $gpuAvg = Val $m 'gpu_pct' 'avg'
    $probeFile = Join-Path $RunDir ('probe-' + $state + '.json')
    $probeText = 'NOT_MEASURED'
    $probeObj = $null
    if (Test-Path -LiteralPath $probeFile) {
        try {
            $probeObj = Get-Content -LiteralPath $probeFile -Raw -Encoding UTF8 | ConvertFrom-Json
            $st = @($probeObj.streams)[0]
            $fmt = @($probeObj.format)[0]
            if ($st) {
                $probeText = ([string]$st.codec_name) + ' ' + ([string]$st.width) + 'x' + ([string]$st.height) + ' fps=' + ([string]$st.avg_frame_rate) + ' dur=' + ([string]$fmt.duration) + 's bitrate=' + ([string]$fmt.bit_rate)
            }
        } catch {}
    }
    $row = [ordered]@{
        id = $state
        title = $title
        measured = $true
        samples = $m.samples
        interval_ms = $m.meta.interval_ms
        cpu_pct = $m.metrics.cpu_pct
        cpu_machine_pct = $m.metrics.cpu_machine_pct
        private_mb = $m.metrics.private_mb
        ws_mb = $m.metrics.ws_mb
        gpu_pct = $m.metrics.gpu_pct
        child_count = $m.metrics.child_count
        ffmpeg_count = $m.metrics.ffmpeg_count
        child_cpu_pct = $m.metrics.child_cpu_pct
        child_private_mb = $m.metrics.child_private_mb
        io_read_kb_s = $m.metrics.io_read_kb_s
        io_write_kb_s = $m.metrics.io_write_kb_s
        gdi_objects = $m.metrics.gdi_objects
        user_objects = $m.metrics.user_objects
        handles = $m.metrics.handles
        threads = $m.metrics.threads
        probe = $probeObj
    }
    $rows += $row
    $md.Add('| ' + $title + ' (' + $state + ') | ' + $m.samples + ' | ' + (Fmt (Val $m 'cpu_pct' 'avg')) + ' / ' + (Fmt (Val $m 'cpu_pct' 'max')) + ' | ' + (Fmt (Val $m 'cpu_machine_pct' 'avg')) + ' | ' + (Fmt (Val $m 'private_mb' 'avg')) + ' / ' + (Fmt (Val $m 'private_mb' 'max')) + ' | ' + (Fmt (Val $m 'ws_mb' 'avg')) + ' / ' + (Fmt (Val $m 'ws_mb' 'max')) + ' | ' + (Fmt $gpuAvg) + ' | ' + (Fmt (Val $m 'child_cpu_pct' 'avg')) + ' | ' + (Fmt (Val $m 'child_private_mb' 'max')) + ' | ' + (Fmt (Val $m 'io_read_kb_s' 'max')) + ' / ' + (Fmt (Val $m 'io_write_kb_s' 'max')) + ' | ' + (Fmt (Val $m 'gdi_objects' 'max') '0') + ' | ' + (Fmt (Val $m 'handles' 'max') '0') + ' | ' + (Fmt (Val $m 'threads' 'max') '0') + ' | ' + $probeText + ' |')
}
$md.Add('')
$md.Add('Values marked NOT_MEASURED were not observed or unavailable on this machine; they are never estimated.')
$mdPath = Join-Path $RunDir 'summary.md'
$jsonPath = Join-Path $RunDir 'summary.json'
$summary = [ordered]@{ meta = $meta; scenarios = $rows }
$utf8 = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText($jsonPath, ($summary | ConvertTo-Json -Depth 8), $utf8)
[System.IO.File]::WriteAllText($mdPath, (($md -join [Environment]::NewLine) + [Environment]::NewLine), $utf8)
Write-Host ('SUMMARY_JSON=' + $jsonPath)
Write-Host ('SUMMARY_MD=' + $mdPath)
Write-Host ''
$md | ForEach-Object { Write-Host $_ }
