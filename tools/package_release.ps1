$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $PSScriptRoot
Push-Location $Root
try {
    . (Join-Path $PSScriptRoot 'release_common.ps1')

    $version = Get-DeskPetVersion $Root

    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }

    $stage = New-DeskPetStage -Root $Root -Version $version
    $zip = Join-Path $Root "dist/DeskPet-v$version-portable-x64.zip"
    Remove-Item -Force $zip -ErrorAction SilentlyContinue
    Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip -CompressionLevel Optimal
    Write-Output "created $zip"
} finally {
    Pop-Location
}
