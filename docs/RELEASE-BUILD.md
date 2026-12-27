# Build Tasker 2.0.0 and publish the Windows installer

The expected release asset is `Tasker-2.0.0-Setup-x64.exe`, plus a `.sha256` checksum. This source package does not contain a compiled EXE. The Rust and NSIS build cannot run in the current Linux environment.

## GitHub Actions

After committing the new source to `main`, push the matching tag:

```sh
git tag -a v2.0.0 -m "Tasker 2.0.0"
git push origin v2.0.0
```

The `Tasker Windows release` workflow runs UI tests and Windows Rust tests/build, compiles the NSIS installer and creates a **draft** release with the installer and checksum only if all jobs succeed. No release is created on build failure. GitHub Actions and write permission for the release job must be enabled. Check the Actions logs for errors; verify installation, launch, upgrade/migration, window resizing, and uninstall on Windows 10/11 before publishing the draft. There is no code signing certificate in this package. If a draft already exists, the release job fails rather than overwriting assets.

## Build locally on Windows

Install Rust stable with the MSVC toolchain, Visual Studio C++ Build Tools, and NSIS, then run in PowerShell from the project root:

```powershell
rustup target add x86_64-pc-windows-msvc
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-release.ps1
```

The script tests and compiles the application and packages the installer and its SHA-256 into `dist/`. The retained original Cargo.lock will be refreshed on the first successful Cargo build; commit the refreshed lockfile before using `--locked` on subsequent builds. The installer checks for an existing WebView2 Evergreen Runtime; it does not bundle or download the runtime.
