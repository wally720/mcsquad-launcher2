param([Parameter(Mandatory)][string]$Exe)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class ArcadeFrameWindow {
  [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr window);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr window);
  [DllImport("user32.dll")] public static extern bool ShowWindowAsync(IntPtr window, int command);
}
'@

$path = (Resolve-Path -LiteralPath $Exe).Path
if ((Split-Path -Leaf $path) -ne 'mcsquad-arcade-frame-qa.exe') {
  throw 'Use the isolated Arcade frame QA binary.'
}

function Wait-For($condition, $description) {
  $timer = [Diagnostics.Stopwatch]::StartNew()
  do {
    $value = & $condition
    if ($value) { return $value }
    Start-Sleep -Milliseconds 100
  } while ($timer.Elapsed.TotalSeconds -lt 12)
  throw "Timed out: $description"
}

function Invoke-Control([string]$name) {
  $control = Wait-For {
    $tree.FindFirst(
      [Windows.Automation.TreeScope]::Descendants,
      [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty, $name)
    )
  } $name
  $control.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
}

$app = Start-Process -FilePath $path -ArgumentList '--preview-startup-error' -PassThru
try {
  $window = Wait-For { $app.Refresh(); if ($app.MainWindowHandle -ne 0) { $app.MainWindowHandle } } 'window handle'
  $tree = [Windows.Automation.AutomationElement]::FromHandle($window)
  Invoke-Control 'Maximizar'
  Wait-For { [ArcadeFrameWindow]::IsZoomed($window) } 'maximize' | Out-Null
  Invoke-Control 'Restaurar'
  Wait-For { ![ArcadeFrameWindow]::IsZoomed($window) } 'restore' | Out-Null
  [void][ArcadeFrameWindow]::ShowWindowAsync($window, 3) # SW_MAXIMIZE
  Wait-For { [ArcadeFrameWindow]::IsZoomed($window) } 'external maximize' | Out-Null
  Invoke-Control 'Restaurar'
  Wait-For { ![ArcadeFrameWindow]::IsZoomed($window) } 'restore after external maximize' | Out-Null
  Invoke-Control 'Minimizar'
  Wait-For { [ArcadeFrameWindow]::IsIconic($window) } 'minimize' | Out-Null
  [void][ArcadeFrameWindow]::ShowWindowAsync($window, 9) # SW_RESTORE
  Wait-For { ![ArcadeFrameWindow]::IsIconic($window) } 'restore from taskbar state' | Out-Null
  Invoke-Control 'Cerrar ventana'
  if (!$app.WaitForExit(5000) -or $app.ExitCode -ne 0) { throw 'Launcher did not close cleanly.' }
  'PASS Arcade frame: maximize, restore, minimize and clean close.'
} finally {
  if (!$app.HasExited) {
    [void][ArcadeFrameWindow]::ShowWindowAsync($window, 9)
    [void]$app.CloseMainWindow()
    [void]$app.WaitForExit(5000)
  }
}
