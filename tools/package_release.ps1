param(
    [switch]$Gpu
)

$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $PSScriptRoot
Push-Location $Root
try {
    $cargo = Get-Content (Join-Path $Root 'Cargo.toml') -Raw
    $version = [regex]::Match($cargo, '(?m)^version\s*=\s*"([^"]+)"').Groups[1].Value
    if (-not $version) { throw 'could not read package version from Cargo.toml' }

    $features = if ($Gpu) { '--features gpu' } else { '' }
    $label = if ($Gpu) { 'gpu' } else { 'cpu' }
    $exe = Join-Path $Root 'target/release/desk-pet.exe'
    $dist = Join-Path $Root 'dist'
    $stage = Join-Path $dist "desk-pet-v$version-windows-x64-$label"
    $zip = "$stage.zip"

    if ($features) {
        cargo build --release --locked --features gpu
    } else {
        cargo build --release --locked
    }
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
    if (-not (Test-Path $exe)) { throw "missing $exe" }

    Remove-Item -Recurse -Force $stage, $zip -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force -Path $stage | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $stage 'licenses') | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $stage 'assets') | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $stage 'docs') | Out-Null

    Copy-Item $exe (Join-Path $stage 'desk-pet.exe')
    Copy-Item (Join-Path $Root 'README.md') $stage
    Copy-Item (Join-Path $Root 'LICENSE') $stage
    Copy-Item (Join-Path $Root 'THIRD_PARTY_NOTICES.md') $stage
    Copy-Item (Join-Path $Root 'CHANGELOG.md') $stage
    Copy-Item (Join-Path $Root 'CONTRIBUTING.md') $stage
    Copy-Item (Join-Path $Root 'SECURITY.md') $stage
    Copy-Item (Join-Path $Root 'assets/CREDITS.md') (Join-Path $stage 'assets/CREDITS.md')
    Copy-Item (Join-Path $Root 'docs/preview.png') (Join-Path $stage 'docs/preview.png')

    Copy-Item (Join-Path $Root 'assets/fonts/OFL-SmileySans.txt') (Join-Path $stage 'licenses/OFL-SmileySans.txt')
    Copy-Item (Join-Path $Root 'assets/pets/gumbot/LICENSE.txt') (Join-Path $stage 'licenses/GumBot-CC0.txt')
    Copy-Item (Join-Path $Root 'assets/pets/mimic/LICENSE.txt') (Join-Path $stage 'licenses/Mimic-CC0.txt')
    Copy-Item (Join-Path $Root 'assets/pets/lasttick64/LICENSE.txt') (Join-Path $stage 'licenses/LastTick-LICENSE.txt')

    Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip -CompressionLevel Optimal
    Write-Output "created $zip"
} finally {
    Pop-Location
}
