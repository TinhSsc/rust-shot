[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][ValidateSet('beta','stable')][string]$Channel,
    [Parameter(Mandatory=$true)][string]$ReleaseTag,
    [string]$Source = 'target/velopack/Releases/releases.win.json',
    [string]$Branch = 'master',
    [string]$Root = '.',
    [string]$Repo = $env:GITHUB_REPOSITORY,
    [string]$Token = $env:GITHUB_TOKEN,
    [switch]$NoVerify
)
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
if ([string]::IsNullOrWhiteSpace($Repo) -or [string]::IsNullOrWhiteSpace($Token)) { throw 'Missing GITHUB_REPOSITORY or GITHUB_TOKEN' }
$channelKey = if ($Channel -eq 'stable') { 'tag' } else { 'beta' }
$channels = Get-Content -LiteralPath (Join-Path $Root 'packaging\channels.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$def = $channels.PSObject.Properties[$channelKey].Value
if (-not $def) { throw "Unknown channel: $channelKey" }
$feedFile = ([string]$def.velopack_feed_file) -replace '\\','/'
$feedUrl = ([string]$def.velopack_base_url).TrimEnd('/') + '/releases.win.json'
$sourcePath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Source)
if (-not (Test-Path -LiteralPath $sourcePath -PathType Leaf)) { throw "Missing Velopack feed source: $sourcePath" }
$feed = Get-Content -LiteralPath $sourcePath -Raw -Encoding UTF8 | ConvertFrom-Json
$assets = @($feed.Assets | ForEach-Object {
    $name = [string]$_.FileName
    if ([string]::IsNullOrWhiteSpace($name)) { throw 'Velopack feed asset is missing FileName' }
    $url = "https://github.com/$Repo/releases/download/$ReleaseTag/$name"
    $_ | Add-Member -NotePropertyName Url -NotePropertyValue $url -Force
    $_
})
if ($assets.Count -eq 0) { throw 'Velopack feed has no assets' }
$full = @($assets | Where-Object { [string]$_.Type -eq 'Full' } | Select-Object -First 1)
if ($full.Count -ne 1) { throw 'Velopack feed has no Full asset' }
$version = [string]$full[0].Version
$out = [ordered]@{
    Assets = $assets
    PortableUrl = "https://github.com/$Repo/releases/download/$ReleaseTag/rust-shot-win-Portable.zip"
    ReleaseUrl = "https://github.com/$Repo/releases/tag/$ReleaseTag"
}
$json = $out | ConvertTo-Json -Depth 6 -Compress
$parsed = $json | ConvertFrom-Json
if (-not $parsed.Assets -or @($parsed.Assets).Count -ne $assets.Count) { throw 'Velopack feed JSON does not preserve Assets array' }
$bytes = [Text.Encoding]::UTF8.GetBytes($json)
$content = [Convert]::ToBase64String($bytes)
$headers = @{
    Authorization = "Bearer $Token"
    Accept = 'application/vnd.github+json'
    'X-GitHub-Api-Version' = '2022-11-28'
    'User-Agent' = 'rust-shot-release'
}
$uri = "https://api.github.com/repos/$Repo/contents/$feedFile"
$sha = $null
try {
    $existing = Invoke-RestMethod -Uri "${uri}?ref=$Branch" -Headers $headers -Method Get
    $sha = $existing.sha
} catch {
    $status = $null
    if ($_.Exception.Response) { $status = [int]$_.Exception.Response.StatusCode }
    if ($status -ne 404) { throw }
}
$message = "chore: publish velopack $Channel $version feed"
$payload = [ordered]@{
    message = $message
    content = $content
    branch = $Branch
    committer = [ordered]@{ name = 'github-actions[bot]'; email = '41898282+github-actions[bot]@users.noreply.github.com' }
}
if ($sha) { $payload.sha = $sha }
Invoke-RestMethod -Uri $uri -Headers $headers -Method Put -Body ($payload | ConvertTo-Json -Depth 5) -ContentType 'application/json' | Out-Null
if ($NoVerify) { return }
$deadline = (Get-Date).AddMinutes(15)
$verified = $false
$lastReason = 'no response yet'
$delay = 5
while ((Get-Date) -lt $deadline) {
    Start-Sleep -Seconds $delay
    $delay = 10
    try {
        $request = [System.Net.HttpWebRequest]::Create($feedUrl)
        $request.AllowAutoRedirect = $false
        $request.Timeout = 15000
        $request.UserAgent = 'rust-shot-release-check'
        $response = $null
        try {
            $response = $request.GetResponse()
            $code = [int]$response.StatusCode
            $location = $response.Headers['Location']
            $contentType = [string]$response.ContentType
            if ($code -ge 300 -and $code -lt 400) { throw "Feed URL redirects (HTTP $code)" }
            if ($code -ne 200) { $lastReason = "HTTP $code"; continue }
            if ($location) { throw "Feed URL redirects to $location" }
            if ($contentType -match 'text/html') { throw "Feed served as HTML ($contentType)" }
            if ($contentType -notmatch 'application/json') { $lastReason = "Unexpected feed MIME type: $contentType"; continue }
            $reader = New-Object System.IO.StreamReader($response.GetResponseStream(), [Text.Encoding]::UTF8)
            $body = $reader.ReadToEnd()
            $reader.Close()
            $remote = $body | ConvertFrom-Json
            $remoteAssets = @($remote.Assets)
            $remoteFull = @($remoteAssets | Where-Object { [string]$_.Type -eq 'Full' } | Select-Object -First 1)
            if ($remoteFull.Count -ne 1 -or [string]$remoteFull[0].Version -ne $version) { $lastReason = 'version mismatch'; continue }
            if ([string]$remote.PortableUrl -ne [string]$out['PortableUrl']) { $lastReason = 'PortableUrl mismatch'; continue }
            if ([string]$remote.ReleaseUrl -ne [string]$out['ReleaseUrl']) { $lastReason = 'ReleaseUrl mismatch'; continue }
            $verified = $true
            Write-Output "Velopack feed verified $feedUrl ($contentType) version $version"
            break
        } catch [System.Net.WebException] {
            if ($_.Exception.Response) {
                $errResp = $_.Exception.Response
                $code = [int]$errResp.StatusCode
                if ($code -ge 300 -and $code -lt 400) { throw "Feed URL redirects (HTTP $code)" }
                $lastReason = "HTTP $code"
                if ($code -eq 429) { $delay = 60 }
            } else {
                $lastReason = $_.Exception.Message
            }
        } finally {
            if ($response) { $response.Close() }
        }
    } catch {
        if ($_.Exception.Message -match 'redirects|HTML|MIME') { throw }
        $lastReason = $_.Exception.Message
    }
}
if (-not $verified) { throw "Published Velopack feed was not verified at $feedUrl ($lastReason)" }
