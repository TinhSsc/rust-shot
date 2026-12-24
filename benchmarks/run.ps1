#requires -Version 5.1
<#
.SYNOPSIS
  Guided Performance Benchmark runner for Rust Shot (11 main functions).
.DESCRIPTION
  Measures the whole process tree (Rust Shot + child FFmpeg) for each main
  function, runs ffprobe on recorded/exported videos, and writes a simple
  README-ready table (summary.md) plus CSV/JSON details.
.EXAMPLE
  powershell -NoProfile -ExecutionPolicy Bypass -File benchmarks/run.ps1
  powershell -NoProfile -ExecutionPolicy Bypass -File benchmarks/run.ps1 -Launch -Scenario startup
  powershell -NoProfile -ExecutionPolicy Bypass -File benchmarks/run.ps1 -AutoSeconds 10 -Scenario hidden_idle
#>
[CmdletBinding()]
param(
    [string]$Exe = 'dist/latest/rust-shot.exe',
    [int]$ProcessId = 0,
    [string]$OutDir = '',
    [ValidateRange(250, 5000)][int]$IntervalMs = 500,
    [string[]]$Scenario = @(),
    [int]$AutoSeconds = 0,
    [switch]$Launch,
    [switch]$SkipProbe
)
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch {}
Add-Type -AssemblyName System.Windows.Forms
$repoRoot = (Get-Location).Path
$bench = Join-Path $repoRoot 'benchmarks'
$sampler = Join-Path $bench 'measure.ps1'
$summarizer = Join-Path $bench 'summarize.ps1'
if (!(Test-Path -LiteralPath $sampler)) { throw "Run from the repo root (missing $sampler)" }

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class BenchWindow {
    public delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr l);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
    public struct R { public int L, T, Rt, B; }
    public static bool HasVisible(uint want) {
        bool found = false;
        EnumWindows((h, l) => {
            uint pid; GetWindowThreadProcessId(h, out pid);
            if (pid == want && IsWindowVisible(h)) {
                R r; GetWindowRect(h, out r);
                if ((r.Rt - r.L) > 200 && (r.B - r.T) > 20) { found = true; return false; }
            }
            return true;
        }, IntPtr.Zero);
        return found;
    }
}
'@

$allScenarios = (Get-Content -LiteralPath (Join-Path $bench 'scenarios/scenarios.json') -Raw -Encoding UTF8 | ConvertFrom-Json).scenarios
if ($Scenario.Count -gt 0) {
    $missing = @($Scenario | Where-Object { $s = $_; -not ($allScenarios | Where-Object { $_.id -eq $s }) })
    if ($missing.Count -gt 0) { throw ('Unknown scenario(s): ' + ($missing -join ', ')) }
    $selected = @($allScenarios | Where-Object { $Scenario -contains $_.id })
} else {
    $selected = @($allScenarios)
}

function Find-RustShot {
    if ($ProcessId -gt 0) {
        $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
        if (!$p) { throw "Process $ProcessId not found" }
        return $p
    }
    return @(Get-Process -Name 'rust-shot' -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending) | Select-Object -First 1
}

$startupMs = $null
$target = Find-RustShot
$wantsStartup = @($selected | Where-Object { $_.id -eq 'startup' }).Count -gt 0
if (!$target -and ($Launch -or $wantsStartup)) {
    $exePath = $Exe
    if (![System.IO.Path]::IsPathRooted($exePath)) { $exePath = Join-Path $repoRoot $exePath }
    if (!(Test-Path -LiteralPath $exePath)) { throw "Missing EXE: $exePath" }
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = Start-Process -FilePath $exePath -PassThru
    $deadline = (Get-Date).AddSeconds(20)
    while ((Get-Date) -lt $deadline) {
        if (BenchWindow::HasVisible([uint32]$proc.Id)) { break }
        Start-Sleep -Milliseconds 25
    }
    $sw.Stop()
    if (BenchWindow::HasVisible([uint32]$proc.Id)) { $startupMs = [math]::Round($sw.Elapsed.TotalMilliseconds, 1) }
    $target = Get-Process -Id $proc.Id
    Write-Host ('Started EXE pid=' + $target.Id + ' startup_ms=' + $(if ($null -ne $startupMs) { $startupMs } else { 'NOT_MEASURED' }))
} elseif (!$target) {
    throw 'No rust-shot process is running. Start the app first, or run with -Launch / with the startup scenario selected.'
}
$pidTarget = [int]$target.Id

if (!$OutDir) { $OutDir = Join-Path $bench ('results/' + (Get-Date -Format 'yyyyMMdd-HHmmss')) }
if (![System.IO.Path]::IsPathRooted($OutDir)) { $OutDir = Join-Path $repoRoot $OutDir }
if (!(Test-Path -LiteralPath $OutDir)) { New-Item -ItemType Directory -Force -Path $OutDir | Out-Null }
$OutDir = (Resolve-Path -LiteralPath $OutDir).Path

$os = Get-CimInstance Win32_OperatingSystem
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$exeFull = $target.Path
$exeSha = $null
if ($exeFull -and (Test-Path -LiteralPath $exeFull)) { $exeSha = (Get-FileHash -LiteralPath $exeFull -Algorithm SHA256).Hash.ToLowerInvariant() }
$gitCommit = $null
try { $gitCommit = (& git -C $repoRoot rev-parse HEAD 2>$null).Trim() } catch {}
$meta = [ordered]@{
    run_id = Split-Path -Leaf $OutDir
    measured_at = (Get-Date).ToString('o')
    os = $os.Caption + ' ' + $os.Version
    cpu = $cpu.Name
    logical_cpus = [int]$cpu.NumberOfLogicalProcessors
    total_ram_mb = [math]::Round($os.TotalVisibleMemorySize / 1024, 1)
    screen = "$([System.Windows.Forms.SystemInformation]::VirtualScreen.Width)x$([System.Windows.Forms.SystemInformation]::VirtualScreen.Height)"
    exe = $exeFull
    exe_sha256 = $exeSha
    git_commit = $gitCommit
    root_pid = $pidTarget
    interval_ms = $IntervalMs
    auto_seconds = $AutoSeconds
    startup_ms = $startupMs
    scenarios = @($selected | ForEach-Object { $_.id })
    scope = 'process_tree'
    notes = 'Guided benchmark; CPU/RAM/GPU include child FFmpeg processes; NOT_MEASURED means not observed or unavailable'
}
$utf8 = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText((Join-Path $OutDir 'meta.json'), ($meta | ConvertTo-Json -Depth 6), $utf8)
if ($null -ne $startupMs) {
    [System.IO.File]::WriteAllText((Join-Path $OutDir 'startup.json'), ([ordered]@{ startup_ms = $startupMs; measured_at = (Get-Date).ToString('o') } | ConvertTo-Json), $utf8)
}

function Find-Ffprobe {
    $local = Join-Path $repoRoot 'packaging/ffmpeg/ffprobe.exe'
    if (Test-Path -LiteralPath $local) { return $local }
    $cmd = Get-Command ffprobe.exe -ErrorAction SilentlyContinue
    if (!$cmd) { $cmd = Get-Command ffprobe -ErrorAction SilentlyContinue }
    if ($cmd) { return $cmd.Source }
    return $null
}

function Get-VideoDir {
    try {
        $prefsFile = Join-Path $env:APPDATA 'rust-shot/preferences.json'
        if (Test-Path -LiteralPath $prefsFile) {
            $prefs = Get-Content -LiteralPath $prefsFile -Raw -Encoding UTF8 | ConvertFrom-Json
            if ($prefs.directories -and @($prefs.directories).Count -ge 2) { return [string]$prefs.directories[1] }
        }
    } catch {}
    return (Join-Path ([Environment]::GetFolderPath('MyVideos')) 'rust-shot')
}

function Invoke-Probe([string]$state, [datetime]$since) {
    if ($SkipProbe) { return }
    $ffprobe = Find-Ffprobe
    if (!$ffprobe) { Write-Host 'ffprobe not found; probe=NOT_MEASURED'; return }
    $videoDir = Get-VideoDir
    $candidates = @()
    if (Test-Path -LiteralPath $videoDir) {
        $candidates = @(Get-ChildItem -LiteralPath $videoDir -File -ErrorAction SilentlyContinue |
            Where-Object { $_.LastWriteTime -ge $since.AddSeconds(-5) -and $_.Extension -match '^\.(mp4|mkv|webm)$' } |
            Sort-Object LastWriteTime -Descending | Select-Object -First 5)
    }
    if ($candidates.Count -eq 0) {
        $typed = Read-Host 'Paste path to the output video (Enter to skip)'
        if ($typed -and (Test-Path -LiteralPath $typed.Trim('"'))) { $candidates = @(Get-Item -LiteralPath $typed.Trim('"')) }
    }
    if ($candidates.Count -eq 0) { Write-Host 'No output video found; probe=NOT_MEASURED'; return }
    $probes = @()
    foreach ($c in $candidates) {
        $raw = & $ffprobe -v error -show_entries 'stream=codec_type,codec_name,width,height,r_frame_rate,avg_frame_rate,bit_rate,nb_frames' -show_entries 'format=duration,format_name,bit_rate' -of json $c.FullName
        if ($LASTEXITCODE -eq 0 -and $raw) {
            $obj = ($raw -join [Environment]::NewLine) | ConvertFrom-Json
            $obj | Add-Member -NotePropertyName '_file' -NotePropertyValue $c.Name -Force
            $probes += $obj
        }
    }
    if ($probes.Count -gt 0) {
        $probeOut = Join-Path $OutDir ('probe-' + $state + '.json')
        [System.IO.File]::WriteAllText($probeOut, ($probes | ConvertTo-Json -Depth 8), $utf8)
        Write-Host ('PROBE=' + $probeOut + ' files=' + (($candidates | ForEach-Object { $_.Name }) -join ', '))
    }
}

Write-Host '============================================================'
Write-Host ' Rust Shot Performance Benchmark (11 main functions)'
Write-Host ' Process tree: Rust Shot + child FFmpeg'
Write-Host (' OutDir: ' + $OutDir)
Write-Host '============================================================'

foreach ($sc in $selected) {
    $secs = [int]$sc.default_seconds
    if ($AutoSeconds -gt 0) { $secs = $AutoSeconds }
    $stopFile = Join-Path $OutDir ('.stop-' + $sc.id)
    if (Test-Path -LiteralPath $stopFile) { Remove-Item -LiteralPath $stopFile -Force }
    $log = Join-Path $OutDir ('live-' + $sc.id + '.log')
    $err = Join-Path $OutDir ('live-' + $sc.id + '.err')
    $startedAt = Get-Date

    $argList = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', ('"' + $sampler + '"'), '-State', $sc.id, '-ProcessId', "$pidTarget", '-IntervalMs', "$IntervalMs", '-OutDir', ('"' + $OutDir + '"'))
    if ($sc.PSObject.Properties.Name -contains 'child_idle_stop' -and $sc.child_idle_stop -gt 0) {
        $argList += @('-StopAfterChildIdleSecs', "$($sc.child_idle_stop)")
    }

    Write-Host ''
    Write-Host ('=== ' + $sc.table + ' (' + $sc.id + ') ===')
    Write-Host ('Huong dan: ' + $sc.hint)

    $autoStartup = ($sc.id -eq 'startup' -and $null -ne $startupMs)
    if ($AutoSeconds -gt 0 -or $autoStartup) {
        Write-Host ("Auto mode: sampling " + $secs + "s...")
        $argList += @('-Seconds', "$secs")
        $child = Start-Process -FilePath 'powershell.exe' -ArgumentList $argList -PassThru -WindowStyle Hidden -RedirectStandardOutput $log -RedirectStandardError $err
        $child.WaitForExit(($secs + 20) * 1000) | Out-Null
    } else {
        Write-Host ('Nhan Enter de BAT DAU (tu dong dung sau ' + $secs + 's, hoac Enter de dung som)...')
        [void][Console]::ReadLine()
        $startedAt = Get-Date
        $argList += @('-Seconds', "$secs", '-StopFile', ('"' + $stopFile + '"'))
        $child = Start-Process -FilePath 'powershell.exe' -ArgumentList $argList -PassThru -WindowStyle Hidden -RedirectStandardOutput $log -RedirectStandardError $err
        $lastNotice = 0
        while (!$child.HasExited) {
            $elapsed = ((Get-Date) - $startedAt).TotalSeconds
            if ($elapsed -ge $secs) { break }
            if (($elapsed - $lastNotice) -ge 5) {
                Write-Host ('  ... dang do ' + [math]::Round($elapsed) + 's / ' + $secs + 's')
                $lastNotice = $elapsed
            }
            if ([Console]::KeyAvailable) {
                $key = [Console]::ReadKey($true)
                if ($key.Key -eq [ConsoleKey]::Enter) { break }
            }
            Start-Sleep -Milliseconds 100
        }
        if (!$child.HasExited) {
            New-Item -ItemType File -Path $stopFile -Force | Out-Null
            $child.WaitForExit(15000) | Out-Null
            if (!$child.HasExited) { Stop-Process -Id $child.Id -Force -ErrorAction SilentlyContinue }
        }
        Remove-Item -LiteralPath $stopFile -Force -ErrorAction SilentlyContinue
    }

    if (Test-Path -LiteralPath $log) { Get-Content -LiteralPath $log | ForEach-Object { Write-Host $_ } }
    $errText = Get-Content -LiteralPath $err -Raw -ErrorAction SilentlyContinue
    if ($errText -and $errText.Trim()) { Write-Host ('LOI: ' + $errText.Trim()) }
    if ($sc.probe) { Invoke-Probe $sc.id $startedAt }
}

Write-Host ''
& $summarizer -RunDir $OutDir
Write-Host ''
Write-Host ('DONE. Results: ' + $OutDir)
