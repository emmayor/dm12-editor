# Draws the app icon. Writes icon.png, icon.ico and, with -Sheet, a comparison of the concepts.
#   powershell -ExecutionPolicy Bypass -File assets\icon\make-icon.ps1 [-Concept voices|envelope|faders] [-Sheet out.png]
param([ValidateSet('voices', 'envelope', 'faders')][string]$Concept = 'voices', [string]$Sheet)
Add-Type -AssemblyName System.Drawing

function Get-Color($r, $g, $b, $a = 255) { [Drawing.Color]::FromArgb($a, $r, $g, $b) }
$orange = Get-Color 250 170 40
$white = Get-Color 240 240 240

function New-RoundedPath([float]$x, [float]$y, [float]$w, [float]$h, [float]$r) {
    $p = New-Object Drawing.Drawing2D.GraphicsPath
    $d = 2 * $r
    $p.AddArc($x, $y, $d, $d, 180, 90)
    $p.AddArc($x + $w - $d, $y, $d, $d, 270, 90)
    $p.AddArc($x + $w - $d, $y + $h - $d, $d, $d, 0, 90)
    $p.AddArc($x, $y + $h - $d, $d, $d, 90, 90)
    $p.CloseFigure()
    $p
}

function New-Pen($color, [float]$width) {
    $pen = New-Object Drawing.Pen($color, $width)
    $pen.StartCap = $pen.EndCap = 'Round'
    $pen.LineJoin = 'Round'
    $pen
}

function New-Point([float]$x, [float]$y) { New-Object Drawing.PointF($x, $y) }

# Everything is laid out on a 256 by 256 square and scaled to the size asked for.
function New-Icon([int]$size, [string]$concept) {
    $bmp = New-Object Drawing.Bitmap($size, $size)
    $g = [Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = 'AntiAlias'
    $g.PixelOffsetMode = 'HighQuality'
    $g.ScaleTransform($size / 256.0, $size / 256.0)
    $small = $size -le 32

    $tile = New-RoundedPath 4 4 248 248 52
    $fill = New-Object Drawing.Drawing2D.LinearGradientBrush((New-Point 0 0), (New-Point 0 256), (Get-Color 38 38 44), (Get-Color 8 8 10))
    $g.FillPath($fill, $tile)
    $g.DrawPath((New-Pen (Get-Color 80 80 90) $(if ($small) { 8 } else { 4 })), $tile)

    switch ($concept) {
        'voices' {
            # Twelve voices around a sawtooth. Too small for the dots, the wave fills the tile.
            if (-not $small) {
                for ($i = 0; $i -lt 12; $i++) {
                    $a = [Math]::PI * 2 * $i / 12 - [Math]::PI / 2
                    $color = if ($i -eq 0) { $orange } else { $white }
                    $g.FillEllipse((New-Object Drawing.SolidBrush($color)), [float](128 + 92 * [Math]::Cos($a) - 11), [float](128 + 92 * [Math]::Sin($a) - 11), 22.0, 22.0)
                }
                $pts = [Drawing.PointF[]]@((New-Point 70 128), (New-Point 128 86), (New-Point 128 170), (New-Point 186 128))
                $g.DrawLines((New-Pen $orange 18), $pts)
            }
            else {
                $pts = [Drawing.PointF[]]@((New-Point 40 128), (New-Point 128 56), (New-Point 128 200), (New-Point 216 128))
                $g.DrawLines((New-Pen $orange 34), $pts)
            }
        }
        'envelope' {
            # The attack, decay, sustain and release of the envelope graphs.
            $pts = [Drawing.PointF[]]@((New-Point 40 196), (New-Point 78 56), (New-Point 118 128), (New-Point 172 128), (New-Point 216 196))
            $g.FillPolygon((New-Object Drawing.SolidBrush((Get-Color 250 170 40 80))), $pts)
            $g.DrawLines((New-Pen $orange $(if ($small) { 30 } else { 14 })), $pts)
            if (-not $small) {
                foreach ($p in $pts) { $g.FillEllipse((New-Object Drawing.SolidBrush($white)), [float]($p.X - 12), [float]($p.Y - 12), 24.0, 24.0) }
            }
        }
        'faders' {
            $heads = if ($small) { @(160, 76, 124) } else { @(168, 72, 116, 92) }
            $step = 176.0 / $heads.Count
            $colors = @($white, $orange, $white, $white)
            for ($i = 0; $i -lt $heads.Count; $i++) {
                $x = 40 + $step * ($i + 0.5)
                $g.DrawLine((New-Pen (Get-Color 90 90 100) $(if ($small) { 18 } else { 10 })), [float]$x, 52.0, [float]$x, 204.0)
                $half = $step * 0.36
                $g.FillPath((New-Object Drawing.SolidBrush($colors[$i])), (New-RoundedPath ($x - $half) ($heads[$i] - 16) (2 * $half) 32 8))
            }
        }
    }
    $g.Dispose()
    $bmp
}

function Get-Png($bmp) {
    $m = New-Object IO.MemoryStream
    $bmp.Save($m, [Drawing.Imaging.ImageFormat]::Png)
    , $m.ToArray()
}

if ($Sheet) {
    $out = New-Object Drawing.Bitmap(1080, 450)
    $g = [Drawing.Graphics]::FromImage($out)
    $g.Clear((Get-Color 128 128 132))
    $font = New-Object Drawing.Font('Segoe UI', 16)
    $i = 0
    foreach ($c in 'voices', 'envelope', 'faders') {
        $x = 360 * $i
        $g.DrawString("$([char](65 + $i)): $c", $font, [Drawing.Brushes]::White, [float]($x + 52), 10.0)
        $g.DrawImageUnscaled((New-Icon 256 $c), $x + 52, 50)
        $at = $x + 100
        foreach ($s in 48, 32, 24, 16) {
            $g.DrawImageUnscaled((New-Icon $s $c), $at, 340)
            $at += $s + 16
        }
        $i++
    }
    $g.Dispose()
    $out.Save($Sheet, [Drawing.Imaging.ImageFormat]::Png)
    return
}

$sizes = 16, 20, 24, 32, 40, 48, 64, 128, 256
$images = @($sizes | ForEach-Object { , (Get-Png (New-Icon $_ $Concept)) })
[IO.File]::WriteAllBytes("$PSScriptRoot\icon.png", $images[-1])

# An .ico is a directory of images; Windows accepts each one as a PNG.
$ico = New-Object IO.MemoryStream
$w = New-Object IO.BinaryWriter($ico)
$w.Write([uint16]0); $w.Write([uint16]1); $w.Write([uint16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) {
    $side = [byte]($sizes[$i] % 256)
    $w.Write($side); $w.Write($side); $w.Write([byte]0); $w.Write([byte]0)
    $w.Write([uint16]1); $w.Write([uint16]32)
    $w.Write([uint32]$images[$i].Length); $w.Write([uint32]$offset)
    $offset += $images[$i].Length
}
foreach ($png in $images) { $w.Write($png) }
$w.Flush()
[IO.File]::WriteAllBytes("$PSScriptRoot\icon.ico", $ico.ToArray())
