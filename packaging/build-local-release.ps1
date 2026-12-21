[CmdletBinding()]
param(
    [string]$Root = '',
    [string]$SdkVersion = '10.0.26100.0',
    [switch]$SkipBuild
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
if ([string]::IsNullOrWhiteSpace($Root)) { $Root = Split-Path -Parent $PSScriptRoot }
Set-Location -LiteralPath $Root
$release = Join-Path $Root 'release'
$dev = Join-Path $release '.dev-signing'
New-Item -ItemType Directory -Force -Path $dev | Out-Null

$line = Select-String -Path (Join-Path $Root 'Cargo.toml') -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
if (-not $line) { throw 'Missing version in Cargo.toml' }
$cargoVersion = $line.Matches[0].Groups[1].Value
$parts = $cargoVersion.Split('.')
if ($parts.Count -ne 3) { throw "Cargo version must have three numeric parts: $cargoVersion" }
foreach ($p in $parts) { if ($p -notmatch '^[0-9]+$') { throw "Cargo version must be numeric: $cargoVersion" } }

$stateFile = Join-Path $dev 'version.txt'
$rev = 100
if (Test-Path -LiteralPath $stateFile) {
    $raw = (Get-Content -LiteralPath $stateFile -Raw -Encoding ASCII).Trim()
    $sp = $raw.Split('.')
    if ($sp.Count -eq 4 -and (($sp[0..2] -join '.') -eq $cargoVersion)) {
        $rev = [int]$sp[3] + 1
    }
}
$installed = Get-AppxPackage -Name 'TinhSsc.RustShot.Beta' -ErrorAction SilentlyContinue | Select-Object -First 1
if ($installed) {
    $iv = [version]$installed.Version
    if ("$($iv.Major).$($iv.Minor).$($iv.Build)" -eq $cargoVersion -and $iv.Revision + 1 -gt $rev) {
        $rev = $iv.Revision + 1
    }
}
if ($rev -lt 0 -or $rev -gt 65535) { throw "Package revision out of range: $rev" }
$version = "$($parts[0]).$($parts[1]).$($parts[2]).$rev"

$pfx = Join-Path $dev 'dev-cert.pfx'
$pwFile = Join-Path $dev 'dev-cert.password'
$cer = Join-Path $release 'RustShot-Dev-Cert.cer'
if (-not ((Test-Path -LiteralPath $pfx) -and (Test-Path -LiteralPath $pwFile))) {
    $passwordText = 'RustShotDev-' + ([guid]::NewGuid().ToString('N').Substring(0, 16))
    $cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject 'CN=TinhSsc' -CertStoreLocation 'Cert:\CurrentUser\My' -KeyExportPolicy Exportable -NotAfter (Get-Date).AddYears(5) -KeyAlgorithm RSA -KeyLength 2048 -HashAlgorithm SHA256
    try {
        $pwd = ConvertTo-SecureString -String $passwordText -Force -AsPlainText
        Export-PfxCertificate -Cert $cert -FilePath $pfx -Password $pwd | Out-Null
        Export-Certificate -Cert $cert -FilePath $cer -Type CERT | Out-Null
        Set-Content -LiteralPath $pwFile -Value $passwordText -NoNewline -Encoding ascii
    } finally {
        Remove-Item -LiteralPath ("Cert:\CurrentUser\My\" + $cert.Thumbprint) -Force -ErrorAction SilentlyContinue
    }
}
if (-not (Test-Path -LiteralPath $cer)) {
    $passwordText = (Get-Content -LiteralPath $pwFile -Raw -Encoding ASCII).Trim()
    $c = New-Object System.Security.Cryptography.X509Certificates.X509Certificate2($pfx, $passwordText, [System.Security.Cryptography.X509Certificates.X509KeyStorageFlags]::EphemeralKeySet)
    try {
        [IO.File]::WriteAllBytes($cer, $c.Export([System.Security.Cryptography.X509Certificates.X509ContentType]::Cert))
    } finally { $c.Dispose() }
}
$passwordText = (Get-Content -LiteralPath $pwFile -Raw -Encoding ASCII).Trim()
$b64 = [Convert]::ToBase64String([IO.File]::ReadAllBytes($pfx))

if (-not $SkipBuild) {
    Write-Output 'Building release binary...'
    & cargo build --locked --release --target-dir target/build-cache
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed ($LASTEXITCODE)" }
}
$exe = Join-Path $Root 'target\build-cache\release\rust-shot.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "Missing release binary: $exe" }

$ffmpegDir = Join-Path $Root 'packaging\ffmpeg'
& (Join-Path $PSScriptRoot 'fetch-ffmpeg.ps1') -OutDir (Join-Path $Root 'packaging')
& (Join-Path $PSScriptRoot 'build-msix.ps1') -Channel beta -Version $version -Exe $exe -FfmpegDir $ffmpegDir -OutDir $release -SdkVersion $SdkVersion -CertificateBase64 $b64 -CertificatePassword $passwordText -SkipTrustVerify
Set-Content -LiteralPath $stateFile -Value $version -NoNewline -Encoding ascii

$installer = @'
param([switch]$MachineTrust)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$cer = Join-Path $root 'RustShot-Dev-Cert.cer'
$msix = Get-ChildItem -LiteralPath $root -Filter 'rust-shot-*-beta-x64.msix' | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if (-not $msix) { throw 'No MSIX package found in release folder' }
if ($MachineTrust) {
    foreach ($store in 'Root','TrustedPeople') {
        Import-Certificate -FilePath $cer -CertStoreLocation ("Cert:\LocalMachine\" + $store) | Out-Null
    }
    Add-AppxPackage -Path $msix.FullName -ForceApplicationShutdown
    Write-Host ("Installed " + $msix.Name)
    exit 0
}
Import-Certificate -FilePath $cer -CertStoreLocation 'Cert:\CurrentUser\TrustedPeople' | Out-Null
try {
    Import-Certificate -FilePath $cer -CertStoreLocation 'Cert:\CurrentUser\Root' | Out-Null
    Write-Host 'Trusted the local development certificate (CurrentUser Root).'
} catch {
    Write-Host 'Could not add the certificate to CurrentUser Root automatically.'
    Write-Host 'Open RustShot-Dev-Cert.cer -> Install Certificate -> Current User -> Trusted Root Certification Authorities, then run this script again.'
}
try {
    Add-AppxPackage -Path $msix.FullName -ForceApplicationShutdown
} catch {
    if ($_.Exception.Message -notmatch '0x800B0109') { throw }
    Write-Host 'Windows requires this certificate to be trusted for the local machine. Approve the admin prompt to continue.'
    $p = Start-Process powershell -Verb RunAs -ArgumentList @('-NoProfile','-ExecutionPolicy','Bypass','-File',$PSCommandPath,'-MachineTrust') -Wait -PassThru
    if ($p.ExitCode -ne 0) { throw 'Installation failed. Run this script as administrator and try again.' }
    exit 0
}
Write-Host ("Installed " + $msix.Name)
'@
Set-Content -LiteralPath (Join-Path $release 'install-latest.ps1') -Value $installer -Encoding UTF8

Write-Output ("Built local version " + $version)
Write-Output ("MSIX: " + (Join-Path $release ("rust-shot-$version-beta-x64.msix")))
Write-Output ("Install: powershell -ExecutionPolicy Bypass -File """ + (Join-Path $release 'install-latest.ps1') + """")
