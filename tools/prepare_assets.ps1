param(
    [string]$Root = (Split-Path -Parent $PSScriptRoot)
)

Add-Type -AssemblyName System.Drawing

function New-ArgbBitmap([int]$w, [int]$h) {
    return [System.Drawing.Bitmap]::new($w, $h, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
}

function New-Canvas([int]$w, [int]$h) {
    $bitmap = New-ArgbBitmap $w $h
    $g = [System.Drawing.Graphics]::FromImage($bitmap)
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::Half
    $g.CompositingMode = [System.Drawing.Drawing2D.CompositingMode]::SourceOver
    $g.Clear([System.Drawing.Color]::Transparent)
    return @($bitmap, $g)
}

# Gum Bot: remove the flat magenta background, drop the text/color-variant rows,
# and append horizontally mirrored copies for left-facing animations.
$gumSource = Join-Path $Root 'assets/pets/gumbot/source.png'
$gumOut = Join-Path $Root 'assets/pets/gumbot/sprites.png'
$gum = [System.Drawing.Bitmap]::FromFile($gumSource)
$bg = $gum.GetPixel(0, 0)
$gumCells = 6
$gumCell = 32
$gumPair = New-Canvas ($gumCells * $gumCell) ($gumCells * $gumCell)
$gumSheet = $gumPair[0]
$gumGraphics = $gumPair[1]
$frameCounts = @(6, 6, 4)

for ($row = 0; $row -lt 3; $row++) {
    $frames = $frameCounts[$row]
    for ($col = 0; $col -lt $frames; $col++) {
        $tile = New-ArgbBitmap $gumCell $gumCell
        for ($y = 0; $y -lt $gumCell; $y++) {
            for ($x = 0; $x -lt $gumCell; $x++) {
                $c = $gum.GetPixel(($col + 1) * $gumCell + $x, ($row + 1) * $gumCell + $y)
                if ($c.R -eq $bg.R -and $c.G -eq $bg.G -and $c.B -eq $bg.B) {
                    $tile.SetPixel($x, $y, [System.Drawing.Color]::Transparent)
                } else {
                    $tile.SetPixel($x, $y, [System.Drawing.Color]::FromArgb(255, $c.R, $c.G, $c.B))
                }
            }
        }
        $gumGraphics.DrawImageUnscaled($tile, $col * $gumCell, $row * $gumCell)
        $mirror = $tile.Clone()
        $mirror.RotateFlip([System.Drawing.RotateFlipType]::RotateNoneFlipX)
        $gumGraphics.DrawImageUnscaled($mirror, $col * $gumCell, ($row + 3) * $gumCell)
        $mirror.Dispose()
        $tile.Dispose()
    }
}
$gumGraphics.Dispose()
$gumSheet.Save($gumOut, [System.Drawing.Imaging.ImageFormat]::Png)
$gumSheet.Dispose()
$gum.Dispose()

# Mimic: each source file is a horizontal strip of 146x146 frames.
# Scale to 73x73 and pack 10 animation rows plus 4 mirrored rows.
$mimicSource = Join-Path $Root 'assets/pets/mimic/source'
$mimicOut = Join-Path $Root 'assets/pets/mimic/sprites.png'
$animations = @(
    @('Idle_closed', 1),
    @('opening', 6),
    @('idle_open', 1),
    @('transform', 7),
    @('idle_transformed', 9),
    @('walk', 6),
    @('attack_1', 14),
    @('attack_2', 13),
    @('hurt', 3),
    @('death', 6)
)
$sourceCell = 146
$targetSize = 146
$columns = 14
$rows = 14
$mimicPair = New-Canvas ($columns * $targetSize) ($rows * $targetSize)
$mimicSheet = $mimicPair[0]
$mimicGraphics = $mimicPair[1]

for ($row = 0; $row -lt $animations.Count; $row++) {
    $name = $animations[$row][0]
    $count = $animations[$row][1]
    $strip = [System.Drawing.Bitmap]::FromFile((Join-Path $mimicSource "$name.png"))
    for ($col = 0; $col -lt $count; $col++) {
        $src = [System.Drawing.Rectangle]::new($col * $sourceCell, 0, $sourceCell, $sourceCell)
        $dst = [System.Drawing.Rectangle]::new($col * $targetSize, $row * $targetSize, $targetSize, $targetSize)
        $mimicGraphics.DrawImage($strip, $dst, $src, [System.Drawing.GraphicsUnit]::Pixel)
    }
    $strip.Dispose()
}

# Mirrored rows: walk, transform, attack_1, attack_2.
$mirrorRows = @(5, 3, 6, 7)
for ($i = 0; $i -lt $mirrorRows.Count; $i++) {
    $sourceRow = $mirrorRows[$i]
    $destRow = 10 + $i
    for ($col = 0; $col -lt $columns; $col++) {
        $rect = [System.Drawing.Rectangle]::new($col * $targetSize, $sourceRow * $targetSize, $targetSize, $targetSize)
        $tile = $mimicSheet.Clone($rect, $mimicSheet.PixelFormat)
        $tile.RotateFlip([System.Drawing.RotateFlipType]::RotateNoneFlipX)
        $mimicGraphics.DrawImageUnscaled($tile, $col * $targetSize, $destRow * $targetSize)
        $tile.Dispose()
    }
}
$mimicGraphics.Dispose()
$mimicSheet.Save($mimicOut, [System.Drawing.Imaging.ImageFormat]::Png)
$mimicSheet.Dispose()
