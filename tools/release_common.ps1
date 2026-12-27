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

    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $Root 'target' }
    $exe = Join-Path $target 'release/DeskPet.exe'
    if (-not (Test-Path $exe)) { throw "missing $exe" }
    if ((Get-Item -LiteralPath $exe).VersionInfo.ProductVersion -ne $Version) {
        throw "DeskPet.exe version does not match $Version"
    }

    if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "invalid package version" }
    $stage = Join-Path $Root "dist/DeskPet-v$Version-stage"
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $stage | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $stage 'licenses') | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $stage 'assets') | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $stage 'docs') | Out-Null

    Copy-Item (Join-Path $Root 'assets/tray.png') (Join-Path $stage 'assets/tray.png')
    Copy-Item $exe (Join-Path $stage 'DeskPet.exe')
    foreach ($doc in @('README.md', 'LICENSE', 'THIRD_PARTY_NOTICES.md', 'CHANGELOG.md', 'CONTRIBUTING.md', 'SECURITY.md')) {
        Copy-Item (Join-Path $Root $doc) $stage
    }
    Copy-Item (Join-Path $Root 'assets/CREDITS.md') (Join-Path $stage 'assets/CREDITS.md')
    Copy-Item (Join-Path $Root 'docs/preview.png') (Join-Path $stage 'docs/preview.png')
    Copy-Item (Join-Path $Root 'docs/motion.gif') (Join-Path $stage 'docs/motion.gif')
    Copy-Item (Join-Path $Root 'docs/touch.gif') (Join-Path $stage 'docs/touch.gif')
    Copy-Item (Join-Path $Root 'docs/bubbles.png') (Join-Path $stage 'docs/bubbles.png')
    Copy-Item (Join-Path $Root 'docs/update-plan.md') (Join-Path $stage 'docs/update-plan.md')

    Copy-Item (Join-Path $Root 'assets/fonts/OFL-SmileySans.txt') (Join-Path $stage 'licenses/OFL-SmileySans.txt')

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
