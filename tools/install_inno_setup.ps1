param(
    [string]$InstallDir = (Join-Path ([System.IO.Path]::GetTempPath()) 'DeskPet-InnoSetup7')
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$version = '7.1.1'
$url = "https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-$version-x64.exe"
$expected = '8a5a6711c3766a6e5fb74f280ba0e3551e719ce94538d901fdbd1f8f9920b3f0'
$installer = Join-Path ([System.IO.Path]::GetTempPath()) "innosetup-$version-x64.exe"

if (-not (Test-Path (Join-Path $InstallDir 'ISCC.exe'))) {
    $needsDownload = $true
    if (Test-Path $installer) {
        $needsDownload = (Get-FileHash $installer -Algorithm SHA256).Hash.ToLowerInvariant() -ne $expected
    }
    if ($needsDownload) {
        for ($attempt = 1; $attempt -le 3; $attempt++) {
            try {
                Invoke-WebRequest -Uri $url -OutFile $installer
                break
            } catch {
                if ($attempt -eq 3) { throw }
                Start-Sleep -Seconds 3
            }
        }
    }

    $hash = (Get-FileHash $installer -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($hash -ne $expected) {
        throw "Inno Setup checksum mismatch: $hash"
    }

    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    $process = Start-Process -FilePath $installer `
        -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER', "/DIR=$InstallDir" `
        -Wait -PassThru
    if ($process.ExitCode -ne 0) {
        throw "Inno Setup installer failed with exit code $($process.ExitCode)"
    }
}

$iscc = Join-Path $InstallDir 'ISCC.exe'
if (-not (Test-Path $iscc)) {
    throw "ISCC.exe not found in $InstallDir"
}
Write-Output $InstallDir
