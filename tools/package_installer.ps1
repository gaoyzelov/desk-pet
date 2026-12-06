$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $PSScriptRoot
Push-Location $Root
try {
    . (Join-Path $PSScriptRoot 'release_common.ps1')

    $version = Get-DeskPetVersion $Root
    $iscc = Find-Iscc

    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }

    New-DeskPetStage -Root $Root -Version $version | Out-Null

    & $iscc "/DAppVersion=$version" (Join-Path $Root 'installer/deskpet.iss')
    if ($LASTEXITCODE -ne 0) { throw 'Inno Setup compile failed' }

    $setup = Join-Path $Root "dist/DeskPet-v$version-setup-x64.exe"
    if (-not (Test-Path $setup)) { throw "missing $setup" }

    $hash = (Get-FileHash $setup -Algorithm SHA256).Hash.ToLowerInvariant()
    $checksum = "$setup.sha256"
    "$hash  $(Split-Path $setup -Leaf)" | Set-Content -Path $checksum -Encoding ascii

    Write-Output "created $setup"
    Write-Output "created $checksum"
} finally {
    Pop-Location
}
