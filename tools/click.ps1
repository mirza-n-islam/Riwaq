# Counts dhikr on a real Windows desktop: starts the service, clicks the counter and looks at the number.
# powershell tools/click.ps1 <riwaq-service.exe> <picture> <folder for screenshots>
param($service, $picture, $out)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Win {
  [StructLayout(LayoutKind.Sequential)] public struct R { public int l, t, r, b; }
  [StructLayout(LayoutKind.Sequential)] public struct P { public int x, y; }
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string c, string n);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, IntPtr e);
  [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(P p);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr a, IntPtr b);
}
'@
[void][Win]::SetProcessDPIAware()
New-Item -ItemType Directory -Force $out | Out-Null
$env:RIWAQ_HOME = Join-Path $out 'home'
New-Item -ItemType Directory -Force $env:RIWAQ_HOME | Out-Null
$state = @{ running = $true; displays = @{ '1' = "$picture" }; pool = @("$picture", "$picture".Replace('putra', 'amal')); widgets_on = $true; widgets = @(@{ kind = 'dhikr'; x = 500; y = 300; opacity = 60; scale = 140 }, @{ kind = 'verse'; x = 500; y = 900 }) }
[IO.File]::WriteAllText("$env:RIWAQ_HOME\state.json", ($state | ConvertTo-Json -Depth 5))
function Shot($name) {
  $b = [Windows.Forms.SystemInformation]::VirtualScreen
  $i = New-Object Drawing.Bitmap $b.Width, $b.Height
  $g = [Drawing.Graphics]::FromImage($i); $g.CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size); $i.Save("$out\$name.png"); $g.Dispose(); $i.Dispose()
}
function Count { $c = Get-Content -Raw "$env:RIWAQ_HOME\dhikr.json" | ConvertFrom-Json; "$($c.word) $($c.n)" }
function Click($n) {
  $h = [Win]::FindWindow('RiwaqCounter', [NullString]::Value); $r = New-Object Win+R; [void][Win]::GetWindowRect($h, [ref]$r)
  $p = New-Object Win+P; $p.x = ($r.l + $r.r) / 2; $p.y = $r.t + 8
  if ([Win]::WindowFromPoint($p) -ne $h) { Shot 'covered'; throw 'something covers the counter' }
  [void][Win]::SetCursorPos($p.x, $p.y)
  for ($i = 0; $i -lt $n; $i++) { [Win]::mouse_event(2, 0, 0, 0, 0); [Win]::mouse_event(4, 0, 0, 0, 0); Start-Sleep -Milliseconds 150 }
  Start-Sleep -Milliseconds 500
}
$shell = New-Object -ComObject Shell.Application
$shell.MinimizeAll(); Start-Sleep 2
$p = Start-Process $service -PassThru
try {
  for ($i = 0; $i -lt 20 -and [Win]::FindWindow('RiwaqCounter', [NullString]::Value) -eq 0; $i++) { Start-Sleep -Milliseconds 500 }
  if ([Win]::FindWindow('RiwaqCounter', [NullString]::Value) -eq 0) { Get-Content "$env:RIWAQ_HOME\status.json"; throw 'no counter' }
  Start-Sleep 3; Shot 'before'
  $files = (Get-ChildItem "$env:RIWAQ_HOME\screen").Name -join ' '
  $front = [Win]::GetForegroundWindow()
  Click 5
  if ((Count) -ne 'subhan 5') { throw "5 clicks counted $(Count)" }
  if ([Win]::GetForegroundWindow() -ne $front) { throw 'the click took the keyboard' }
  if (((Get-ChildItem "$env:RIWAQ_HOME\screen").Name -join ' ') -ne $files) { throw 'counting made a new wallpaper' }
  Shot 'after'
  $shell.ToggleDesktop(); Start-Sleep 2; Shot 'show-desktop'; Click 29
  if ((Count) -ne 'hamd 1') { throw "after 34 clicks it should be the second dhikr, not $(Count)" }
  # the menu in the tray: open it as a right click would, and take its first line
  $h = [Win]::FindWindow('RiwaqHost', [NullString]::Value); [void][Win]::PostMessage($h, 0x8003, 0, 0x205); Start-Sleep 1; Shot 'menu'
  foreach ($k in 0x28, 0x0D) { [void][Win]::PostMessage($h, 0x100, $k, 0); Start-Sleep -Milliseconds 300 }
  Start-Sleep 2; if (-not (Select-String -Quiet 'amal' "$env:RIWAQ_HOME\tray.json")) { throw 'the menu did not change the wallpaper' }
  Remove-Item "$env:RIWAQ_HOME\tray.json"; Start-Sleep 2
  $p.Refresh(); "Memory $([math]::Round($p.PrivateMemorySize64 / 1MB, 1)) MB, processor $([math]::Round($p.TotalProcessorTime.TotalSeconds, 2)) s"
  $state.widgets_on = $false; [IO.File]::WriteAllText("$env:RIWAQ_HOME\state.json", ($state | ConvertTo-Json -Depth 5)); Start-Sleep 3
  if ([Win]::FindWindow('RiwaqCounter', [NullString]::Value) -ne 0) { throw 'the counter stayed after it was turned off' }
  'The counter works'
} finally { Shot 'end'; if (-not $p.HasExited) { $p.Kill() }; Get-Content "$env:RIWAQ_HOME\status.json" }
