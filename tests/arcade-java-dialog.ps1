param(
  [Parameter(Mandatory)][int]$AppId,
  [string]$Selection,
  [switch]$Mod
)

$ErrorActionPreference = 'Stop'
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class ArcadeJavaDialog {
  [DllImport("user32.dll", CharSet = CharSet.Unicode)]
  public static extern IntPtr FindWindow(string className, string title);
  [DllImport("user32.dll")]
  public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
  [DllImport("user32.dll")]
  public static extern bool PostMessage(IntPtr window, uint message, IntPtr wParam, IntPtr lParam);
  [DllImport("user32.dll")]
  public static extern IntPtr GetDlgItem(IntPtr dialog, int id);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)]
  public static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string className, string title);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)]
  public static extern IntPtr SendMessage(IntPtr window, uint message, IntPtr wParam, string text);
}
'@

$application = Get-Process -Id $AppId
if ($application.ProcessName -ne 'mcsquad-arcade-visual-qa') { throw 'Expected isolated QA launcher.' }
$deadline = [Diagnostics.Stopwatch]::StartNew()
$title = if ($Mod) { 'Importar mod local' } else { 'Elegir ejecutable de Java' }
do {
  $handle = [ArcadeJavaDialog]::FindWindow('#32770', $title)
  if ($handle -ne [IntPtr]::Zero) {
    [uint32]$owner = 0
    [void][ArcadeJavaDialog]::GetWindowThreadProcessId($handle, [ref]$owner)
    if ($owner -eq $AppId) { break }
    $handle = [IntPtr]::Zero
  }
  Start-Sleep -Milliseconds 100
} while ($deadline.Elapsed.TotalSeconds -lt 12)
if ($handle -eq [IntPtr]::Zero) { throw 'Native file picker was not found.' }

if ($Selection) {
  $field = [ArcadeJavaDialog]::GetDlgItem($handle, 1148)
  $combo = [ArcadeJavaDialog]::FindWindowEx($field, [IntPtr]::Zero, 'ComboBox', $null)
  $edit = [ArcadeJavaDialog]::FindWindowEx($combo, [IntPtr]::Zero, 'Edit', $null)
  if ($field -eq [IntPtr]::Zero -or $combo -eq [IntPtr]::Zero -or $edit -eq [IntPtr]::Zero) {
    throw 'Native file name field was not found.'
  }
  if ([ArcadeJavaDialog]::SendMessage($edit, 0x000C, [IntPtr]::Zero, $Selection) -eq [IntPtr]::Zero) {
    throw 'Native file name could not be set.'
  }
  $action = 1
} else {
  $action = 2
}
$button = [ArcadeJavaDialog]::GetDlgItem($handle, $action)
if ($button -eq [IntPtr]::Zero) { throw 'Native dialog action was not found.' }
# The common dialog handles WM_COMMAND with the button's native control ID.
if (-not [ArcadeJavaDialog]::PostMessage($handle, 0x0111, [IntPtr]$action, $button)) {
  throw 'Native dialog action could not be delivered.'
}
