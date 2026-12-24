#requires -Version 5.1
<#
.SYNOPSIS
  Samples OS performance counters for a Rust Shot process tree (app + child FFmpeg).
.DESCRIPTION
  Read-only: CPU (via Get-Process CPU deltas), private/working-set RAM, GDI/USER
  objects, handles, threads, cumulative disk I/O deltas (Win32_Process) and
  per-PID GPU engine utilization when Windows exposes it. Totals include all
  descendant processes so FFmpeg encoding cost is never omitted.
  Never sends input, touches the clipboard or captures the screen.
#>
[CmdletBinding()]
param(
    [string]$State = 'idle',
    [int]$ProcessId = 0,
    [string]$ProcessName = 'rust-shot',
    [ValidateRange(2, 3600)][int]$Seconds = 30,
    [ValidateRange(250, 5000)][int]$IntervalMs = 500,
    [string]$StopFile = '',
    [ValidateRange(0, 60)][int]$StopAfterChildIdleSecs = 0,
    [string]$OutDir = '',
    [switch]$Quiet
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class BenchWin32 {
    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern IntPtr OpenProcess(uint access, bool inherit, uint pid);
    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern bool CloseHandle(IntPtr handle);
    [DllImport("user32.dll", SetLastError = true)]
    public static extern uint GetGuiResources(IntPtr handle, uint flags);
    public static uint[] GuiResources(uint pid) {
        IntPtr h = OpenProcess(0x1000, false, pid);
        if (h == IntPtr.Zero) h = OpenProcess(0x0400, false, pid);
        if (h == IntPtr.Zero) return null;
        try { return new uint[] { GetGuiResources(h, 0), GetGuiResources(h, 1) }; }
        finally { CloseHandle(h); }
    }
}
'@

function Resolve-Root([int]$id, [string]$name) {
    if ($id -gt 0) {
        $p = Get-Process -Id $id -ErrorAction SilentlyContinue
        if (!$p) { throw "Process $id not found" }
        return $p
    }
    $c = @(Get-Process -Name $name -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending)
    if ($c.Count -eq 0) { throw "No process named '$name' is running" }
    return $c[0]
}

function Get-ProcessTree([int]$rootPid) {
    $all = @(Get-CimInstance Win32_Process)
    $byId = @{}
    foreach ($p in $all) { $byId[[int]$p.ProcessId] = $p }
    $queue = New-Object System.Collections.Generic.Queue[int]
    $queue.Enqueue($rootPid)
    $seen = @{}
    $tree = New-Object System.Collections.Generic.List[object]
    while ($queue.Count -gt 0) {
        $id = $queue.Dequeue()
        if ($seen.ContainsKey($id)) { continue }
        $seen[$id] = $true
        if ($byId.ContainsKey($id)) {
            $tree.Add($byId[$id])
            foreach ($p in $all) {
                if ([int]$p.ParentProcessId -eq $id -and !$seen.ContainsKey([int]$p.ProcessId)) {
                    $queue.Enqueue([int]$p.ProcessId)
                }
            }
        }
    }
    return $tree.ToArray()
}

function Percentile([double[]]$values, [double]$p) {
    if ($values.Count -eq 0) { return [double]::NaN }
    $sorted = @($values | Sort-Object)
    $i = [int][math]::Ceiling($p / 100.0 * $sorted.Count) - 1
    if ($i -lt 0) { $i = 0 }
    if ($i -ge $sorted.Count) { $i = $sorted.Count - 1 }
    return [double]$sorted[$i]
}

function Summarize([double[]]$values) {
    if ($values.Count -eq 0) { return [ordered]@{ avg = $null; p50 = $null; p95 = $null; max = $null; min = $null } }
    $sum = 0.0
    foreach ($v in $values) { $sum += $v }
    return [ordered]@{
        avg = [math]::Round($sum / $values.Count, 2)
        p50 = [math]::Round((Percentile $values 50), 2)
        p95 = [math]::Round((Percentile $values 95), 2)
        max = [math]::Round((Percentile $values 100), 2)
        min = [math]::Round((Percentile $values 0), 2)
    }
}

function New-Counter([string]$category, [string]$name, [string]$instance = '') {
    try {
        if ($instance -eq '') { return (New-Object System.Diagnostics.PerformanceCounter($category, $name)) }
        return (New-Object System.Diagnostics.PerformanceCounter($category, $name, $instance))
    } catch { return $null }
}

$root = Resolve-Root $ProcessId $ProcessName
$pidTarget = [int]$root.Id
$os = Get-CimInstance Win32_OperatingSystem
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$logicalCpus = [int]$cpu.NumberOfLogicalProcessors

$sysCpu = New-Counter 'Processor' '% Processor Time' '_Total'
$sysMem = New-Counter 'Memory' 'Available MBytes'
if ($sysCpu) { $null = $sysCpu.NextValue() }
if ($sysMem) { $null = $sysMem.NextValue() }

$gpuCounters = @()
$gpuKey = ''
function Refresh-GpuCounters([int[]]$pids) {
    $script:gpuKey = ($pids | Sort-Object) -join ','
    $found = @()
    $samples = (Get-Counter '\GPU Engine(*)\Utilization Percentage' -SampleInterval 1 -MaxSamples 1 -ErrorAction SilentlyContinue).CounterSamples
    if ($samples) {
        foreach ($s in $samples) {
            foreach ($id in $pids) {
                if ($s.InstanceName -match ('_pid_' + $id + '_')) { $found += $s.InstanceName; break }
            }
        }
    }
    $script:gpuCounters = @()
    foreach ($gi in ($found | Select-Object -Unique)) {
        $gc = New-Counter 'GPU Engine' 'Utilization Percentage' $gi
        if ($gc) { $null = $gc.NextValue(); $script:gpuCounters += $gc }
    }
}
[void](Refresh-GpuCounters @($pidTarget))

if (!$OutDir) { $OutDir = Join-Path (Get-Location).Path 'target/perf-measure' }
if (!(Test-Path -LiteralPath $OutDir)) { New-Item -ItemType Directory -Force -Path $OutDir | Out-Null }
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$csvPath = Join-Path $OutDir ("perf-$State-$stamp.csv")
$jsonPath = Join-Path $OutDir ("perf-$State-$stamp.json")
$meta = [ordered]@{
    state = $State
    root_pid = $pidTarget
    exe = $root.Path
    os = $os.Caption + ' ' + $os.Version
    cpu = $cpu.Name
    logical_cpus = $logicalCpus
    total_ram_mb = [math]::Round($os.TotalVisibleMemorySize / 1024, 1)
    screen = "$([System.Windows.Forms.SystemInformation]::VirtualScreen.Width)x$([System.Windows.Forms.SystemInformation]::VirtualScreen.Height)"
    measured_at = (Get-Date).ToString('o')
    seconds = $Seconds
    interval_ms = $IntervalMs
    stop_file = $StopFile
    stop_after_child_idle_secs = $StopAfterChildIdleSecs
    scope = 'process_tree'
    notes = 'cpu_pct is percent of one logical core; cpu_machine_pct is whole-machine percent; RAM/CPU include child processes such as FFmpeg'
}

$rows = New-Object System.Collections.Generic.List[object]
$series = [ordered]@{}
foreach ($k in @('cpu_pct','cpu_machine_pct','private_mb','ws_mb','gdi_objects','user_objects','handles','threads','io_read_kb_s','io_write_kb_s','gpu_pct','child_count','ffmpeg_count','child_cpu_pct','child_private_mb','sys_cpu_pct','sys_avail_mb')) {
    $series[$k] = New-Object System.Collections.Generic.List[double]
}

$prev = @{}
$prevWall = $null
$loopStart = Get-Date
$childFirstMs = $null
$childLastMs = $null
$sawChild = $false
$noChildSince = $null
$deadline = $loopStart.AddSeconds($Seconds)
Start-Sleep -Milliseconds ([math]::Min(250, $IntervalMs))
while ((Get-Date) -lt $deadline) {
    if ($StopFile -and (Test-Path -LiteralPath $StopFile)) { break }
    $now = Get-Date
    $wall = if ($prevWall) { ($now - $prevWall).TotalSeconds } else { 0.0 }
    $tree = Get-ProcessTree $pidTarget
    $pids = @($tree | ForEach-Object { [int]$_.ProcessId })
    $live = @{}
    foreach ($id in $pids) {
        $p = Get-Process -Id $id -ErrorAction SilentlyContinue
        if ($p) { $live[$id] = $p }
    }
    $keyNow = (($pids | Where-Object { $live.ContainsKey($_) } | Sort-Object) -join ',')
    if ($keyNow -ne $gpuKey) { [void](Refresh-GpuCounters @($pids | Where-Object { $live.ContainsKey($_) })) }

    $allCpu = 0.0; $childCpu = 0.0; $allPrivate = 0.0; $childPrivate = 0.0; $allWs = 0.0
    $gdi = 0.0; $user = 0.0; $handles = 0.0; $threads = 0.0
    $readDelta = 0.0; $writeDelta = 0.0; $ffmpeg = 0; $children = 0
    foreach ($cim in $tree) {
        $id = [int]$cim.ProcessId
        if (!$live.ContainsKey($id)) { continue }
        $p = $live[$id]
        $isChild = $id -ne $pidTarget
        if ($isChild) { $children++ }
        if ($cim.Name -match '^ffmpeg') { $ffmpeg++ }
        $allPrivate += [double]$p.PrivateMemorySize64
        $allWs += [double]$p.WorkingSet64
        $handles += [double]$p.HandleCount
        $threads += [double]$p.Threads.Count
        if ($isChild) { $childPrivate += [double]$p.PrivateMemorySize64 }
        $gui = [BenchWin32]::GuiResources([uint32]$id)
        if ($gui) { $gdi += [double]$gui[0]; $user += [double]$gui[1] }
        if ($prev.ContainsKey($id) -and $wall -gt 0) {
            $dcpu = [math]::Max(0.0, $p.CPU - [double]$prev[$id].cpu)
            $dread = [math]::Max(0.0, [double]$cim.ReadTransferCount - [double]$prev[$id].read)
            $dwrite = [math]::Max(0.0, [double]$cim.WriteTransferCount - [double]$prev[$id].write)
            $allCpu += $dcpu
            $readDelta += $dread
            $writeDelta += $dwrite
            if ($isChild) { $childCpu += $dcpu }
        }
        $prev[$id] = @{ cpu = [double]$p.CPU; read = [double]$cim.ReadTransferCount; write = [double]$cim.WriteTransferCount }
    }
    foreach ($oldId in @($prev.Keys)) { if ($pids -notcontains $oldId) { $prev.Remove($oldId) } }

    $gpu = [double]::NaN
    if ($gpuCounters.Count -gt 0) {
        $gpu = 0.0
        foreach ($gc in $gpuCounters) {
            try { $gpu += [double]$gc.NextValue() } catch {}
        }
    }
    $cpuCore = if ($wall -gt 0) { $allCpu / $wall * 100.0 } else { 0.0 }
    $childCpuPct = if ($wall -gt 0) { $childCpu / $wall * 100.0 } else { 0.0 }
    $rec = [ordered]@{
        time = $now.ToString('o')
        state = $State
        cpu_pct = [math]::Round($cpuCore, 2)
        cpu_machine_pct = [math]::Round($cpuCore / $logicalCpus, 2)
        private_mb = [math]::Round($allPrivate / 1MB, 2)
        ws_mb = [math]::Round($allWs / 1MB, 2)
        gdi_objects = [math]::Round($gdi, 0)
        user_objects = [math]::Round($user, 0)
        handles = [math]::Round($handles, 0)
        threads = [math]::Round($threads, 0)
        io_read_kb_s = [math]::Round(($readDelta / 1KB) / [math]::Max($wall, 0.001), 2)
        io_write_kb_s = [math]::Round(($writeDelta / 1KB) / [math]::Max($wall, 0.001), 2)
        gpu_pct = if ([double]::IsNaN($gpu)) { [double]::NaN } else { [math]::Round($gpu, 2) }
        child_count = [double]$children
        ffmpeg_count = [double]$ffmpeg
        child_cpu_pct = [math]::Round($childCpuPct, 2)
        child_private_mb = [math]::Round($childPrivate / 1MB, 2)
        sys_cpu_pct = if ($sysCpu) { [math]::Round([double]$sysCpu.NextValue(), 2) } else { [double]::NaN }
        sys_avail_mb = if ($sysMem) { [math]::Round([double]$sysMem.NextValue(), 1) } else { [double]::NaN }
    }
    $rows.Add($rec)
    foreach ($k in $series.Keys) {
        $v = $rec[$k]
        if (![double]::IsNaN($v)) { $series[$k].Add([double]$v) }
    }
    $elapsedMs = [math]::Round(((Get-Date) - $loopStart).TotalMilliseconds, 0)
    if ($children -gt 0) {
        if ($null -eq $childFirstMs) { $childFirstMs = $elapsedMs }
        $childLastMs = $elapsedMs
        $noChildSince = $null
        $sawChild = $true
    } elseif ($sawChild -and $StopAfterChildIdleSecs -gt 0) {
        if ($null -eq $noChildSince) { $noChildSince = Get-Date }
        elseif (((Get-Date) - $noChildSince).TotalSeconds -ge $StopAfterChildIdleSecs) {
            $prevWall = $now
            break
        }
    }
    $prevWall = $now
    $remaining = ($deadline - (Get-Date)).TotalMilliseconds
    if ($remaining -gt 0) { Start-Sleep -Milliseconds ([int][math]::Min($remaining, $IntervalMs)) }
}

$doneAt = Get-Date
$meta['actual_duration_ms'] = [math]::Round(($doneAt - $loopStart).TotalMilliseconds, 0)
$meta['child_first_ms'] = $childFirstMs
$meta['child_last_ms'] = $childLastMs
if ($null -ne $childFirstMs -and $null -ne $childLastMs) { $meta['child_wall_ms'] = [math]::Round($childLastMs - $childFirstMs, 0) } else { $meta['child_wall_ms'] = $null }
$rows | Export-Csv -LiteralPath $csvPath -NoTypeInformation -Encoding UTF8
$summary = [ordered]@{ meta = $meta; samples = $rows.Count; metrics = [ordered]@{} }
foreach ($k in $series.Keys) { $summary.metrics[$k] = Summarize $series[$k].ToArray() }
$utf8 = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText($jsonPath, ($summary | ConvertTo-Json -Depth 6), $utf8)

if (!$Quiet) {
    Write-Host "STATE=$State PID=$pidTarget SAMPLES=$($rows.Count) CSV=$csvPath JSON=$jsonPath"
    foreach ($k in $series.Keys) {
        $m = $summary.metrics[$k]
        if ($null -ne $m.avg) {
            Write-Host ("  {0,-18} avg={1,-9} p50={2,-9} p95={3,-9} max={4}" -f $k, $m.avg, $m.p50, $m.p95, $m.max)
        } else {
            Write-Host ("  {0,-18} NOT_MEASURED" -f $k)
        }
    }
}
