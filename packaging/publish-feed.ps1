[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][ValidateSet('beta','tag')][string]$Channel,
    [Parameter(Mandatory=$true)][string]$Version,
    [Parameter(Mandatory=$true)][string]$MsixUrl,
    [string]$Branch = 'master',
    [string]$Root = '.',
    [string]$Repo = $env:GITHUB_REPOSITORY,
    [string]$Token = $env:GITHUB_TOKEN,
    [switch]$NoVerify
)
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
if ([string]::IsNullOrWhiteSpace($Repo) -or [string]::IsNullOrWhiteSpace($Token)) { throw 'Missing GITHUB_REPOSITORY or GITHUB_TOKEN' }
$channels = Get-Content -LiteralPath (Join-Path $Root 'packaging\channels.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$def = $channels.PSObject.Properties[$Channel].Value
if (-not $def) { throw "Unknown channel: $Channel" }
$feedFile = ([string]$def.feed_file) -replace '\\','/'
$feedUrl = [string]$def.feed_url
$tempRoot = Join-Path ([IO.Path]::GetTempPath()) ("rust-shot-feed-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $tempRoot | Out-Null
try {
    $feedPath = Join-Path $tempRoot 'feed.appinstaller'
    & (Join-Path $Root 'packaging\new-appinstaller.ps1') -Channel $Channel -Version $Version -MsixUrl $MsixUrl -OutputPath $feedPath -Root $Root | Out-Null
    $bytes = [IO.File]::ReadAllBytes($feedPath)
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
    $message = "chore: publish $Channel $Version update feed"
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
                if ($contentType -notmatch '^(application/appinstaller|application/xml|text/xml|application/octet-stream)') {
                    throw "Unexpected feed MIME type: $contentType"
                }
                $reader = New-Object System.IO.StreamReader($response.GetResponseStream(), [Text.Encoding]::UTF8)
                $body = $reader.ReadToEnd()
                $reader.Close()
                [xml]$xml = $body
                $rootNode = $xml.DocumentElement
                $main = $xml.SelectSingleNode("//*[local-name()='MainPackage']")
                if ($rootNode.Uri -ne $feedUrl) { $lastReason = 'root Uri mismatch'; continue }
                if ($main.Version -ne $Version) { $lastReason = "version $($main.Version) not $Version"; continue }
                if ($main.Uri -ne $MsixUrl) { $lastReason = 'MSIX Uri mismatch'; continue }
                if ($main.Name -ne [string]$def.package_name -or $main.Publisher -ne [string]$def.publisher -or $main.ProcessorArchitecture -ne [string]$def.architecture) {
                    throw 'Published feed identity mismatch'
                }
                $verified = $true
                Write-Output "Feed verified $feedUrl ($contentType) version $Version"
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
            if ($_.Exception.Message -match 'redirects|HTML|identity|MIME') { throw }
            $lastReason = $_.Exception.Message
        }
    }
    if (-not $verified) { throw "Published feed was not verified at $feedUrl ($lastReason)" }
}
finally {
    if (Test-Path -LiteralPath $tempRoot) { Remove-Item -LiteralPath $tempRoot -Recurse -Force -ErrorAction SilentlyContinue }
}
