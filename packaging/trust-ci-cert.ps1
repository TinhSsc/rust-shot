function Enable-CiCertificateTrust([System.Security.Cryptography.X509Certificates.X509Certificate2]$cert) {
    if ($env:GITHUB_ACTIONS -ne 'true') { return }
    foreach ($name in @('Root', 'TrustedPeople')) {
        try {
            $store = New-Object System.Security.Cryptography.X509Certificates.X509Store($name, 'LocalMachine')
            $store.Open([System.Security.Cryptography.X509Certificates.OpenFlags]::ReadWrite)
            $found = $store.Certificates.Find([System.Security.Cryptography.X509Certificates.X509FindType]::FindByThumbprint, $cert.Thumbprint, $false)
            if ($found.Count -eq 0) { $store.Add($cert) }
            $store.Close()
        } catch { }
    }
}
