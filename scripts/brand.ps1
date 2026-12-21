# Rebuild the executable and WebView window icons on Windows.
using namespace System.Drawing
using namespace System.Drawing.Drawing2D
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$dir=Join-Path $PSScriptRoot '../app/src-tauri/icons'
$font=[FontFamily]::new('Segoe UI')
$lime=[SolidBrush]::new([ColorTranslator]::FromHtml('#7bc52b'))
function New-WordmarkPng([int]$size) {
    $bmp=[Bitmap]::new($size,$size)
    $g=[Graphics]::FromImage($bmp)
    $g.Clear([ColorTranslator]::FromHtml('#232124'))
    $g.SmoothingMode=[SmoothingMode]::AntiAlias
    $style=if($size -le 40){1}else{0}
    $left=[GraphicsPath]::new()
    $right=[GraphicsPath]::new()
    foreach($path in @($left,$right)){
        $label=if($path -eq $left){'ram'}else{'.cc'}
        $path.AddString($label,$font,$style,120,[PointF]::Empty,[StringFormat]::GenericTypographic)
    }
    $a=$left.GetBounds()
    $b=$right.GetBounds()
    $width=$a.Width+$b.Width+7
    $scale=($size * $(if($size -lt 64){.97}else{.9}))/$width
    $g.TranslateTransform(($size-$width*$scale)/2,($size-$a.Height*$scale)/2)
    $g.ScaleTransform($scale,$scale)
    $g.TranslateTransform(-$a.X,-$a.Y)
    $g.FillPath([Brushes]::White,$left)
    $g.TranslateTransform(($a.Right+7-$b.X),0)
    $g.FillPath($lime,$right)
    $ms=[IO.MemoryStream]::new()
    $bmp.Save($ms,[Imaging.ImageFormat]::Png)
    $data=$ms.ToArray()
    foreach($o in @($ms,$left,$right,$g,$bmp)){$o.Dispose()}
    return ,$data
}
$sizes=16,20,24,32,40,48,64,96,128,256
$writer=[IO.BinaryWriter]::new([IO.File]::Create("$dir/icon.ico"))
try {
    $writer.Write([uint16]0)
    $writer.Write([uint16]1)
    $writer.Write([uint16]$sizes.Length)
    $offset=6+16*$sizes.Length
    $frames=@{}
    foreach($size in $sizes){
        $frames[$size]=New-WordmarkPng $size
        $writer.Write([byte]($size%256))
        $writer.Write([byte]($size%256))
        $writer.Write([uint16]0)
        $writer.Write([uint16]1)
        $writer.Write([uint16]32)
        $writer.Write([int]$frames[$size].Length)
        $writer.Write([int]$offset)
        $offset+=$frames[$size].Length
    }
    foreach($size in $sizes){$writer.Write([byte[]]$frames[$size])}
    [IO.File]::WriteAllBytes("$dir/icon.png",$frames[256])
} finally {$writer.Dispose();$font.Dispose();$lime.Dispose()}
