$ErrorActionPreference = 'Stop'

function Get-DeskPetVersion {
    param([Parameter(Mandatory = $true)][string]$Root)
    $cargo = Get-Content (Join-Path $Root 'Cargo.toml') -Raw
    $match = [regex]::Match($cargo, '(?m)^version\s*=\s*"([^"]+)"')
    if (-not $match.Success) { throw 'could not read package version from Cargo.toml' }
    return $match.Groups[1].Value
}

function New-DeskPetStage {
    param(
        [Parameter(Mandatory = $true)][string]$Root,
        [Parameter(Mandatory = $true)][string]$Version
    )

    $exe = Join-Path $Root 'target/release/DeskPet.exe'
    if (-not (Test-Path $exe)) { throw "missing $exe" }

    $stage = Join-Path $Root "dist/DeskPet-v$Version-stage"
    Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force -Path $stage | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $stage 'licenses') | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $stage 'assets') | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $stage 'docs') | Out-Null

    Copy-Item $exe (Join-Path $stage 'DeskPet.exe')
    foreach ($doc in @('README.md', 'LICENSE', 'THIRD_PARTY_NOTICES.md', 'CHANGELOG.md', 'CONTRIBUTING.md', 'SECURITY.md')) {
        Copy-Item (Join-Path $Root $doc) $stage
    }
    Copy-Item (Join-Path $Root 'assets/CREDITS.md') (Join-Path $stage 'assets/CREDITS.md')
    Copy-Item (Join-Path $Root 'docs/preview.png') (Join-Path $stage 'docs/preview.png')

    Copy-Item (Join-Path $Root 'assets/fonts/OFL-SmileySans.txt') (Join-Path $stage 'licenses/OFL-SmileySans.txt')
    Copy-Item (Join-Path $Root 'assets/pets/gumbot/LICENSE.txt') (Join-Path $stage 'licenses/GumBot-CC0.txt')
    Copy-Item (Join-Path $Root 'assets/pets/mimic/LICENSE.txt') (Join-Path $stage 'licenses/Mimic-CC0.txt')
    Copy-Item (Join-Path $Root 'assets/pets/lasttick64/LICENSE.txt') (Join-Path $stage 'licenses/LastTick-LICENSE.txt')
    Copy-Item (Join-Path $Root 'assets/pets/mintdango/LICENSE.txt') (Join-Path $stage 'licenses/MintDango-LICENSE.txt')

    return $stage
}

function Find-Iscc {
    $candidates = @()
    if ($env:INNO_SETUP) {
        $candidates += (Join-Path $env:INNO_SETUP 'ISCC.exe')
        $candidates += $env:INNO_SETUP
    }
    $candidates += @(
        'D:\software\InnoSetup\ISCC.exe',
        (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 7\ISCC.exe'),
        (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
        'C:\Program Files\Inno Setup 7\ISCC.exe',
        'C:\Program Files (x86)\Inno Setup 7\ISCC.exe',
        'C:\Program Files\Inno Setup 6\ISCC.exe',
        'C:\Program Files (x86)\Inno Setup 6\ISCC.exe'
    )
    foreach ($candidate in $candidates) {
        if ($candidate -and (Test-Path $candidate)) { return $candidate }
    }
    $command = Get-Command iscc.exe -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    throw 'Inno Setup compiler (ISCC.exe) not found; install Inno Setup or set INNO_SETUP'
}
