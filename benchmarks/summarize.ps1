#requires -Version 5.1
<#
.SYNOPSIS
  Aggregates benchmark results into a simple README-ready table (summary.md) and summary.json.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][string]$RunDir
)
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch {}
if (!(Test-Path -LiteralPath $RunDir)) { throw "RunDir not found: $RunDir" }
$RunDir = (Resolve-Path -LiteralPath $RunDir).Path

$scenarioFile = Join-Path $PSScriptRoot 'scenarios/scenarios.json'
$scenarios = @()
if (Test-Path -LiteralPath $scenarioFile) { $scenarios = (Get-Content -LiteralPath $scenarioFile -Raw -Encoding UTF8 | ConvertFrom-Json).scenarios }

$byState = @{}
foreach ($f in @(Get-ChildItem -LiteralPath $RunDir -Filter 'perf-*.json' -ErrorAction SilentlyContinue)) {
    try {
        $j = Get-Content -LiteralPath $f.FullName -Raw -Encoding UTF8 | ConvertFrom-Json
        $st = [string]$j.meta.state
        if ($st) { $byState[$st] = $j }
    } catch {}
}
$meta = $null
$metaFile = Join-Path $RunDir 'meta.json'
if (Test-Path -LiteralPath $metaFile) { $meta = Get-Content -LiteralPath $metaFile -Raw -Encoding UTF8 | ConvertFrom-Json }
$startupMs = $null
$startupFile = Join-Path $RunDir 'startup.json'
if (Test-Path -LiteralPath $startupFile) {
    try { $startupMs = (Get-Content -LiteralPath $startupFile -Raw -Encoding UTF8 | ConvertFrom-Json).startup_ms } catch {}
}
if ($null -eq $startupMs -and $meta -and $meta.PSObject.Properties.Name -contains 'startup_ms') { $startupMs = $meta.startup_ms }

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
function Probe-Stats([string]$state, $probeObj) {
    if (!$probeObj) { return $null }
    $streams = @($probeObj.streams)
    $video = $streams | Where-Object { $_.codec_type -eq 'video' } | Select-Object -First 1
    $fmt = @($probeObj.format)[0]
    $dur = $null
    if ($fmt -and $fmt.duration) { $dur = [double]$fmt.duration }
    $fps = $null
    if ($video -and $video.avg_frame_rate) {
        $parts = ([string]$video.avg_frame_rate) -split '/'
        if ($parts.Count -eq 2 -and [double]$parts[1] -ne 0) { $fps = [double]$parts[0] / [double]$parts[1] }
    }
    return @{
        codec = if ($video) { [string]$video.codec_name } else { '' }
        width = if ($video) { $video.width } else { $null }
        height = if ($video) { $video.height } else { $null }
        fps = $fps
        bitrate = if ($fmt -and $fmt.bit_rate) { [int64]$fmt.bit_rate } else { $null }
        duration = $dur
        frames = if ($video -and $video.nb_frames) { $video.nb_frames } else { $null }
    }
}

$md = New-Object System.Collections.Generic.List[string]
$md.Add('# Rust Shot Performance')
$md.Add('')
if ($meta) {
    $md.Add('Run `' + $meta.run_id + '` | ' + $meta.measured_at + ' | ' + $meta.os + ' | ' + $meta.cpu + ' (' + $meta.logical_cpus + ' logical CPUs) | ' + $meta.total_ram_mb + ' MB RAM | ' + $meta.screen)
    if ($meta.exe_sha256) { $md.Add('') ; $md.Add('App: `' + $meta.exe + '` | SHA-256 `' + $meta.exe_sha256 + '` | commit `' + $meta.git_commit + '`') }
    $md.Add('')
}
$md.Add('CPU is % of one logical core (whole-machine % = divide by logical CPUs). RAM is private bytes for the process tree (Rust Shot + child FFmpeg). Values marked NOT_MEASURED were not observed or unavailable; they are never estimated.')
$md.Add('')
$md.Add('| Function | CPU avg / max (% core) | RAM avg / max (MB) | GPU avg / max (%) | Time | Notes |')
$md.Add('|---|---:|---:|---:|---:|---|')

$rows = @()
foreach ($sc in $scenarios) {
    $id = [string]$sc.id
    $name = [string]$sc.table
    if (!$byState.ContainsKey($id)) {
        $timeText = 'NOT_MEASURED'
        $note = 'not measured'
        if ($id -eq 'startup' -and $null -ne $startupMs) { $timeText = (Fmt $startupMs '0') + ' ms'; $note = 'startup measured with -Launch' }
        $md.Add('| ' + $name + ' | NOT_MEASURED | NOT_MEASURED | NOT_MEASURED | ' + $timeText + ' | ' + $note + ' |')
        $rows += [ordered]@{ id=$id; table=$name; measured=$false; startup_ms=$startupMs }
        continue
    }
    $m = $byState[$id]
    $timeText = '-'
    if ($id -eq 'startup') {
        if ($null -ne $startupMs) { $timeText = (Fmt $startupMs '0') + ' ms' } else { $timeText = 'NOT_MEASURED' }
    } elseif ($id -eq 'screenshot') {
        $timeText = 'NOT_MEASURED'
    } elseif ($id -eq 'export_video') {
        $cw = if ($m.meta.PSObject.Properties.Name -contains 'child_wall_ms') { $m.meta.child_wall_ms } else { $null }
        if ($null -ne $cw) { $timeText = (Fmt ([double]$cw / 1000.0) '0.0') + ' s' } else { $timeText = 'NOT_MEASURED' }
    }
    $notes = @()
    $probeFile = Join-Path $RunDir ('probe-' + $id + '.json')
    if (Test-Path -LiteralPath $probeFile) {
        try {
            $probes = @(Get-Content -LiteralPath $probeFile -Raw -Encoding UTF8 | ConvertFrom-Json)
            foreach ($p in $probes) {
                $ps = Probe-Stats $id $p
                if ($ps -and $ps.codec) {
                    $notes += ($ps.codec + ' ' + $ps.width + 'x' + $ps.height + ' | ' + (Fmt $ps.fps '0.##') + ' fps | ' + (Fmt ($ps.bitrate / 1000.0) '0') + ' kbps | ' + (Fmt $ps.duration '0.##') + ' s')
                }
            }
            $cw = if ($m.meta.PSObject.Properties.Name -contains 'child_wall_ms') { $m.meta.child_wall_ms } else { $null }
            if ($id -eq 'record_paused' -or $id -like 'record_*') {
                $dur = $null
                foreach ($p in $probes) { $ps = Probe-Stats $id $p; if ($ps -and $ps.duration) { $dur = $ps.duration } }
                if ($null -ne $cw -and $dur -and [double]$cw -gt 0) { $notes += ('FFmpeg wall ' + (Fmt ([double]$cw / 1000.0) '0.0') + ' s | speed ' + (Fmt ($dur / ([double]$cw / 1000.0)) '0.00') + 'x') }
            }
        } catch {}
    }
    $ff = Val $m 'ffmpeg_count' 'max'
    if ($null -ne $ff -and [double]$ff -gt 0) {
        $notes += ('FFmpeg CPU ' + (Fmt (Val $m 'child_cpu_pct' 'max')) + '% core | RAM ' + (Fmt (Val $m 'child_private_mb' 'max')) + ' MB')
    }
    if ((Val $m 'gpu_pct' 'avg') -eq $null) { $notes += 'GPU not exposed' }
    if ($notes.Count -eq 0) { $notes += 'sampled ' + $m.samples + 'x @' + $m.meta.interval_ms + 'ms' }
    $row = [ordered]@{
        id = $id
        table = $name
        measured = $true
        samples = $m.samples
        actual_duration_ms = $m.meta.actual_duration_ms
        child_first_ms = $m.meta.child_first_ms
        child_last_ms = $m.meta.child_last_ms
        child_wall_ms = $m.meta.child_wall_ms
        cpu_pct = $m.metrics.cpu_pct
        cpu_machine_pct = $m.metrics.cpu_machine_pct
        private_mb = $m.metrics.private_mb
        ws_mb = $m.metrics.ws_mb
        gpu_pct = $m.metrics.gpu_pct
        child_cpu_pct = $m.metrics.child_cpu_pct
        child_private_mb = $m.metrics.child_private_mb
        io_read_kb_s = $m.metrics.io_read_kb_s
        io_write_kb_s = $m.metrics.io_write_kb_s
        gdi_objects = $m.metrics.gdi_objects
        user_objects = $m.metrics.user_objects
        handles = $m.metrics.handles
        threads = $m.metrics.threads
        notes = ($notes -join '; ')
    }
    $rows += $row
    $gpuText = 'NOT_MEASURED'
    if ((Val $m 'gpu_pct' 'avg') -ne $null) { $gpuText = (Fmt (Val $m 'gpu_pct' 'avg')) + ' / ' + (Fmt (Val $m 'gpu_pct' 'max')) }
    $md.Add('| ' + $name + ' | ' + (Fmt (Val $m 'cpu_pct' 'avg')) + ' / ' + (Fmt (Val $m 'cpu_pct' 'max')) + ' | ' + (Fmt (Val $m 'private_mb' 'avg')) + ' / ' + (Fmt (Val $m 'private_mb' 'max')) + ' | ' + $gpuText + ' | ' + $timeText + ' | ' + ($notes -join '; ') + ' |')
}
$md.Add('')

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
