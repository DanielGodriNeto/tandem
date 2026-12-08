# Lists child windows of the running tandem.exe, top of the z-order first.
Add-Type @'
using System; using System.Text; using System.Runtime.InteropServices;
public class Kids {
  [DllImport("user32.dll")] public static extern IntPtr GetWindow(IntPtr h, uint c);
  [DllImport("user32.dll")] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
  public struct RECT { public int L, T, R, B; }
}
'@
$p = Get-Process tandem | Select-Object -First 1
$c = [Kids]::GetWindow($p.MainWindowHandle, 5)
while ($c -ne [IntPtr]::Zero) {
  $sb = New-Object Text.StringBuilder 256; [Kids]::GetClassName($c, $sb, 256) | Out-Null
  $r = New-Object Kids+RECT; [Kids]::GetClientRect($c, [ref]$r) | Out-Null
  Write-Output "$sb visible=$([Kids]::IsWindowVisible($c)) client=$($r.R)x$($r.B)"
  $c = [Kids]::GetWindow($c, 2)
}
