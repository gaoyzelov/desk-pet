param(
    [string]$Root = (Split-Path -Parent $PSScriptRoot)
)

Add-Type -AssemblyName System.Drawing

function New-BrandBitmap([int]$size) {
    $bmp = [System.Drawing.Bitmap]::new($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.Clear([System.Drawing.Color]::Transparent)

    $s = [float]$size
    $c = $s / 2.0
    $r = $s * 0.455
    $outline = [Math]::Max(1.0, $s * 0.045)
    $dark = [System.Drawing.Color]::FromArgb(255, 28, 28, 30)
    $yellow = [System.Drawing.Color]::FromArgb(255, 255, 232, 140)
    $white = [System.Drawing.Color]::FromArgb(255, 255, 255, 255)
    $pink = [System.Drawing.Color]::FromArgb(255, 255, 118, 154)

    $darkBrush = [System.Drawing.SolidBrush]::new($dark)
    $yellowBrush = [System.Drawing.SolidBrush]::new($yellow)
    $whiteBrush = [System.Drawing.SolidBrush]::new($white)
    $pinkBrush = [System.Drawing.SolidBrush]::new($pink)
    $pen = [System.Drawing.Pen]::new($dark, [float]$outline)
    $pen.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round

    $g.FillEllipse($yellowBrush, $c - $r, $c - $r, 2 * $r, 2 * $r)
    $g.DrawEllipse($pen, $c - $r, $c - $r, 2 * $r, 2 * $r)

    # Cat ears.
    $leftEar = [System.Drawing.PointF[]]@(
        [System.Drawing.PointF]::new($c - 0.27 * $s, $c - 0.08 * $s),
        [System.Drawing.PointF]::new($c - 0.20 * $s, $c - 0.42 * $s),
        [System.Drawing.PointF]::new($c - 0.03 * $s, $c - 0.16 * $s)
    )
    $rightEar = [System.Drawing.PointF[]]@(
        [System.Drawing.PointF]::new($c + 0.27 * $s, $c - 0.08 * $s),
        [System.Drawing.PointF]::new($c + 0.20 * $s, $c - 0.42 * $s),
        [System.Drawing.PointF]::new($c + 0.03 * $s, $c - 0.16 * $s)
    )
    $g.FillPolygon($darkBrush, $leftEar)
    $g.FillPolygon($darkBrush, $rightEar)

    # Cat head.
    $headW = 0.50 * $s
    $headH = 0.38 * $s
    $headX = $c - $headW / 2
    $headY = $c - 0.14 * $s
    $g.FillEllipse($darkBrush, $headX, $headY, $headW, $headH)

    # Eyes.
    $eyeW = 0.105 * $s
    $eyeH = 0.115 * $s
    $eyeY = $c - 0.035 * $s
    $g.FillEllipse($whiteBrush, $c - 0.145 * $s - $eyeW / 2, $eyeY, $eyeW, $eyeH)
    $g.FillEllipse($whiteBrush, $c + 0.145 * $s - $eyeW / 2, $eyeY, $eyeW, $eyeH)

    # Nose and mouth.
    $nose = [System.Drawing.PointF[]]@(
        [System.Drawing.PointF]::new($c - 0.028 * $s, $c + 0.09 * $s),
        [System.Drawing.PointF]::new($c + 0.028 * $s, $c + 0.09 * $s),
        [System.Drawing.PointF]::new($c, $c + 0.125 * $s)
    )
    $g.FillPolygon($pinkBrush, $nose)
    $mouthPen = [System.Drawing.Pen]::new($pink, [Math]::Max(1.0, $s * 0.014))
    $g.DrawArc($mouthPen, $c - 0.08 * $s, $c + 0.10 * $s, 0.08 * $s, 0.08 * $s, 0, 180)
    $g.DrawArc($mouthPen, $c, $c + 0.10 * $s, 0.08 * $s, 0.08 * $s, 0, 180)

    $mouthPen.Dispose()
    $pen.Dispose()
    $pinkBrush.Dispose()
    $whiteBrush.Dispose()
    $yellowBrush.Dispose()
    $darkBrush.Dispose()
    $g.Dispose()
    return $bmp
}

$previewDir = Join-Path $Root 'target'
New-Item -ItemType Directory -Force -Path $previewDir | Out-Null
$sizes = @(256, 128, 64, 48, 32, 24, 16)
$images = @()
foreach ($size in $sizes) {
    $bmp = New-BrandBitmap $size
    $ms = [System.IO.MemoryStream]::new()
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $images += ,@($size, $ms.ToArray())
    $bmp.Save((Join-Path $previewDir ("icon-{0}.png" -f $size)), [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    $ms.Dispose()
}

$icoPath = Join-Path $Root 'assets/icon.ico'
$fs = [System.IO.File]::Create($icoPath)
$bw = [System.IO.BinaryWriter]::new($fs)
$bw.Write([UInt16]0)
$bw.Write([UInt16]1)
$bw.Write([UInt16]$images.Count)
$offset = 6 + 16 * $images.Count
foreach ($entry in $images) {
    $size = $entry[0]
    $data = $entry[1]
    $dim = if ($size -eq 256) { 0 } else { $size }
    $bw.Write([byte]$dim)
    $bw.Write([byte]$dim)
    $bw.Write([byte]0)
    $bw.Write([byte]0)
    $bw.Write([UInt16]1)
    $bw.Write([UInt16]32)
    $bw.Write([UInt32]$data.Length)
    $bw.Write([UInt32]$offset)
    $offset += $data.Length
}
foreach ($entry in $images) {
    $bw.Write($entry[1])
}
$bw.Close()
$fs.Close()
