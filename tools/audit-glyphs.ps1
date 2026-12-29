[CmdletBinding()]
param([string]$Root = 'src')
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8

# Only prose punctuation is allowed outside ASCII and Unicode letters.
# Every emoji, dingbat, geometric shape, box-drawing character, or standalone
# symbol used as a control must be a rasterized SVG from assets/icons via Icon.
$allowed = [System.Collections.Generic.HashSet[int]]::new()
foreach ($cp in @(
    0x00AB, 0x00BB, 0x00B7, 0x00D7, # « » · ×
    0x2013, 0x2014, 0x2022, 0x2026, # – — • …
    0x2190, 0x2191, 0x2192, 0x2193, # ← ↑ → ↓
    0x2248, 0x2265                  # ≈ ≥
)) {
    [void]$allowed.Add($cp)
}

$files = Get-ChildItem -Recurse -File -Filter *.rs $Root | Sort-Object FullName
$bad = 0
foreach ($f in $files) {
    $rel = $f.FullName.Replace((Get-Location).Path + '\', '')
    $lines = Get-Content -LiteralPath $f.FullName -Encoding UTF8
    $n = 0
    foreach ($line in $lines) {
        $n++
        foreach ($ch in $line.ToCharArray()) {
            $cp = [int][char]$ch
            if ($cp -le 127 -or [char]::IsLetter($ch) -or $allowed.Contains($cp)) { continue }
            $bad++
            Write-Output ('GLYPH {0}:{1}  U+{2:X4} ''{3}''  {4}' -f $rel, $n, $cp, $ch, $line.Trim())
        }
    }
}
Write-Output ('--- {0} file(s), {1} forbidden non-text glyph(s) ---' -f $files.Count, $bad)
if ($bad -gt 0) { exit 1 }
