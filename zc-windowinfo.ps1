# Helper: inspect top-level windows of ZeroCode with class names and styles.
$code = @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class WinInfo {
  delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumWindowsProc cb, IntPtr lp);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr hWnd, StringBuilder sb, int max);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr hWnd, StringBuilder sb, int max);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hWnd);
  [DllImport("user32.dll")] static extern IntPtr GetWindow(IntPtr hWnd, uint cmd);
  [DllImport("user32.dll")] static extern int GetWindowLong(IntPtr hWnd, int index);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr hWnd, out RECT r);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  public static List<string> List(uint target) {
    var result = new List<string>();
    EnumWindows((h, l) => {
      uint pid; GetWindowThreadProcessId(h, out pid);
      if (pid == target && IsWindowVisible(h)) {
        var sb = new StringBuilder(256); GetWindowText(h, sb, 256);
        var cls = new StringBuilder(256); GetClassName(h, cls, 256);
        RECT r; GetWindowRect(h, out r);
        result.Add(string.Format("{0}|{1}|{2}|{3},{4},{5},{6}|style=0x{7:X} ex=0x{8:X} owner={9}",
          h, sb.ToString(), cls.ToString(), r.Left, r.Top, r.Right - r.Left, r.Bottom - r.Top,
          GetWindowLong(h, -16), GetWindowLong(h, -20), GetWindow(h, 4)));
      }
      return true;
    }, IntPtr.Zero);
    return result;
  }
}
'@
if (-not ('WinInfo' -as [type])) { Add-Type $code }
