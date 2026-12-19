[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][ValidateSet('beta','tag')][string]$Channel,
    [Parameter(Mandatory=$true)][string]$Version,
    [Parameter(Mandatory=$true)][string]$MsixUrl,
    [Parameter(Mandatory=$true)][string]$OutputPath,
    [string]$Root = '.'
)
$ErrorActionPreference = 'Stop'
if ($Version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$') { throw "Version must have four numeric parts: $Version" }
$channels = Get-Content -LiteralPath (Join-Path $Root 'packaging\channels.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$def = $channels.PSObject.Properties[$Channel].Value
if (-not $def) { throw "Unknown channel: $Channel" }
$templatePath = Join-Path $Root 'packaging\RustShot.appinstaller.template'
$text = Get-Content -LiteralPath $templatePath -Raw -Encoding UTF8
$escape = [System.Security.SecurityElement]
$map = [ordered]@{
    '{{VERSION}}' = $Version
    '{{FEED_URL}}' = [string]$def.feed_url
    '{{PACKAGE_NAME}}' = [string]$def.package_name
    '{{PUBLISHER}}' = [string]$def.publisher
    '{{ARCH}}' = [string]$def.architecture
    '{{MSIX_URL}}' = $MsixUrl
}
foreach ($key in $map.Keys) { $text = $text.Replace($key, $escape::Escape([string]$map[$key])) }
if ($text.Contains('{{')) { throw 'Unreplaced appinstaller token' }
$null = [xml]$text
$full = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputPath)
$parent = Split-Path -Parent $full
if ($parent -and -not (Test-Path -LiteralPath $parent)) { New-Item -ItemType Directory -Force -Path $parent | Out-Null }
$utf8 = New-Object System.Text.UTF8Encoding($false)
[IO.File]::WriteAllText($full, $text, $utf8)
Write-Output $full
