$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$Root = Split-Path -Parent $PSScriptRoot
$outDir = Join-Path $Root 'installer'
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

$iconPath = Join-Path $Root 'target/icon-256.png'
if (-not (Test-Path $iconPath)) {
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $iconPath) | Out-Null
    $icoPath = Join-Path $Root 'assets/icon.ico'
    $icon = [System.Drawing.Icon]::new($icoPath, 256, 256)
    $iconBitmap = $icon.ToBitmap()
    $iconBitmap.Save($iconPath, [System.Drawing.Imaging.ImageFormat]::Png)
    $iconBitmap.Dispose()
    $icon.Dispose()
}

$sourceIcon = [System.Drawing.Image]::FromFile($iconPath)

function New-Brush([string]$hex) {
    return [System.Drawing.SolidBrush]::new([System.Drawing.ColorTranslator]::FromHtml($hex))
}

function New-LargeImage {
    param([int]$Width, [int]$Height, [double]$Scale, [string]$Path)

    $bitmap = [System.Drawing.Bitmap]::new(
        $Width, $Height, [System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
    $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $graphics.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit

    $background = [System.Drawing.Drawing2D.LinearGradientBrush]::new(
        [System.Drawing.Rectangle]::new(0, 0, $Width, $Height),
        [System.Drawing.ColorTranslator]::FromHtml('#171A21'),
        [System.Drawing.ColorTranslator]::FromHtml('#252B3A'),
        [System.Drawing.Drawing2D.LinearGradientMode]::Vertical)
    $graphics.FillRectangle($background, 0, 0, $Width, $Height)
    $background.Dispose()

    $glow = New-Brush '#232838'
    $graphics.FillEllipse(
        $glow,
        [int](24 * $Scale),
        [int](0 * $Scale),
        [int](192 * $Scale),
        [int](192 * $Scale))
    $glow.Dispose()

    $iconSize = [int](150 * $Scale)
    $graphics.DrawImage(
        $sourceIcon,
        [int]((240 * $Scale - $iconSize) / 2),
        [int](15 * $Scale),
        $iconSize,
        $iconSize)

    $titleFont = [System.Drawing.Font]::new(
        'Segoe UI', [single](26 * $Scale), [System.Drawing.FontStyle]::Bold)
    $taglineFont = [System.Drawing.Font]::new(
        'Segoe UI', [single](11 * $Scale), [System.Drawing.FontStyle]::Regular)
    $urlFont = [System.Drawing.Font]::new(
        'Segoe UI', [single](7.5 * $Scale), [System.Drawing.FontStyle]::Regular)
    $titleBrush = New-Brush '#FAF7EB'
    $mutedBrush = New-Brush '#B8BECA'
    $accentBrush = New-Brush '#FFE88C'

    function Draw-Centered([string]$Text, [System.Drawing.Font]$Font, [System.Drawing.Brush]$Brush, [double]$Y) {
        $size = $graphics.MeasureString($Text, $Font)
        $graphics.DrawString(
            $Text, $Font, $Brush,
            [single]((240 * $Scale - $size.Width) / 2),
            [single]($Y * $Scale))
    }

    Draw-Centered 'DeskPet' $titleFont $titleBrush 186
    Draw-Centered 'a quirky desktop pet' $taglineFont $mutedBrush 228
    Draw-Centered 'github.com/gaoyzelov/desk-pet' $urlFont $mutedBrush 264

    $accentPen = [System.Drawing.Pen]::new(
        [System.Drawing.ColorTranslator]::FromHtml('#FFE88C'), [single](2 * $Scale))
    $graphics.DrawLine(
        $accentPen,
        [single](70 * $Scale), [single](248 * $Scale),
        [single](170 * $Scale), [single](248 * $Scale))
    $accentPen.Dispose()

    $bitmap.Save($Path, [System.Drawing.Imaging.ImageFormat]::Bmp)

    $accentBrush.Dispose()
    $mutedBrush.Dispose()
    $titleBrush.Dispose()
    $urlFont.Dispose()
    $taglineFont.Dispose()
    $titleFont.Dispose()
    $graphics.Dispose()
    $bitmap.Dispose()
}

function New-SmallImage {
    param([int]$Width, [int]$Height, [double]$Scale, [string]$Path)

    $bitmap = [System.Drawing.Bitmap]::new(
        $Width, $Height, [System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
    $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic

    $background = New-Brush '#171A21'
    $graphics.FillRectangle($background, 0, 0, $Width, $Height)
    $background.Dispose()

    $iconSize = [int](46 * $Scale)
    $graphics.DrawImage(
        $sourceIcon,
        [int]((55 * $Scale - $iconSize) / 2),
        [int]((58 * $Scale - $iconSize) / 2),
        $iconSize,
        $iconSize)

    $bitmap.Save($Path, [System.Drawing.Imaging.ImageFormat]::Bmp)
    $graphics.Dispose()
    $bitmap.Dispose()
}

New-LargeImage -Width 240 -Height 459 -Scale 1.0 -Path (Join-Path $outDir 'wizard-large-100.bmp')
New-LargeImage -Width 480 -Height 918 -Scale 2.0 -Path (Join-Path $outDir 'wizard-large-200.bmp')
New-SmallImage -Width 55 -Height 58 -Scale 1.0 -Path (Join-Path $outDir 'wizard-small-100.bmp')
New-SmallImage -Width 110 -Height 116 -Scale 2.0 -Path (Join-Path $outDir 'wizard-small-200.bmp')

$sourceIcon.Dispose()
Write-Output 'created installer wizard images'
