$ErrorActionPreference='Stop'
Add-Type -AssemblyName PresentationCore
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class GlassNoteResources {
    [DllImport("user32.dll", CharSet=CharSet.Unicode)]
    static extern uint PrivateExtractIcons(string file, int index, int cx, int cy, out IntPtr icon, out uint id, uint count, uint flags);
    [DllImport("user32.dll")]
    static extern bool DestroyIcon(IntPtr icon);
    public static bool Check(string file, int index, int size) {
        IntPtr icon;
        uint id;
        if (PrivateExtractIcons(file,-index,size,size,out icon,out id,1,0)!=1 || icon==IntPtr.Zero) return false;
        return DestroyIcon(icon);
    }
}
"@
$exe=(Resolve-Path target/release/GlassNote.exe).Path
$index=101
$sizes=16,20,24,28,32,40,48,56,60,64,72,80,96,128,256
foreach($ext in Get-Content assets/formats.txt) {
    $stream=[IO.File]::OpenRead((Resolve-Path "assets/formats/$ext.ico").Path)
    try {
        $decoder=[System.Windows.Media.Imaging.IconBitmapDecoder]::new($stream,[System.Windows.Media.Imaging.BitmapCreateOptions]::PreservePixelFormat,[System.Windows.Media.Imaging.BitmapCacheOption]::OnLoad)
        if($decoder.Frames.Count -ne $sizes.Count){throw "Bad ICO frame count $ext"}
        $all=foreach($frame in $decoder.Frames) {
            if($frame.PixelHeight -ne $frame.PixelWidth -or $frame.Format.BitsPerPixel -ne 32){throw "Bad ICO frame $ext"}
            $frame.PixelWidth
        }
        if(Compare-Object $sizes $all){throw "Missing sizes $ext"}
        foreach($n in 16,32,256){
            if(-not [GlassNoteResources]::Check($exe,$index,$n)){throw "Missing Windows icon resource $index $ext $n"}
        }
    } finally { $stream.Dispose() }
    $index++
}
Write-Output "Verified $($index-101) ICO files with WPF, all 15 sizes each, plus embedded Windows resources."
