# Windows MSIX packaging

Rust Shot is released as a signed x64 MSIX package and updated through Windows App Installer using two channels in `packaging/channels.json`:

- `beta`: rolling builds from `master` / `main` (also manual dispatch), feed `https://tinhssc.github.io/rust-shot/RustShot-beta.appinstaller`.
- `tag`: builds from `v*` tags, feed `https://tinhssc.github.io/rust-shot/RustShot.appinstaller`.

The Release workflow runs automatically on pushes to `master`/`main` and tags `v*`, and can also be dispatched manually. Regular verification and the Windows release EXE artifact are handled by the separate `CI` workflow.

## Required GitHub configuration

- Secrets: `MSIX_CERT_PFX_BASE64` (base64 of the code-signing PFX) and `MSIX_CERT_PASSWORD`. The certificate subject must be `CN=TinhSsc`, matching `publisher` in `packaging/channels.json`. The workflow fails before packaging when these are missing or don't match.
- The certificate must be trusted by Windows on user machines for App Installer to accept the package.
- GitHub Pages must serve the `docs/` folder of the default branch over HTTPS at `https://tinhssc.github.io/rust-shot/`. The release workflow only updates the fixed feed files after the new release asset has been downloaded and verified anonymously, and it verifies MIME type, no redirect, and feed content after publishing.
- Windows SDK tools `makeappx.exe` and `signtool.exe` are pinned to `10.0.26100.0` in `.github/workflows/release.yml` and `packaging/*.ps1`.

## Flow

1. `next-version.ps1` computes a monotonic four-part version for the channel and rejects older or duplicate versions. Beta builds use a single revision shared by MSIX, Velopack and the release tag: the revision is the largest of the previous MSIX revision + 1, the previous Velopack beta revision + 1, and the GitHub run number. With `package_version = X.Y.Z.R`, MSIX is `X.Y.Z.R`, Velopack is `X.Y.Z-beta.R`, the release tag is `beta-X.Y.Z.R`, and the app build id is `beta-R-<sha>` so every distribution reports the same version number.
2. `build-msix.ps1` renders `AppxManifest.xml`, packs the release EXE and assets with MakeAppx, signs and verifies with SignTool, and writes a SHA256 file.
3. The unique versioned MSIX asset is uploaded to GitHub Releases. Existing feed-targeted packages are never overwritten.
4. `verify-download.ps1` downloads the public asset anonymously and verifies checksum and signature.
5. `publish-feed.ps1` generates the channel `.appinstaller` and commits it to `docs/` through the GitHub API. The release calls it with `-NoVerify`, deploys `docs/` to GitHub Pages, then `verify-feeds.ps1` checks that every published feed matches the committed file.

## Standalone EXE builds (Velopack)

In addition to the MSIX package, the release workflow builds standalone Windows x64 EXE artifacts with Velopack CLI 1.2.161:

- `rust-shot-win-Setup.exe`: per-user installer built by Velopack (unsigned in CI unless signing is configured).
- `rust-shot-win-Portable.zip`: portable ZIP containing `rust-shot.exe`.
- `RELEASES`, `releases.win.json`, `assets.win.json`, and `*-full.nupkg`: Velopack release metadata used for Setup updates.

The EXE artifacts are packed from `target/build-cache/release/rust-shot.exe` with `--runtime win-x64` and uploaded to the same rolling beta release as the MSIX. The portable ZIP is checked to contain `rust-shot.exe` before upload. The release workflow installs `vpk` with `dotnet tool install -g vpk --version 1.2.161`.

`publish-velopack-feed.ps1` copies the generated Velopack feed into `docs/velopack/beta/releases.win.json` or `docs/velopack/stable/releases.win.json` and adds absolute GitHub download URLs; the release calls it with `-NoVerify`, and the shared Pages deploy plus `verify-feeds.ps1` performs the verification. Setup uses the official Velopack updater with this feed. Portable builds compare the current version with the same feed and open the download link without applying files. Packaging installs keep their native Windows/Velopack install, uninstall and update UI; the app only opens its shared **Update** panel once after a version upgrade. The panel's **Uninstall** button opens Windows uninstall settings instead of replacing the native uninstaller.

`build.rs` embeds `packaging/Assets/app.ico` into `rust-shot.exe`, and `vpk pack --icon` applies the same icon to `Setup.exe` and `Update.exe`. Windows Explorer still shows the generic archive icon for the `.zip` file itself; the `rust-shot.exe` inside it carries the logo.

## Windows identity

- `build.rs` writes FileDescription `Rust Shot`, ProductName `Rust Shot`, OriginalFilename `rust-shot.exe`, plus FileVersion/ProductVersion from the Cargo package version.
- The window title is `Rust Shot`; the process name stays `rust-shot.exe`.
- Portable builds set the explicit AppUserModelID `TinhSsc.RustShot` (`src/platform/identity.rs`). MSIX builds keep the package identity from the manifest.
- Single-instance lookup verifies the live PID, the executable name and the `RustShot.Instance` window property; it no longer depends on a hardcoded window title or class.
