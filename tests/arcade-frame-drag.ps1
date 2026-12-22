param([Parameter(Mandatory)][string]$Exe)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class ArcadeDragQa {
  [StructLayout(LayoutKind.Sequential)] public struct Point { public int X,Y; }
  [StructLayout(LayoutKind.Sequential)] public struct Rect { public int L,T,R,B; }
  [StructLayout(LayoutKind.Sequential)] struct Mouse { public int X,Y; public uint Data,Flags,Time; public UIntPtr Extra; }
  [StructLayout(LayoutKind.Sequential)] struct Input { public uint Type; public Mouse Mouse; }
  [DllImport("user32.dll")] static extern uint SendInput(uint count, ref Input input, int size);
  [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(Point point);
  [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr window, uint flags);
  [DllImport("user32.dll")] public static extern short GetAsyncKeyState(int key);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out Rect rect);
  [DllImport("user32.dll")] public static extern bool GetCursorPos(out Point point);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  public static void Button(uint flags) {
    var input = new Input { Mouse = new Mouse { Flags = flags } };
    if (SendInput(1, ref input, Marshal.SizeOf(typeof(Input))) != 1)
      throw new InvalidOperationException("The test mouse event was not sent.");
  }
}
'@

$path = (Resolve-Path -LiteralPath $Exe).Path
if ((Split-Path -Leaf $path) -ne 'mcsquad-arcade-frame-qa.exe') {
  throw 'Use the isolated Arcade frame QA binary.'
}
if (Get-Process -Name 'mcsquad-arcade-frame-qa' -ErrorAction SilentlyContinue) {
  throw 'The frame QA binary is already running.'
}

$dpi = [ArcadeDragQa]::SetThreadDpiAwarenessContext([IntPtr](-4))
$initialCursor = New-Object ArcadeDragQa+Point
$app = Start-Process -FilePath $path -ArgumentList '--preview-startup-error' -PassThru
try {
  $timer = [Diagnostics.Stopwatch]::StartNew()
  do {
    $app.Refresh()
    $window = $app.MainWindowHandle
    if ($window -ne 0) {
      $tree = [Windows.Automation.AutomationElement]::FromHandle($window)
      $button = $tree.FindFirst(
        [Windows.Automation.TreeScope]::Descendants,
        [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty, 'Minimizar')
      )
      if ($button) { $button.SetFocus() }
      if ([ArcadeDragQa]::GetForegroundWindow() -eq $window) { break }
    }
    Start-Sleep -Milliseconds 100
  } while ($timer.Elapsed.TotalSeconds -lt 12)
  if ($window -eq 0 -or [ArcadeDragQa]::GetForegroundWindow() -ne $window) {
    throw 'Frame QA window must be in the foreground.'
  }
  if (([int][ArcadeDragQa]::GetAsyncKeyState(1) -band 0x8000) -ne 0) {
    throw 'Release the mouse button before running this test.'
  }
  if (![ArcadeDragQa]::GetCursorPos([ref]$initialCursor)) { throw 'Cannot read the cursor position.' }

  foreach ($offset in 75, 450) {
    $before = New-Object ArcadeDragQa+Rect
    $after = New-Object ArcadeDragQa+Rect
    if (![ArcadeDragQa]::GetWindowRect($window, [ref]$before)) { throw 'Cannot read window bounds.' }
    $start = New-Object ArcadeDragQa+Point
    $start.X = $before.L + $offset
    $start.Y = $before.T + 12
    $atPoint = [ArcadeDragQa]::WindowFromPoint($start)
    if ([ArcadeDragQa]::GetForegroundWindow() -ne $window -or
        ($atPoint -ne $window -and [ArcadeDragQa]::GetAncestor($atPoint, 2) -ne $window)) {
      throw 'Refusing to send input outside the QA frame.'
    }
    try {
      if (![ArcadeDragQa]::SetCursorPos($start.X, $start.Y)) { throw 'Cannot position the cursor.' }
      Start-Sleep -Milliseconds 160
      if ([ArcadeDragQa]::GetForegroundWindow() -ne $window) { throw 'Focus changed before drag.' }
      [ArcadeDragQa]::Button(2)
      try {
        Start-Sleep -Milliseconds 160
        foreach ($step in 1..6) {
          if ([ArcadeDragQa]::GetForegroundWindow() -ne $window) { throw 'Focus changed during drag.' }
          if (![ArcadeDragQa]::SetCursorPos(($start.X + 14 * $step), ($start.Y + 9 * $step))) {
            throw 'Cannot move the cursor.'
          }
          Start-Sleep -Milliseconds 50
        }
      } finally {
        [ArcadeDragQa]::Button(4)
      }
      Start-Sleep -Milliseconds 200
      if (![ArcadeDragQa]::GetWindowRect($window, [ref]$after)) { throw 'Cannot read window bounds after drag.' }
      $dx = $after.L - $before.L
      $dy = $after.T - $before.T
      if ([Math]::Abs($dx - 84) -gt 4 -or [Math]::Abs($dy - 54) -gt 4 -or
          ($after.R - $after.L) -ne ($before.R - $before.L) -or
          ($after.B - $after.T) -ne ($before.B - $before.T)) {
        throw "Drag at x=$offset moved the window by ($dx,$dy) or resized it."
      }
      "PASS native frame drag at x=$offset moved ($dx,$dy) physical pixels without resizing."
    } finally {
      if ([ArcadeDragQa]::GetForegroundWindow() -eq $window) {
        [void][ArcadeDragQa]::SetCursorPos($initialCursor.X, $initialCursor.Y)
      }
    }
  }
} finally {
  if (!$app.HasExited) {
    [void]$app.CloseMainWindow()
    [void]$app.WaitForExit(5000)
  }
  [void][ArcadeDragQa]::SetThreadDpiAwarenessContext($dpi)
}
