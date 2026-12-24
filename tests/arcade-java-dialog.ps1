param(
  [Parameter(Mandatory)][int]$AppId,
  [string]$Selection,
  [switch]$Mod,
  [switch]$Directory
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
$title = if ($Directory) { 'Seleccionar directorio de datos' } elseif ($Mod) { 'Importar mod local' } else { 'Elegir ejecutable de Java' }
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
  if ($Directory) {
    Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
    $dialog = [Windows.Automation.AutomationElement]::FromHandle($handle)
    $id = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::AutomationIdProperty, '1152')
    $field = $dialog.FindFirst([Windows.Automation.TreeScope]::Descendants, $id)
    if (!$field -or $field.Current.ProcessId -ne $AppId) { throw 'Native folder field was not found.' }
    $edit = [IntPtr]$field.Current.NativeWindowHandle
  } else {
    $field = [ArcadeJavaDialog]::GetDlgItem($handle, 1148)
    if ($field -eq [IntPtr]::Zero) { throw 'Native file name field was not found.' }
    $combo = [ArcadeJavaDialog]::FindWindowEx($field, [IntPtr]::Zero, 'ComboBox', $null)
    if ($combo -eq [IntPtr]::Zero) { throw 'Native file name combo was not found.' }
    $edit = [ArcadeJavaDialog]::FindWindowEx($combo, [IntPtr]::Zero, 'Edit', $null)
  }
  if ($edit -eq [IntPtr]::Zero) { throw 'Native edit field was not found.' }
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
if ($Directory -and $Selection) {
  # The first action navigates. Confirm only after the address bar matches the QA folder.
  $address = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::AutomationIdProperty, '1001')
  do {
    Start-Sleep -Milliseconds 100
    if ([ArcadeJavaDialog]::FindWindow('#32770', $title) -ne $handle) { return }
    $toolbar = $dialog.FindFirst([Windows.Automation.TreeScope]::Descendants, $address)
    if ($toolbar -and $toolbar.Current.ProcessId -eq $AppId -and
        $toolbar.Current.Name.EndsWith($Selection, [StringComparison]::OrdinalIgnoreCase)) {
      if (![ArcadeJavaDialog]::PostMessage($handle, 0x0111, [IntPtr]1, $button)) {
        throw 'Native folder selection was not confirmed.'
      }
      return
    }
  } while ($deadline.Elapsed.TotalSeconds -lt 15)
  throw 'The folder picker did not navigate to the requested QA folder.'
}
