# Build the animation atlas, project preview and Windows icon from the project artwork.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$root = Split-Path $PSScriptRoot -Parent
$source = [Drawing.Bitmap]::FromFile((Join-Path $root 'assets/poses.png'))
$cell = 144
$atlas = [Drawing.Bitmap]::new(8 * $cell, 29 * $cell)
$g = [Drawing.Graphics]::FromImage($atlas)
$g.InterpolationMode = 'HighQualityBicubic'
$g.PixelOffsetMode = 'Half'

# The source has uneven gutters. Each rectangle includes the full silhouette.
$tiles = @(
    @(12, 22, 344, 317), @(378, 22, 337, 317),
    @(723, 22, 347, 317), @(1087, 22, 360, 317),
    @(10, 416, 340, 268), @(367, 380, 348, 308),
    @(750, 372, 269, 342), @(1071, 424, 371, 284),
    @(1, 740, 355, 324), @(376, 741, 340, 323),
    @(739, 740, 330, 324), @(1080, 774, 368, 290)
)

function Add-Frame([int]$pose, [int]$height, [int]$lift = 0) {
    $tile = $tiles[$pose]
    $width = [int]($tile[2] * $height / $tile[3])
    $x = $script:column * $cell + [int](($cell - $width) / 2)
    $y = ($script:row + 1) * $cell - $height - $lift
    $dst = [Drawing.Rectangle]::new($x, $y, $width, $height)
    $g.DrawImage($source, $dst, $tile[0], $tile[1], $tile[2], $tile[3], [Drawing.GraphicsUnit]::Pixel)
    $script:column++
}

function Add-Sequence([int]$index, [array]$frames, [switch]$Mirror) {
    $script:row = $index
    $script:column = 0
    foreach ($frame in $frames) { Add-Frame @frame }
    if ($Mirror) {
        $strip = $atlas.Clone([Drawing.Rectangle]::new(0, ($index * $cell), ($frames.Count * $cell), $cell), $atlas.PixelFormat)
        $strip.RotateFlip('RotateNoneFlipX')
        $g.DrawImageUnscaled($strip, 0, (($index + 1) * $cell))
        $strip.Dispose()
    }
}

# Keep the feet on the same baseline while breathing, blinking and stepping.
Add-Sequence 0 @(@(0,116), @(0,117), @(0,119), @(0,117), @(0,116), @(1,116))
Add-Sequence 3 @(@(4,91), @(4,92), @(4,94), @(4,95), @(4,94), @(4,92)) -Mirror
Add-Sequence 5 @(@(5,105), @(5,107,4), @(5,109,7), @(5,110,8), @(5,109,7), @(5,107,4)) -Mirror
Add-Sequence 7 @(@(6,133), @(6,135), @(6,137), @(6,138), @(6,137), @(6,135))
Add-Sequence 8 @(@(7,101), @(7,96), @(7,99), @(1,113), @(1,119), @(0,116))
Add-Sequence 9 @(@(8,117), @(8,121), @(8,116), @(8,121), @(8,117), @(8,116))
Add-Sequence 10 @(@(1,116), @(9,115), @(9,118), @(9,120), @(9,117), @(1,116))
Add-Sequence 11 @(@(0,116), @(10,116), @(10,120), @(10,116), @(10,120), @(0,116))
Add-Sequence 12 @(@(10,116), @(10,121,3), @(10,116), @(10,116), @(10,121,3), @(10,116))
Add-Sequence 13 @(@(7,98), @(11,103), @(11,106), @(11,103), @(11,103), @(11,103))

# Bend only the visible end of the tail. Its root is anchored behind the
# shoulder. Displace columns smoothly, with a delayed peak after the inhale.
function Sway-Tail([int]$row, [int[]]$offsets) {
    for ($col = 0; $col -lt $offsets.Count; $col++) {
        if (!$offsets[$col]) { continue }
        $rect = [Drawing.Rectangle]::new(($col * $cell), ($row * $cell), $cell, $cell)
        $frame = $atlas.Clone($rect, $atlas.PixelFormat)
        for ($x = 96; $x -lt $cell; $x++) {
            $weight = [Math]::Min(1.0, ($x - 96) / 35.0)
            $dy = [int]($offsets[$col] * $weight * $weight * (3 - 2 * $weight))
            if (!$dy) { continue }
            for ($y = 76; $y -lt $cell; $y++) {
                $pixel = if (($y - $dy) -ge $cell) { [Drawing.Color]::Transparent } else { $frame.GetPixel($x, ($y - $dy)) }
                $atlas.SetPixel(($rect.X + $x), ($rect.Y + $y), $pixel)
            }
        }
        $frame.Dispose()
    }
}
Sway-Tail 0 @(1,3,1,-3,-2,0)

# The movement sheet contains eight contact/passing poses, then four turn poses.
# Trim transparent gutters before aligning the planted paws to a shared baseline.
function Read-Poses([string]$name) {
    $sheet = [Drawing.Bitmap]::FromFile((Join-Path $root "assets/$name.png"))
    try {
        if ($sheet.Width -ne 1448 -or $sheet.Height -ne 1086) {
            throw "Expected a 1448 x 1086 pose sheet for $name."
        }
        foreach ($index in 0..11) {
            $x0 = ($index % 4) * 362
            $y0 = [Math]::Floor($index / 4) * 362
            $left = $top = 362
            $right = $bottom = 0
            for ($y = 0; $y -lt 362; $y++) {
                for ($x = 0; $x -lt 362; $x++) {
                    if ($sheet.GetPixel(($x0 + $x), ($y0 + $y)).A -lt 100) { continue }
                    $left = [Math]::Min($left, $x)
                    $right = [Math]::Max($right, $x)
                    $top = [Math]::Min($top, $y)
                    $bottom = [Math]::Max($bottom, $y)
                }
            }
            if ($right -le $left -or $bottom -le $top) { throw "Missing pose $index" }
            $rect = [Drawing.Rectangle]::new(($x0 + $left), ($y0 + $top), ($right - $left + 1), ($bottom - $top + 1))
            $sheet.Clone($rect, $sheet.PixelFormat)
        }
    } finally {
        $sheet.Dispose()
    }
}

$poses = Read-Poses 'locomotion'
function Add-Motion([int]$row, [int[]]$indices, [int[]]$heights, [int[]]$lean = @()) {
    for ($i = 0; $i -lt $indices.Count; $i++) {
        $pose = $poses[$indices[$i]]
        $height = $heights[$i]
        $width = [Math]::Min(142, [int]($pose.Width * $height / $pose.Height))
        $x = $i * $cell + [int](($cell - $width) / 2)
        if ($lean.Count) { $x += $lean[$i] }
        $y = ($row + 1) * $cell - $height - 2
        $g.DrawImage($pose, [Drawing.Rectangle]::new($x, $y, $width, $height))
    }
}

# The tip of the tail follows the rise and fall of the shoulders with a delay.
Add-Motion 1 (0..7) @(105,102,105,109,105,102,105,109)
# Reverse the pose order for the return pivot, keeping the scarf and tail on model.
Add-Motion 15 (8..11) @(107,110,110,107)
Add-Motion 16 (11..8) @(107,110,110,107)
# The head comes to rest before the striped tail finishes its sweep.
Add-Motion 18 @(8,9,9,9) @(107,110,108,112)
Add-Motion 19 @(11,10,10,10) @(107,110,108,112)
foreach ($pose in $poses) { $pose.Dispose() }
# Keep the baseline fixed. Under a hand the eyes shut, the head leans
# toward the touch and the tail follows just behind the weight shift.
$poses = Read-Poses 'reactions'
Add-Motion 14 @(0,1,2,2,3,3,2,2) @(108,106,102,100,106,109,104,103) @(0,-1,-2,-2,1,1,0,0)
Add-Motion 20 @(4,5,5,6,6,7,7,0) @(97,111,109,107,109,106,107,108) @(0,0,0,1,1,0,0,0)
Add-Motion 21 @(8,9,9,8,8,0) @(105,102,106,110,107,108)
Add-Motion 22 @(9,10,11,11,10,11,10,8) @(103,106,110,111,107,110,106,106)
Add-Motion 23 @(1,0,0,0) @(104,110,109,108)
Sway-Tail 14 @(0,1,2,1,-1,-3,-2,0)
Sway-Tail 20 @(0,2,-2,-3,-1,1,2,0)
foreach ($pose in $poses) { $pose.Dispose() }
# Mirror individual cells without reversing the stride or the breathing sequence.
foreach ($pair in @(@(1,2,8), @(0,17,6), @(14,24,8), @(20,25,8), @(21,26,6), @(22,27,8), @(23,28,4))) {
    for ($i = 0; $i -lt $pair[2]; $i++) {
        $rect = [Drawing.Rectangle]::new(($i * $cell), ($pair[0] * $cell), $cell, $cell)
        $frame = $atlas.Clone($rect, $atlas.PixelFormat)
        $frame.RotateFlip('RotateNoneFlipX')
        $g.DrawImageUnscaled($frame, ($i * $cell), ($pair[1] * $cell))
        $frame.Dispose()
    }
}
$g.Dispose()
$source.Dispose()
$atlas.Save((Join-Path $root 'assets/sprites.png'), [Drawing.Imaging.ImageFormat]::Png)

$preview = [Drawing.Bitmap]::new(6 * $cell, $cell)
$canvas = [Drawing.Graphics]::FromImage($preview)
$canvas.Clear([Drawing.Color]::FromArgb(255,255,246,228))
$col = 0
# Show the resting pose, a step, a nap, a leap, a wave and a head pat.
foreach ($pose in @(@(0,0), @(1,1), @(3,0), @(5,2), @(12,1), @(14,4))) {
    $rect = [Drawing.Rectangle]::new(($pose[1] * $cell), ($pose[0] * $cell), $cell, $cell)
    $frame = $atlas.Clone($rect, $atlas.PixelFormat)
    $canvas.DrawImageUnscaled($frame, ($col * $cell), -6)
    $col++
    $frame.Dispose()
}
$canvas.Dispose()
$preview.Save((Join-Path $root 'docs/preview.png'), [Drawing.Imaging.ImageFormat]::Png)
$preview.Dispose()

# Windows ICO with PNG-compressed entries for each display size.
$portrait = [Drawing.Bitmap]::FromFile((Join-Path $root 'assets/portrait.png'))
$sizes = @(16,20,24,32,40,48,64,128,256)
$writer = [IO.BinaryWriter]::new([IO.File]::Create((Join-Path $root 'assets/icon.ico')))
$writer.Write([uint16]0)
$writer.Write([uint16]1)
$writer.Write([uint16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
$entries = foreach ($size in $sizes) {
    $icon = [Drawing.Bitmap]::new($size, $size)
    $draw = [Drawing.Graphics]::FromImage($icon)
    $draw.InterpolationMode = 'HighQualityBicubic'
    $draw.PixelOffsetMode = 'Half'
    $draw.DrawImage($portrait, [Drawing.Rectangle]::new(0, 0, $size, $size))
    $stream = [IO.MemoryStream]::new()
    $icon.Save($stream, [Drawing.Imaging.ImageFormat]::Png)
    if ($size -eq 32) {
        [IO.File]::WriteAllBytes((Join-Path $root 'assets/tray.png'), $stream.ToArray())
    }
    $writer.Write([byte]($size % 256))
    $writer.Write([byte]($size % 256))
    $writer.Write([uint16]0)
    $writer.Write([uint16]1)
    $writer.Write([uint16]32)
    $writer.Write([uint32]$stream.Length)
    $writer.Write([uint32]$offset)
    $offset += $stream.Length
    ,$stream.ToArray()
    $stream.Dispose()
    $draw.Dispose()
    $icon.Dispose()
}
foreach ($entry in $entries) { $writer.Write([byte[]]$entry) }
$writer.Dispose()
$portrait.Dispose()
# Render a loop directly from the runtime cells for the project page.
Add-Type -AssemblyName PresentationCore
function Write-Loop([string]$name, [int]$width, [int]$height, [scriptblock]$sequence) {
    $encoder = [Windows.Media.Imaging.GifBitmapEncoder]::new()
    $delays = [Collections.Generic.List[byte]]::new()
    function Add-PreviewFrame([int]$row, [int]$column, [int]$x, [int]$delay) {
        $bitmap = [Drawing.Bitmap]::new($width, $height)
        $draw = [Drawing.Graphics]::FromImage($bitmap)
        $draw.Clear([Drawing.Color]::FromArgb(255,255,246,228))
        $src = [Drawing.Rectangle]::new(($column * $cell), ($row * $cell), $cell, $cell)
        $frame = $atlas.Clone($src, $atlas.PixelFormat)
        $draw.DrawImage($frame, [Drawing.Rectangle]::new($x, 4, $cell, $cell), 0, 0, $cell, $cell, [Drawing.GraphicsUnit]::Pixel)
        $draw.Dispose()
        $frame.Dispose()
        $png = [IO.MemoryStream]::new()
        $bitmap.Save($png, [Drawing.Imaging.ImageFormat]::Png)
        $bitmap.Dispose()
        $png.Position = 0
        $image = [Windows.Media.Imaging.BitmapFrame]::Create(
            $png, [Windows.Media.Imaging.BitmapCreateOptions]::None, [Windows.Media.Imaging.BitmapCacheOption]::OnLoad)
        $png.Dispose()
        $encoder.Frames.Add($image)
        $delays.Add([byte]$delay)
    }

    & $sequence

    $stream = [IO.MemoryStream]::new()
    $encoder.Save($stream)
    $gif = $stream.ToArray()
    $stream.Dispose()
    # WPF writes zero delays for RGBA frames. Patch the graphic control blocks
    # (GIF time units are centiseconds) and loop after the final turn.
    $index = 0
    for ($p = 13; $p -lt $gif.Length - 8; $p++) {
        if ($gif[$p] -eq 33 -and $gif[$p+1] -eq 249 -and $gif[$p+2] -eq 4 -and
            $gif[$p+7] -eq 0 -and $gif[$p+8] -eq 44) {
            $gif[$p+4] = $delays[$index]
            $index++
        }
    }
    if ($index -ne $delays.Count) { throw 'Unexpected number of GIF control blocks' }
    $tableEnd = 13
    if ($gif[10] -band 128) { $tableEnd += 3 * (2 -shl ($gif[10] -band 7)) }
    $loop = [byte[]](33,255,11) + [Text.Encoding]::ASCII.GetBytes('NETSCAPE2.0') + [byte[]](3,1,0,0,0)
    $writer = [IO.BinaryWriter]::new([IO.File]::Create((Join-Path $root $name)))
    $writer.Write($gif, 0, $tableEnd)
    $writer.Write([byte[]]$loop)
    $writer.Write($gif, $tableEnd, ($gif.Length - $tableEnd))
    $writer.Dispose()

}

Write-Loop 'docs/motion.gif' 380 158 {
foreach ($index in 0..23) {
    Add-PreviewFrame 1 ($index % 8) (13 + $index * 8.75) (12 + ($index % 2))
}
foreach ($i in 0..3) { Add-PreviewFrame 15 $i 223 6 }
foreach ($index in 0..23) {
    Add-PreviewFrame 2 ($index % 8) (223 - $index * 8.75) (12 + ($index % 2))
}
foreach ($i in 0..3) { Add-PreviewFrame 16 $i 13 6 }
}

# Keep the contact loop in sync with src/clips.rs. The four quick taps
# interrupt the end of the previous reaction, just as a real click does.
Write-Loop 'docs/touch.gif' 160 158 {
    function Show-Pose([int]$row, [int[]]$times) {
        for ($i = 0; $i -lt $times.Length; $i++) {
            Add-PreviewFrame $row $i 8 $times[$i]
        }
    }
    Add-PreviewFrame 0 0 8 64
    Show-Pose 14 @(4,6,9,13,11,18,11,12)
    foreach ($i in 2..7) { Add-PreviewFrame 14 $i 8 (@(0,0,9,13,11,18,11,12)[$i]) }
    Show-Pose 23 @(6,7,8,10)
    Add-PreviewFrame 0 0 8 68
    Show-Pose 20 @(5,6,5,8,10,9,9,7)
    Show-Pose 21 @(5,7,8,12,13,8)
    Show-Pose 22 @(5,8,8,12,9,13,10,9)
    Show-Pose 13 @(12,13,12,13,12,218)
}
$atlas.Dispose()
