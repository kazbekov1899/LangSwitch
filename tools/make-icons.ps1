# Собирает assets\logo-light.ico и assets\logo-dark.ico из PNG 256×256 со всеми размерами,
# которые нужны Windows (трей 16–32, окна, Проводник). Маленькие размеры рисуются заново
# качественным масштабированием, а не ужимаются системой из одного большого изображения.
#
#   -SmallMax N   : размеры <= N строятся из упрощённого логотипа (только «Lang»), 0 — не упрощать
#   -Preview path : сохранить картинку для сравнения (размеры на светлом и тёмном фоне, x4)
param([int]$SmallMax = 0, [string]$Preview = "")
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$assets = Join-Path $PSScriptRoot '..\assets' | Resolve-Path
$sizes = 16, 20, 24, 32, 40, 48, 64, 128, 256

function Get-Bounds([System.Drawing.Bitmap]$b, [int]$y0, [int]$y1) {
    $minX = $b.Width; $maxX = -1; $minY = $b.Height; $maxY = -1
    for ($y = $y0; $y -lt $y1; $y++) { for ($x = 0; $x -lt $b.Width; $x++) {
        if ($b.GetPixel($x, $y).A -gt 24) {
            if ($x -lt $minX) { $minX = $x }; if ($x -gt $maxX) { $maxX = $x }
            if ($y -lt $minY) { $minY = $y }; if ($y -gt $maxY) { $maxY = $y } } } }
    [System.Drawing.Rectangle]::FromLTRB($minX, $minY, $maxX + 1, $maxY + 1)
}

# Граница между строками «Lang» и «Switch»: строка в середине с наименьшим числом закрашенных
# пикселей (хвост «g» заходит на «Switch», поэтому полностью пустой строки нет).
function Get-SplitRow([System.Drawing.Bitmap]$b) {
    $best = -1; $bestCount = [int]::MaxValue
    for ($y = [int]($b.Height * 0.35); $y -lt [int]($b.Height * 0.8); $y++) {
        $n = 0; for ($x = 0; $x -lt $b.Width; $x++) { if ($b.GetPixel($x, $y).A -gt 24) { $n++ } }
        if ($n -lt $bestCount) { $bestCount = $n; $best = $y } }
    $best
}

function Render([System.Drawing.Bitmap]$src, [System.Drawing.Rectangle]$r, [int]$size) {
    $side = [Math]::Max($r.Width, $r.Height)
    $pad = [Math]::Ceiling($side * 0.02)
    $side += 2 * $pad
    $sx = $r.X - ($side - $r.Width) / 2; $sy = $r.Y - ($side - $r.Height) / 2
    $dst = New-Object System.Drawing.Bitmap $size, $size, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($dst)
    $g.InterpolationMode = 'HighQualityBicubic'; $g.PixelOffsetMode = 'HighQuality'
    $g.SmoothingMode = 'HighQuality'; $g.CompositingQuality = 'HighQuality'
    $g.DrawImage($src, (New-Object System.Drawing.RectangleF 0, 0, $size, $size),
        (New-Object System.Drawing.RectangleF $sx, $sy, $side, $side), 'Pixel')
    $g.Dispose(); $dst
}

function Write-Ico([string]$path, [System.Drawing.Bitmap[]]$imgs) {
    $pngs = foreach ($i in $imgs) { $ms = New-Object IO.MemoryStream; $i.Save($ms, 'Png'); , $ms.ToArray() }
    $out = New-Object IO.MemoryStream; $w = New-Object IO.BinaryWriter $out
    $w.Write([uint16]0); $w.Write([uint16]1); $w.Write([uint16]$imgs.Count)
    $off = 6 + 16 * $imgs.Count
    for ($k = 0; $k -lt $imgs.Count; $k++) {
        $s = $imgs[$k].Width; $b = if ($s -ge 256) { 0 } else { $s }
        $w.Write([byte]$b); $w.Write([byte]$b); $w.Write([byte]0); $w.Write([byte]0)
        $w.Write([uint16]1); $w.Write([uint16]32); $w.Write([uint32]$pngs[$k].Length); $w.Write([uint32]$off)
        $off += $pngs[$k].Length }
    foreach ($p in $pngs) { $w.Write($p) }
    [IO.File]::WriteAllBytes($path, $out.ToArray())
}

$sets = @{}
foreach ($theme in 'light', 'dark') {
    $src = [System.Drawing.Bitmap]::FromFile("$assets\logo-$theme.png")
    $full = Get-Bounds $src 0 $src.Height
    $lang = Get-Bounds $src 0 (Get-SplitRow $src)
    $imgs = foreach ($s in $sizes) { Render $src $(if ($s -le $SmallMax) { $lang } else { $full }) $s }
    Write-Ico "$assets\logo-$theme.ico" $imgs
    $sets[$theme] = $imgs
    "logo-$theme.ico: " + ($sizes -join ', ') + $(if ($SmallMax) { "  (до ${SmallMax}px — только «Lang»)" })
}

if ($Preview) {
    $show = 16, 20, 24, 32, 48; $z = 4; $cell = 48 * $z + 16
    $bmp = New-Object System.Drawing.Bitmap ($cell * $show.Count), ($cell * 2)
    $g = [System.Drawing.Graphics]::FromImage($bmp); $g.InterpolationMode = 'NearestNeighbor'; $g.PixelOffsetMode = 'Half'
    $rows = @(@{ bg = [System.Drawing.Color]::FromArgb(243, 243, 243); set = 'light' }, @{ bg = [System.Drawing.Color]::FromArgb(32, 32, 32); set = 'dark' })
    for ($r = 0; $r -lt 2; $r++) {
        $g.FillRectangle((New-Object System.Drawing.SolidBrush $rows[$r].bg), 0, $r * $cell, $bmp.Width, $cell)
        for ($c = 0; $c -lt $show.Count; $c++) {
            $img = $sets[$rows[$r].set][[array]::IndexOf($sizes, $show[$c])]
            $g.DrawImage($img, $c * $cell + 8, $r * $cell + 8, $show[$c] * $z, $show[$c] * $z) } }
    $bmp.Save($Preview); "preview: $Preview"
}
