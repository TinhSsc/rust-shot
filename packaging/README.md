# Windows MSIX packaging

Rust Shot is released as a signed x64 MSIX package and updated through Windows App Installer using two channels in `packaging/channels.json`:

- `beta`: rolling builds from `master` / `main`, feed `https://tinhssc.github.io/rust-shot/RustShot-beta.appinstaller`.
- `tag`: builds from `v*` tags, feed `https://tinhssc.github.io/rust-shot/RustShot.appinstaller`.

## Required GitHub configuration

- Secrets: `MSIX_CERT_PFX_BASE64` (base64 of the code-signing PFX) and `MSIX_CERT_PASSWORD`. The certificate subject must be `CN=TinhSsc`, matching `publisher` in `packaging/channels.json`. The workflow fails before packaging when these are missing or don't match.
- The certificate must be trusted by Windows on user machines for App Installer to accept the package.
- GitHub Pages must serve the `docs/` folder of the default branch over HTTPS at `https://tinhssc.github.io/rust-shot/`. The release workflow only updates the fixed feed files after the new release asset has been downloaded and verified anonymously, and it verifies MIME type, no redirect, and feed content after publishing.
- Windows SDK tools `makeappx.exe` and `signtool.exe` are pinned to `10.0.26100.0` in `.github/workflows/release.yml` and `packaging/*.ps1`.

## Flow

1. `next-version.ps1` computes a monotonic four-part version for the channel and rejects older or duplicate versions.
2. `build-msix.ps1` renders `AppxManifest.xml`, packs the release EXE and assets with MakeAppx, signs and verifies with SignTool, and writes a SHA256 file.
3. The unique versioned MSIX asset is uploaded to GitHub Releases. Existing feed-targeted packages are never overwritten.
4. `verify-download.ps1` downloads the public asset anonymously and verifies checksum and signature.
5. `publish-feed.ps1` generates the channel `.appinstaller`, commits it to `docs/` through the GitHub API, and waits until the fixed HTTPS feed serves the new version without redirects.
