param(
    [string]$Root = (Split-Path -Parent $PSScriptRoot)
)

Add-Type -AssemblyName System.Drawing

function New-RoundedPath([float]$x, [float]$y, [float]$w, [float]$h, [float]$r) {
    $path = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $d = $r * 2
    $path.AddArc($x, $y, $d, $d, 180, 90)
    $path.AddArc($x + $w - $d, $y, $d, $d, 270, 90)
    $path.AddArc($x + $w - $d, $y + $h - $d, $d, $d, 0, 90)
    $path.AddArc($x, $y + $h - $d, $d, $d, 90, 90)
    $path.CloseFigure()
    return $path
}

function New-BrandBitmap([int]$size) {
    $bmp = [System.Drawing.Bitmap]::new($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.Clear([System.Drawing.Color]::Transparent)

    $s = [float]$size
    $dark = [System.Drawing.Color]::FromArgb(255, 24, 27, 32)
    $yellow = [System.Drawing.Color]::FromArgb(255, 255, 226, 126)
    $screen = [System.Drawing.Color]::FromArgb(255, 21, 37, 48)
    $mint = [System.Drawing.Color]::FromArgb(255, 126, 244, 201)
    $pink = [System.Drawing.Color]::FromArgb(255, 255, 124, 157)

    $darkBrush = [System.Drawing.SolidBrush]::new($dark)
    $yellowBrush = [System.Drawing.SolidBrush]::new($yellow)
    $screenBrush = [System.Drawing.SolidBrush]::new($screen)
    $mintBrush = [System.Drawing.SolidBrush]::new($mint)
    $pinkBrush = [System.Drawing.SolidBrush]::new($pink)
    $outline = [System.Drawing.Pen]::new($dark, [Math]::Max(1.0, $s * 0.045))
    $outline.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round
    $softPen = [System.Drawing.Pen]::new($dark, [Math]::Max(1.0, $s * 0.025))
    $softPen.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round

    # Speech-bubble body with a small tail.
    $tail = [System.Drawing.PointF[]]@(
        [System.Drawing.PointF]::new($s * 0.20, $s * 0.70),
        [System.Drawing.PointF]::new($s * 0.38, $s * 0.70),
        [System.Drawing.PointF]::new($s * 0.19, $s * 0.93)
    )
    $g.FillPolygon($yellowBrush, $tail)
    $g.DrawPolygon($outline, $tail)

    $bubble = New-RoundedPath ($s * 0.07) ($s * 0.07) ($s * 0.86) ($s * 0.74) ($s * 0.17)
    $g.FillPath($yellowBrush, $bubble)
    $g.DrawPath($outline, $bubble)

    # Cat ears on top of the little screen.
    $leftEar = [System.Drawing.PointF[]]@(
        [System.Drawing.PointF]::new($s * 0.24, $s * 0.34),
        [System.Drawing.PointF]::new($s * 0.29, $s * 0.13),
        [System.Drawing.PointF]::new($s * 0.43, $s * 0.30)
    )
    $rightEar = [System.Drawing.PointF[]]@(
        [System.Drawing.PointF]::new($s * 0.76, $s * 0.34),
        [System.Drawing.PointF]::new($s * 0.71, $s * 0.13),
        [System.Drawing.PointF]::new($s * 0.57, $s * 0.30)
    )
    foreach ($ear in @($leftEar, $rightEar)) {
        $g.FillPolygon($screenBrush, $ear)
        $g.DrawPolygon($softPen, $ear)
    }

    # Screen face.
    $face = New-RoundedPath ($s * 0.19) ($s * 0.27) ($s * 0.62) ($s * 0.42) ($s * 0.09)
    $g.FillPath($screenBrush, $face)
    $g.DrawPath($softPen, $face)

    # Mint eyes.
    $eyeW = $s * 0.10
    $eyeH = $s * 0.14
    $eyeY = $s * 0.40
    $g.FillRectangle($mintBrush, $s * 0.32, $eyeY, $eyeW, $eyeH)
    $g.FillRectangle($mintBrush, $s * 0.58, $eyeY, $eyeW, $eyeH)

    # Pink nose.
    $nose = [System.Drawing.PointF[]]@(
        [System.Drawing.PointF]::new($s * 0.47, $s * 0.58),
        [System.Drawing.PointF]::new($s * 0.53, $s * 0.58),
        [System.Drawing.PointF]::new($s * 0.50, $s * 0.62)
    )
    $g.FillPolygon($pinkBrush, $nose)

    $bubble.Dispose()
    $face.Dispose()
    $softPen.Dispose()
    $outline.Dispose()
    $pinkBrush.Dispose()
    $mintBrush.Dispose()
    $screenBrush.Dispose()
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
