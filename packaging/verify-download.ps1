[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][string]$Url,
    [Parameter(Mandatory=$true)][string]$Sha256,
    [Parameter(Mandatory=$true)][string]$Publisher,
    [string]$ExpectedThumbprint = '',
    [string]$CertificateBase64 = '',
    [string]$CertificatePassword = '',
    [string]$SdkVersion = '10.0.26100.0'
)
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
. (Join-Path $PSScriptRoot 'trust-ci-cert.ps1')
if (-not $CertificateBase64) { $CertificateBase64 = $env:MSIX_CERT_PFX_BASE64 }
if (-not $CertificatePassword) { $CertificatePassword = $env:MSIX_CERT_PASSWORD }
if (-not $Url.StartsWith('https://')) { throw "Release asset URL must be HTTPS: $Url" }
if ([string]::IsNullOrWhiteSpace($CertificateBase64) -or [string]::IsNullOrWhiteSpace($CertificatePassword)) {
    throw 'Missing MSIX signing certificate secrets'
}
$root = Split-Path -Parent $PSScriptRoot
$signtool = Join-Path ${env:ProgramFiles(x86)} "Windows Kits\10\bin\$SdkVersion\x64\signtool.exe"
if (-not (Test-Path -LiteralPath $signtool)) { throw "Missing pinned Windows SDK SignTool: $signtool" }
$tempRoot = Join-Path ([IO.Path]::GetTempPath()) ("rust-shot-verify-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $tempRoot | Out-Null
$package = Join-Path $tempRoot 'download.msix'
$pfxPath = Join-Path $tempRoot 'signing.pfx'
$cert = $null
try {
    $downloaded = $false
    for ($attempt = 1; $attempt -le 6; $attempt++) {
        try {
            $response = Invoke-WebRequest -UseBasicParsing -Uri $Url -OutFile $package -PassThru -MaximumRedirection 5
            if ([int]$response.StatusCode -ne 200) { throw "HTTP status $($response.StatusCode)" }
            $downloaded = $true
            break
        } catch {
            if ($attempt -eq 6) { throw "Could not download release asset anonymously: $($_.Exception.Message)" }
            Start-Sleep -Seconds 5
        }
    }
    if (-not $downloaded) { throw 'Release asset download failed' }
    $actual = (Get-FileHash -LiteralPath $package -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $Sha256.ToLowerInvariant()) { throw "Downloaded asset SHA256 mismatch: $actual" }
    [IO.File]::WriteAllBytes($pfxPath, [Convert]::FromBase64String($CertificateBase64))
    $flags = [System.Security.Cryptography.X509Certificates.X509KeyStorageFlags]::EphemeralKeySet
    $cert = New-Object System.Security.Cryptography.X509Certificates.X509Certificate2($pfxPath, $CertificatePassword, $flags)
    if ([string]$cert.Subject -ne $Publisher) { throw "Certificate subject '$($cert.Subject)' does not match publisher '$Publisher'" }
    if ($ExpectedThumbprint -and $cert.Thumbprint.ToLowerInvariant() -ne $ExpectedThumbprint.ToLowerInvariant()) {
        throw "Certificate thumbprint mismatch: $($cert.Thumbprint)"
    }
    Enable-CiCertificateTrust $cert
    & $signtool verify /pa /v $package
    if ($LASTEXITCODE -ne 0) { throw "Downloaded MSIX signature verification failed ($LASTEXITCODE); the signing certificate chain must be trusted" }
    Write-Output "Verified $actual $($cert.Subject)"
}
finally {
    if ($cert) { $cert.Dispose() }
    if (Test-Path -LiteralPath $tempRoot) { Remove-Item -LiteralPath $tempRoot -Recurse -Force -ErrorAction SilentlyContinue }
}
