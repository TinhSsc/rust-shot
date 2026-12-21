[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][ValidateSet('beta','tag')][string]$Channel,
    [Parameter(Mandatory=$true)][string]$Version,
    [string]$Exe = 'target/build-cache/release/rust-shot.exe',
    [string]$FfmpegDir = 'packaging/ffmpeg',
    [string]$OutDir = 'target/ci-dist',
    [string]$SdkVersion = '10.0.26100.0',
    [string]$CertificateBase64 = $env:MSIX_CERT_PFX_BASE64,
    [string]$CertificatePassword = $env:MSIX_CERT_PASSWORD,
    [string]$TimestampUrl = 'http://timestamp.digicert.com',
    [switch]$SkipTrustVerify
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
. (Join-Path $PSScriptRoot 'trust-ci-cert.ps1')
$root = Split-Path -Parent $PSScriptRoot
$channels = Get-Content -LiteralPath (Join-Path $root 'packaging\channels.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$def = $channels.PSObject.Properties[$Channel].Value
if (-not $def) { throw "Unknown channel: $Channel" }
if ($Version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$') { throw "Version must have four numeric parts: $Version" }
foreach ($part in $Version.Split('.')) { if ([int]$part -gt 65535) { throw "Version part out of range: $Version" } }
if ([string]::IsNullOrWhiteSpace($CertificateBase64) -or [string]::IsNullOrWhiteSpace($CertificatePassword)) {
    throw 'Missing MSIX signing certificate secrets MSIX_CERT_PFX_BASE64 / MSIX_CERT_PASSWORD'
}
$exePath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Exe)
if (-not (Test-Path -LiteralPath $exePath -PathType Leaf)) { throw "Missing release binary: $exePath" }
$sdkRoot = Join-Path ${env:ProgramFiles(x86)} "Windows Kits\10\bin\$SdkVersion\x64"
$makeappx = Join-Path $sdkRoot 'makeappx.exe'
$signtool = Join-Path $sdkRoot 'signtool.exe'
if (-not (Test-Path -LiteralPath $makeappx)) { throw "Missing pinned Windows SDK MakeAppx: $makeappx" }
if (-not (Test-Path -LiteralPath $signtool)) { throw "Missing pinned Windows SDK SignTool: $signtool" }
$outAbs = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutDir)
New-Item -ItemType Directory -Force -Path $outAbs | Out-Null
$tempRoot = Join-Path ([IO.Path]::GetTempPath()) ("rust-shot-msix-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $tempRoot | Out-Null
$pfxPath = Join-Path $tempRoot 'signing.pfx'
$cert = $null
try {
    [IO.File]::WriteAllBytes($pfxPath, [Convert]::FromBase64String($CertificateBase64))
    $flags = [System.Security.Cryptography.X509Certificates.X509KeyStorageFlags]::EphemeralKeySet
    $cert = New-Object System.Security.Cryptography.X509Certificates.X509Certificate2($pfxPath, $CertificatePassword, $flags)
    if (-not $cert.HasPrivateKey) { throw 'Signing certificate has no private key' }
    if ([string]$cert.Subject -ne [string]$def.publisher) {
        throw "Signing certificate subject '$($cert.Subject)' does not match publisher '$($def.publisher)'"
    }
    $staging = Join-Path $tempRoot 'stage'
    New-Item -ItemType Directory -Force -Path $staging | Out-Null
    Copy-Item -LiteralPath $exePath -Destination (Join-Path $staging 'rust-shot.exe') -Force
    Copy-Item -LiteralPath (Join-Path $root 'packaging\Assets') -Destination (Join-Path $staging 'Assets') -Recurse -Force
    $ffmpegAbs = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($FfmpegDir)
    foreach ($need in 'ffmpeg.exe', 'ffprobe.exe', 'LICENSE.txt', 'README.txt', 'SOURCE.txt') {
        $file = Join-Path $ffmpegAbs $need
        if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { throw "Missing bundled FFmpeg file: $file" }
    }
    Copy-Item -LiteralPath $ffmpegAbs -Destination (Join-Path $staging 'ffmpeg') -Recurse -Force
    $manifest = Get-Content -LiteralPath (Join-Path $root 'packaging\AppxManifest.xml') -Raw -Encoding UTF8
    $escape = [System.Security.SecurityElement]
    $map = [ordered]@{
        '{{PACKAGE_NAME}}' = [string]$def.package_name
        '{{PUBLISHER}}' = [string]$def.publisher
        '{{VERSION}}' = $Version
        '{{ARCH}}' = [string]$def.architecture
        '{{DISPLAY_NAME}}' = [string]$def.display_name
        '{{PUBLISHER_DISPLAY_NAME}}' = [string]$def.publisher_display_name
        '{{STARTUP_TASK}}' = [string]$def.startup_task
    }
    foreach ($key in $map.Keys) { $manifest = $manifest.Replace($key, $escape::Escape([string]$map[$key])) }
    if ($manifest.Contains('{{')) { throw 'Unreplaced AppxManifest token' }
    $null = [xml]$manifest
    $utf8 = New-Object System.Text.UTF8Encoding($false)
    [IO.File]::WriteAllText((Join-Path $staging 'AppxManifest.xml'), $manifest, $utf8)
    $assetName = "rust-shot-$Version-$Channel-x64.msix"
    $msixPath = Join-Path $outAbs $assetName
    if (Test-Path -LiteralPath $msixPath) { Remove-Item -LiteralPath $msixPath -Force }
    & $makeappx pack /d $staging /p $msixPath /o
    if ($LASTEXITCODE -ne 0) { throw "MakeAppx failed ($LASTEXITCODE)" }
    $signArgs = @('sign', '/fd', 'SHA256', '/tr', $TimestampUrl, '/td', 'SHA256', '/f', $pfxPath)
    if (-not [string]::IsNullOrEmpty($CertificatePassword)) { $signArgs += @('/p', $CertificatePassword) }
    $signArgs += $msixPath
    & $signtool @signArgs
    if ($LASTEXITCODE -ne 0) { throw "SignTool sign failed ($LASTEXITCODE)" }
    if ($SkipTrustVerify) {
        Write-Output 'Local development package: skipped trust-chain verification'
    } else {
        Enable-CiCertificateTrust $cert
        & $signtool verify /pa /v $msixPath
        if ($LASTEXITCODE -ne 0) { throw "SignTool verify failed ($LASTEXITCODE); the signing certificate chain must be trusted on the build machine" }
    }
    $hash = (Get-FileHash -LiteralPath $msixPath -Algorithm SHA256).Hash.ToLowerInvariant()
    $shaPath = "$msixPath.sha256"
    "$hash  $assetName" | Set-Content -LiteralPath $shaPath -Encoding ascii
    $result = [ordered]@{
        msix_path = $msixPath
        msix_name = $assetName
        sha256 = $hash
        thumbprint = $cert.Thumbprint.ToLowerInvariant()
    }
    if ($env:GITHUB_OUTPUT) {
        foreach ($key in $result.Keys) { "$key=$($result[$key])" | Out-File -FilePath $env:GITHUB_OUTPUT -Append -Encoding utf8 }
    }
    Write-Output "MSIX=$msixPath"
    Write-Output "SHA256=$hash"
}
finally {
    if ($cert) { $cert.Dispose() }
    if (Test-Path -LiteralPath $tempRoot) { Remove-Item -LiteralPath $tempRoot -Recurse -Force -ErrorAction SilentlyContinue }
}
