param([Parameter(Mandatory)][string]$Output)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Drawing.Common, System.Windows.Forms
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class ArcadeQaWindow {
  [StructLayout(LayoutKind.Sequential)] public struct Rect { public int L,T,R,B; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out Rect rect);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdc, uint flags);
  [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hwnd, uint msg, IntPtr wParam, IntPtr lParam);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
}
'@

function Save-WebView($window, $viewport, $file) {
  $rect = New-Object ArcadeQaWindow+Rect
  $hwnd = [IntPtr]$window.Current.NativeWindowHandle
  if (![ArcadeQaWindow]::GetWindowRect($hwnd, [ref]$rect)) { throw 'Window bounds unavailable.' }
  $bitmap = [Drawing.Bitmap]::new(($rect.R - $rect.L), ($rect.B - $rect.T))
  try {
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    try {
      $dc = $graphics.GetHdc()
      try {
        if (![ArcadeQaWindow]::PrintWindow($hwnd, $dc, 2)) { throw 'Window capture failed.' }
      } finally { $graphics.ReleaseHdc($dc) }
    } finally { $graphics.Dispose() }
    $crop = [Drawing.Rectangle]::new(($viewport.X - $rect.L), ($viewport.Y - $rect.T), 1225, 690)
    $shot = $bitmap.Clone($crop, $bitmap.PixelFormat)
    try { $shot.Save($file, [Drawing.Imaging.ImageFormat]::Png) }
    finally { $shot.Dispose() }
  } finally { $bitmap.Dispose() }
}

function Find-Name($window, $name) {
  $filter = [Windows.Automation.PropertyCondition]::new(
    [Windows.Automation.AutomationElement]::NameProperty, $name
  )
  $window.FindFirst([Windows.Automation.TreeScope]::Descendants, $filter)
}

function Send-QaKey($window, $key) {
  if ([ArcadeQaWindow]::GetForegroundWindow() -ne [IntPtr]$window.Current.NativeWindowHandle) {
    throw 'Not sending a key outside the QA window.'
  }
  [Windows.Forms.SendKeys]::SendWait($key)
  Start-Sleep -Milliseconds 200
}

$exe = Join-Path (Split-Path $PSScriptRoot) 'src-tauri/target/debug/mcsquad-arcade-port-qa.exe'
if (!(Test-Path -LiteralPath $exe)) { throw 'Build with both arcade-port QA configs first.' }
$out = (New-Item -ItemType Directory -Force -Path $Output).FullName
$baseline = @(22, 420, 936, 84)
$scope = [Windows.Automation.TreeScope]
$condition = [Windows.Automation.Condition]::TrueCondition
$priorDpi = [ArcadeQaWindow]::SetThreadDpiAwarenessContext([IntPtr](-4))
$priorArgs = $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS
$priorProfile = $env:WEBVIEW2_USER_DATA_FOLDER
try {
  foreach ($motion in 'no-preference', 'reduce') {
    $reduced = $motion -eq 'reduce'
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = if ($reduced) {
      '--force-prefers-reduced-motion'
    } else { '--force-prefers-no-reduced-motion' }
    $env:WEBVIEW2_USER_DATA_FOLDER = Join-Path $out "profile-$([guid]::NewGuid())"
    $app = Start-Process -FilePath $exe -WindowStyle Hidden -PassThru
    $windows = @()
    try {
      # shortcut: bounded startup wait for three local windows, use readiness polling on slower CI.
      Start-Sleep -Seconds 4
      $processFilter = [Windows.Automation.PropertyCondition]::new(
        [Windows.Automation.AutomationElement]::ProcessIdProperty, $app.Id
      )
      $windows = @([Windows.Automation.AutomationElement]::RootElement.FindAll($scope::Children, $processFilter))
      foreach ($state in 'ready', 'unavailable', 'signed-out') {
        $window = $windows | Where-Object { $_.Current.Name -eq "Arcade port QA: ${state}" }
        if (!$window) { throw "Missing QA window: $state" }
        $tree = @($window.FindAll($scope::Descendants, $condition))
        $document = $tree | Where-Object { $_.Current.AutomationId -eq 'RootWebArea' }
        $mode = if ($reduced) { 'Movimiento reducido' } else { 'Movimiento normal' }
        if ($document.Current.Name -notlike "*$mode") { throw "Renderer did not report $mode" }
        $viewport = $document.Current.BoundingRectangle
        if ($viewport.Width -ne 1225 -or $viewport.Height -ne 690) {
          throw "Expected a 1225 × 690 viewport at 125%, got $viewport"
        }
        $nodes = $tree | ForEach-Object { $_.Current }
        $names = $nodes.Name
        $play = $nodes | Where-Object { $_.Name -match '^JUGAR ' }
        $geometry = $null
        if ($state -eq 'signed-out') {
          if ($play -or 'Sin sesión de prueba.' -notin $names -or 'MCSQUAD NETWORK' -in $names) {
            throw 'Signed-out state must not expose Arcade under the sign-in status.'
          }
        } else {
          if (!$play -or $play.IsEnabled -ne ($state -eq 'ready') -or 'MCSQUAD NETWORK' -notin $names) {
            throw "Wrong Play or footer state: $state"
          }
          $box = $play.BoundingRectangle
          $geometry = @(($box.X - $viewport.X) / 1.25; ($box.Y - $viewport.Y) / 1.25; $box.Width / 1.25; $box.Height / 1.25)
          for ($i = 0; $i -lt 4; $i++) {
            if ([math]::Abs($geometry[$i] - $baseline[$i]) -gt 1) { throw "Play bounds: $geometry" }
          }
          if ($state -eq 'ready') {
            foreach ($text in 'AXIOSMC — UN MUNDO POR CONSTRUIR', '1.21.1', '5.1', 'AxiosMC-1.21.1') {
              if ($text -notin $names) { throw "Missing synthetic data: $text" }
            }
          } elseif ('Sin servidor' -notin $names) { throw 'Missing empty server state.' }
        }
        Save-WebView $window $viewport (Join-Path $out "${state}-${motion}.png")
        "$state / $motion : Play [$geometry]"
        if ($state -eq 'ready') {
          $theme = Find-Name $window 'Cambiar tema. Tema actual: Overworld Daybreak'
          (Find-Name $window 'INICIO').SetFocus()
          for ($tab = 0; $tab -lt 3 -and !$theme.Current.HasKeyboardFocus; $tab++) {
            Send-QaKey $window '{TAB}'
          }
          if (!$theme.Current.HasKeyboardFocus) { throw 'Tab did not reach Tema.' }
          Send-QaKey $window '{ENTER}'
          $focused = [Windows.Automation.AutomationElement]::FocusedElement
          if ($focused.Current.Name -notlike 'Overworld Daybreak*') { throw 'Opening theme did not focus the current option.' }
          Send-QaKey $window '{ESC}'
          $returned = [Windows.Automation.AutomationElement]::FocusedElement.Current.Name
          if ($returned -ne 'Cambiar tema. Tema actual: Overworld Daybreak') {
            throw "Closing theme did not restore focus: $returned"
          }
          'Theme dialog: initial focus and focus return verified.'
        }
      }
    } finally {
      foreach ($window in $windows) {
        try {
          $handle = $window.Current.NativeWindowHandle
          if ($handle) { [void][ArcadeQaWindow]::PostMessage([IntPtr]$handle, 16, [IntPtr]::Zero, [IntPtr]::Zero) }
        } catch [Windows.Automation.ElementNotAvailableException] {}
      }
      if (!$app.HasExited -and !$app.WaitForExit(3000)) {
        # The multi-window runner may leave its own process alive after closing the last HWND.
        Write-Warning 'Stopping the isolated QA process after its windows closed.'
        Stop-Process -InputObject $app
      }
    }
  }
} finally {
  $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = $priorArgs
  $env:WEBVIEW2_USER_DATA_FOLDER = $priorProfile
  [void][ArcadeQaWindow]::SetThreadDpiAwarenessContext($priorDpi)
}
