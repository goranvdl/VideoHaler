# Bron voor het schaalbare eigen icoon. PowerShell 7+, Windows.
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$frames = foreach($n in 16,20,24,32,40,48,64,96,128,256){
    $bmp=[Drawing.Bitmap]::new($n,$n)
    $g=[Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode='AntiAlias'
    $g.ScaleTransform($n/256,$n/256)
    $path=[Drawing.Drawing2D.GraphicsPath]::new()
    $path.AddArc(4,4,112,112,180,90)
    $path.AddArc(140,4,112,112,270,90)
    $path.AddArc(140,140,112,112,0,90)
    $path.AddArc(4,140,112,112,90,90)
    $path.CloseFigure()
    $fill=[Drawing.Drawing2D.LinearGradientBrush]::new([Drawing.Point]::new(0,0),[Drawing.Point]::new(180,256),[Drawing.Color]::FromArgb(39,118,247),[Drawing.Color]::FromArgb(43,54,184))
    $g.FillPath($fill,$path)
    $path.Reset()
    $path.AddPolygon([Drawing.Point[]]@('86,42','170,42','170,113','210,113','128,192','46,113','86,113'))
    $g.FillPath([Drawing.Brushes]::White,$path)
    $path.Reset()
    $path.AddPolygon([Drawing.Point[]]@('113,68','113,124','156,96'))
    $g.FillPath($fill,$path)
    $pen=[Drawing.Pen]::new([Drawing.Color]::FromArgb(122,241,222),17)
    $pen.StartCap='Round'
    $pen.EndCap='Round'
    $g.DrawLine($pen,63,211,193,211)
    $mem=[IO.MemoryStream]::new()
    $bmp.Save($mem,[Drawing.Imaging.ImageFormat]::Png)
    if($n -eq 256){[IO.File]::WriteAllBytes("$PSScriptRoot\VideoHaler.png",$mem.ToArray())}
    [pscustomobject]@{Size=$n%256;Data=$mem.ToArray()}
    $mem.Dispose()
    $g.Dispose()
    $fill.Dispose()
    $path.Dispose()
    $pen.Dispose()
    $bmp.Dispose()
}
$writer=[IO.BinaryWriter]::new([IO.File]::Create("$PSScriptRoot\VideoHaler.ico"))
try{
    $writer.Write([int16]0)
    $writer.Write([int16]1)
    $writer.Write([int16]$frames.Count)
    $offset=6+16*$frames.Count
    foreach($f in $frames){
        $writer.Write([byte]$f.Size)
        $writer.Write([byte]$f.Size)
        foreach($w in 0,1,32){$writer.Write([int16]$w)}
        $writer.Write([int]$f.Data.Length)
        $writer.Write([int]$offset)
        $offset+=$f.Data.Length
    }
    foreach($f in $frames){$writer.Write([byte[]]$f.Data)}
}finally{$writer.Dispose()}
