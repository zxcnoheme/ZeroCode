# Helper: Win32 P/Invoke + screenshot/click utilities for ZeroCode live testing.
$code = @'
using System;
using System.Runtime.InteropServices;
public static class WinSh {
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hWnd, IntPtr hdc, uint flags);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr hWndAfter, int x, int y, int cx, int cy, uint flags);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint dwFlags, uint dx, uint dy, uint dwData, UIntPtr dwExtraInfo);
  public static void Click(int x, int y) { SetCursorPos(x, y); System.Threading.Thread.Sleep(70); mouse_event(0x0002, 0, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(90); mouse_event(0x0004, 0, 0, 0, UIntPtr.Zero); }
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
}
'@
if (-not ('WinSh' -as [type])) { Add-Type $code }
Add-Type -AssemblyName System.Drawing

function Get-ZeroWindow {
    $p = Get-Process zerocode -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
    if (-not $p) { throw "zerocode not running" }
    $p.MainWindowHandle
}

function Move-ZeroWindow([IntPtr]$h, [int]$x = 60, [int]$y = 40) {
    [WinSh]::SetWindowPos($h, [IntPtr]::Zero, $x, $y, 0, 0, 0x0005) | Out-Null
    [WinSh]::SetForegroundWindow($h) | Out-Null
    Start-Sleep -Milliseconds 600
}

function Snap-ZeroWindow([IntPtr]$h, [string]$name) {
    $r = New-Object WinSh+RECT
    [WinSh]::GetWindowRect($h, [ref]$r) | Out-Null
    $w = $r.Right - $r.Left; $ht = $r.Bottom - $r.Top
    $bmp = New-Object System.Drawing.Bitmap($w, $ht)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $dc = $g.GetHdc()
    [WinSh]::PrintWindow($h, $dc, 2) | Out-Null
    $g.ReleaseHdc($dc)
    $bmp.Save((Join-Path (Get-Location) $name), [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bmp.Dispose()
    "SNAP $name ${w}x$ht"
}
