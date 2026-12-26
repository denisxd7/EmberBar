# Builds release binaries and produces dist\EmberBar-<version>-x64.zip and,
# when Inno Setup 6 is installed, dist\EmberBar-<version>-x64-setup.exe
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Push-Location $root
# Keep this PC's folder names, and so the user name, out of the binaries.
$env:RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~ --remap-path-prefix=$root=. -Clink-arg=/PDBALTPATH:%_PDB%"
cargo build --release
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$stage = Join-Path $root "dist\EmberBar-$version"
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item target\release\emberbar.exe, target\release\emberbar-indexer.exe, target\release\emberbar-bench.exe, `
          README.md, LICENSE $stage
$zip = Join-Path $root "dist\EmberBar-$version-x64.zip"
Remove-Item $zip -ErrorAction SilentlyContinue
Compress-Archive -Path "$stage\*" -DestinationPath $zip
Write-Host "Wrote $zip"
$iscc = @("$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe") |
    Where-Object { Test-Path $_ } | Select-Object -First 1
if ($iscc) {
    & $iscc /Q "/DAppVersion=$version" "/DFileVersion=$($version -replace '-[a-z]+', '')" packaging\emberbar.iss
    if ($LASTEXITCODE -ne 0) { throw "ISCC failed ($LASTEXITCODE)" }
    Write-Host "Wrote dist\EmberBar-$version-x64-setup.exe"
} else {
    Write-Host 'Inno Setup 6 not found; skipped the installer.'
}
Pop-Location
