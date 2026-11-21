Add-Type -AssemblyName System.Drawing

$size = 1024
$bmp = New-Object System.Drawing.Bitmap $size, $size
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$g.Clear([System.Drawing.Color]::Transparent)

$green = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 29, 185, 84))
$g.FillEllipse($green, 32, 32, 960, 960)

function New-WavePen([int]$width) {
  $pen = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb(255, 18, 18, 18)), $width
  $pen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
  $pen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
  $pen.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round
  return $pen
}

$top = New-WavePen 58
$g.DrawBezier($top, 210, 530, 380, 340, 644, 340, 814, 530)
$top.Dispose()

$middle = New-WavePen 52
$g.DrawBezier($middle, 300, 660, 420, 520, 604, 520, 724, 660)
$middle.Dispose()

$bottom = New-WavePen 46
$g.DrawBezier($bottom, 392, 775, 462, 690, 562, 690, 632, 775)
$bottom.Dispose()

$g.Dispose()
$bmp.Save('C:\Users\oleg\Desktop\~AI~\spotify-app\src-tauri\icons\source.png', [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
