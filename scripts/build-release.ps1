[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    if (-not [Environment]::Is64BitOperatingSystem) { throw 'Build on 64-bit Windows.' }
    $manifest = Get-Content Cargo.toml -Raw
    if ($manifest -notmatch '(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"\s*$') { throw 'Missing semantic package version.' }
    $version = $Matches[1]
    if ($env:GITHUB_REF_TYPE -eq 'tag' -and $env:GITHUB_REF_NAME -ne "v$version") { throw 'Release tag must match Cargo.toml version.' }
    $nsis = Get-Command makensis.exe -ErrorAction SilentlyContinue
    $nsisPath = if ($nsis) { $nsis.Source } else { Join-Path ${env:ProgramFiles(x86)} 'NSIS\makensis.exe' }
    if (-not (Test-Path -LiteralPath $nsisPath)) { throw 'NSIS not found. Install NSIS (https://nsis.sourceforge.io/Download) first.' }
    $target = 'x86_64-pc-windows-msvc'
    & cargo test --target $target
    if ($LASTEXITCODE -ne 0) { throw 'Rust tests failed.' }
    & cargo build --release --target $target
    if ($LASTEXITCODE -ne 0) { throw 'Rust release build failed.' }
    $exe = Join-Path $root "target\$target\release\tasker.exe"
    if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw 'Compiled application was not produced.' }
    $asset = "Tasker-$version-Setup-x64.exe"
    Push-Location installer
    try {
        if (Test-Path -LiteralPath $asset) { Remove-Item -LiteralPath $asset -Force }
        & $nsisPath "/DAPP_VERSION=$version" "/DTASKER_EXE=$exe" tasker.nsi
        if ($LASTEXITCODE -ne 0) { throw 'NSIS compilation failed.' }
        if (-not (Test-Path -LiteralPath $asset -PathType Leaf)) { throw 'Installer was not produced.' }
        $dist = Join-Path $root 'dist'
        New-Item -ItemType Directory -Force -Path $dist | Out-Null
        Copy-Item -LiteralPath $asset -Destination (Join-Path $dist $asset) -Force
    } finally { Pop-Location }
    $installer = Join-Path $dist $asset
    $hash = (Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $asset" | Set-Content -LiteralPath "$installer.sha256" -Encoding ascii
    Write-Host "Built: $installer"
    Write-Host "SHA256: $hash"
} finally { Pop-Location }
