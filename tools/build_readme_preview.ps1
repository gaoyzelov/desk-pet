param(
    [string]$Root = (Split-Path -Parent $PSScriptRoot)
)

Add-Type -AssemblyName System.Drawing

# Refresh the 256px icon preview used in the header.
& (Join-Path $PSScriptRoot 'build_exe_icon.ps1') -Root $Root

$width = 1200
$height = 630
$bmp = [System.Drawing.Bitmap]::new($width, $height, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit

$bgRect = [System.Drawing.Rectangle]::new(0, 0, $width, $height)
$bgBrush = [System.Drawing.Drawing2D.LinearGradientBrush]::new(
    $bgRect,
    [System.Drawing.Color]::FromArgb(255, 23, 26, 33),
    [System.Drawing.Color]::FromArgb(255, 39, 43, 54),
    35.0
)
$g.FillRectangle($bgBrush, $bgRect)
$bgBrush.Dispose()

$titleFont = [System.Drawing.Font]::new('Segoe UI', 64, [System.Drawing.FontStyle]::Bold)
$subFont = [System.Drawing.Font]::new('Segoe UI', 23, [System.Drawing.FontStyle]::Regular)
$labelFont = [System.Drawing.Font]::new('Microsoft YaHei UI', 17, [System.Drawing.FontStyle]::Bold)
$white = [System.Drawing.SolidBrush]::new([System.Drawing.Color]::FromArgb(255, 250, 247, 235))
$muted = [System.Drawing.SolidBrush]::new([System.Drawing.Color]::FromArgb(255, 184, 190, 202))
$g.DrawString('DeskPet', $titleFont, $white, 60, 50)
$g.DrawString('A quirky Windows desktop pet.  Four characters.  Zero chill.', $subFont, $muted, 64, 145)

$icon = [System.Drawing.Image]::FromFile((Join-Path $Root 'target/icon-256.png'))
$g.DrawImage($icon, 64, 230, 190, 190)
$icon.Dispose()

$yellow = [System.Drawing.SolidBrush]::new([System.Drawing.Color]::FromArgb(255, 255, 232, 140))
$darkPen = [System.Drawing.Pen]::new([System.Drawing.Color]::FromArgb(255, 28, 28, 30), 4)
$cardX = 280
$cardY = 250
$cardSize = 150
$cardGap = 30
$cards = @(
    @{ Name = 'Mint Dango'; Sheet = 'assets/pets/mintdango/sprites.png'; Row = 0; CellW = 144; CellH = 144; CropX = 12; CropY = 12; CropW = 120; CropH = 124 },
    @{ Name = 'Gum Bot'; Sheet = 'assets/pets/gumbot/sprites.png'; Row = 0; CellW = 32; CellH = 32; CropX = 7; CropY = 13; CropW = 18; CropH = 19 },
    @{ Name = 'Mimic'; Sheet = 'assets/pets/mimic/sprites.png'; Row = 4; CellW = 96; CellH = 64; CropX = 28; CropY = 14; CropW = 48; CropH = 40 },
    @{ Name = 'Last Tick'; Sheet = 'assets/pets/lasttick64/sprites.png'; Row = 4; CellW = 64; CellH = 64; CropX = 10; CropY = 10; CropW = 44; CropH = 44 }
)

$index = 0
foreach ($card in $cards) {
    $x = $cardX + $index * ($cardSize + $cardGap)
    $g.FillEllipse($yellow, $x, $cardY, $cardSize, $cardSize)
    $g.DrawEllipse($darkPen, $x, $cardY, $cardSize, $cardSize)

    $sheet = [System.Drawing.Bitmap]::FromFile((Join-Path $Root $card.Sheet))
    $cellW = [int]$card.CellW
    $cellH = [int]$card.CellH
    $src = [System.Drawing.Rectangle]::new(
        [int]$card.CropX,
        [int]$card.Row * $cellH + [int]$card.CropY,
        [int]$card.CropW,
        [int]$card.CropH
    )
    $frame = $sheet.Clone($src, $sheet.PixelFormat)
    $max = 138.0
    $scale = [Math]::Min($max / [int]$card.CropW, $max / [int]$card.CropH)
    $drawW = [int]([int]$card.CropW * $scale)
    $drawH = [int]([int]$card.CropH * $scale)
    $destX = $x + [int](($cardSize - $drawW) / 2)
    $destY = $cardY + [int](($cardSize - $drawH) / 2)
    $g.DrawImage($frame, $destX, $destY, $drawW, $drawH)
    $frame.Dispose()
    $sheet.Dispose()

    $label = $card.Name
    $size = $g.MeasureString($label, $labelFont)
    $g.DrawString($label, $labelFont, $white, $x + ($cardSize - $size.Width) / 2, $cardY + $cardSize + 18)
    $index++
}

$g.DrawString('github.com/gaoyzelov/desk-pet', $subFont, $muted, 64, 555)
$g.Dispose()
$bmp.Save((Join-Path $Root 'docs/preview.png'), [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
