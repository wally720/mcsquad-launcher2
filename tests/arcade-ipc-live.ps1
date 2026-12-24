param([Parameter(Mandatory)][string]$Output)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class ArcadeLive {
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
}
'@

$repo = Split-Path $PSScriptRoot
$exe = Join-Path $repo 'src-tauri/target/debug/mcsquad-arcade-ipc-qa.exe'
$profile = Join-Path $env:LOCALAPPDATA 'com.mcsquad.launcher.qa-arcade-live'
$settings = Join-Path $profile 'settings.toml'
$serverId = 'AxiosMC-1.21.1'
$log = Join-Path $profile "game/instances/$serverId/logs/latest.log"
$modList = Join-Path $profile "game/instances/$serverId/.mcsquad-neoforge-mods.list"
foreach ($pattern in '^auto_connect\s*=\s*false$', '^launch_detached\s*=\s*false$') {
  if (!(Select-String -LiteralPath $settings -Pattern $pattern -Quiet)) {
    throw 'The QA profile must disable both auto-connect and detached launch.'
  }
}
if (Select-String -LiteralPath $settings -Pattern '^data_directory\s*=' -Quiet) {
  throw 'Use the isolated game directory of the QA profile.'
}
if ((Get-Item -LiteralPath $profile).Attributes -band [IO.FileAttributes]::ReparsePoint) {
  throw 'The QA profile must not be a reparse point.'
}
$previousLog = if (Test-Path -LiteralPath $log) { (Get-Item -LiteralPath $log).LastWriteTimeUtc }
if (Get-Process -Name 'mcsquad-arcade-ipc-qa' -ErrorAction SilentlyContinue) {
  throw 'Close the prior IPC QA launcher before running this test.'
}
$settingsBefore = [IO.File]::ReadAllBytes($settings)
$folder = New-Item -ItemType Directory -Force -Path $Output
$evidence = Join-Path $folder.FullName "p3-$([guid]::NewGuid()).txt"
function Record($line) {
  $line | Tee-Object -FilePath $evidence -Append
}

function Wait-For($seconds, $description, $condition) {
  $timer = [Diagnostics.Stopwatch]::StartNew()
  do {
    $result = & $condition
    if ($result) { return $result }
    Start-Sleep -Milliseconds 250
  } while ($timer.Elapsed.TotalSeconds -lt $seconds)
  throw "Timed out: $description"
}

function Get-Control($pattern, $type = $null) {
  $tree.FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition) |
    Where-Object { $_.Current.Name -match $pattern -and (!$type -or $_.Current.ControlType -eq $type) } | Select-Object -First 1
}

function Keys($key) {
  if ([ArcadeLive]::GetForegroundWindow() -ne $app.MainWindowHandle) {
    throw 'Not sending keys outside the IPC QA window.'
  }
  [Windows.Forms.SendKeys]::SendWait($key)
  Start-Sleep -Milliseconds 200
}

function Game-Processes {
  Get-CimInstance Win32_Process -Filter "ParentProcessId = $($app.Id) AND (Name = 'java.exe' OR Name = 'javaw.exe')" -Property ProcessId |
    ForEach-Object { Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue }
}

$app = Start-Process -FilePath $exe -WindowStyle Hidden -PassThru
try {
  Wait-For 15 'IPC QA window' { $app.Refresh(); $app.MainWindowHandle -ne 0 } | Out-Null
  $tree = [Windows.Automation.AutomationElement]::FromHandle($app.MainWindowHandle)
  $entry = Wait-For 50 'ready intro or original Inicio' {
    Get-Control '^CONTINUAR$|^CAMBIAR SERVIDOR' | Where-Object { $_.Current.IsEnabled }
  }
  if ($entry.Current.Name -eq 'CONTINUAR') {
    $entry.SetFocus()
    Keys '{ENTER}'
  }
  if (!(Select-String -LiteralPath $settings -Pattern "^selected_server\s*=\s*`"$serverId`"$" -Quiet)) {
    throw 'The QA profile must already select the expected NeoForge server.'
  }
  $mods = Wait-For 20 'Mods button on original Inicio' { Get-Control '^MODS$' }
  $mods.SetFocus()
  Keys '{ENTER}'
  $optional = Wait-For 10 'Dynamic FPS optional checkbox' {
    Get-Control '^Dynamic FPS$' ([Windows.Automation.ControlType]::CheckBox)
  }
  $toggle = $optional.GetCurrentPattern([Windows.Automation.TogglePattern]::Pattern)
  if ($toggle.Current.ToggleState -ne [Windows.Automation.ToggleState]::On) {
    throw 'The live QA fixture must start with Dynamic FPS enabled.'
  }
  $optional.SetFocus()
  Keys ' '
  Wait-For 10 'optional choice persisted' {
    Select-String -LiteralPath $settings -Pattern '^"generated\.forgemod:dynamic_fps:.*" = false$' -Quiet
  } | Out-Null
  Keys '{ESC}'
  $play = Wait-For 5 'Play enabled on original Inicio' {
    Get-Control '^JUGAR LISTO PARA INICIAR$' | Where-Object { $_.Current.IsEnabled }
  }
  Record 'Original Inicio loaded; disabled an optional mod through native IPC.'
  $play.SetFocus()
  Keys '{ENTER}'
  Wait-For 10 'Play blocked while launching' {
    !$play.Current.IsEnabled
  } | Out-Null
  Record 'Original Play invoked launch_game and remained disabled while busy.'
  $game = Wait-For 900 'real Minecraft window and fresh NeoForge log' {
    $window = Game-Processes | Where-Object { $_.MainWindowTitle -match '^Minecraft' } | Select-Object -First 1
    if ($window -and (Test-Path -LiteralPath $log) -and
        (Get-Item -LiteralPath $log).LastWriteTimeUtc -ne $previousLog -and
        (Select-String -LiteralPath $log -Pattern 'NeoForge' -Quiet)) { $window }
    elseif ((Get-Control '^JUGAR LISTO PARA INICIAR$').Current.IsEnabled) {
      throw 'Launch returned before a Minecraft window was observed; inspect the safe launcher message.'
    }
  }
  Record 'Child Java opened a Minecraft window; a fresh instance log identifies NeoForge.'
  $coordinates = @(Get-Content -LiteralPath $modList)
  if (!$coordinates.Count -or $coordinates -match '^generated\.forgemod:dynamic_fps:') {
    throw 'Launch mod list did not exclude the disabled optional mod.'
  }
  Record "Launch mod list omitted the disabled optional mod and retained $($coordinates.Count) mods."
  Wait-For 240 'client ready to close' {
    Select-String -LiteralPath $log -Pattern 'Sound engine started|Created: .*minecraft:textures/atlas' -Quiet
  } | Out-Null
  if (!$game.CloseMainWindow()) { throw 'Java window did not receive a normal close request.' }
  Wait-For 120 'launcher confirms successful game exit' {
    Get-Control '^Minecraft se cerró\.$'
  } | Out-Null
  if (Game-Processes) { throw 'Java children are still running.' }
  if (Get-ChildItem -LiteralPath $profile -Directory -Filter 'mcsquad-session-*') {
    throw 'Temporary Minecraft session directory remains.'
  }
  if (!(Select-String -LiteralPath $log -Pattern 'Stopping!' -Quiet)) { throw 'Normal game shutdown not logged.' }
  Record 'Clean exit confirmed by launcher, NeoForge shutdown, no Java child and no session directory.'
} finally {
  if (!$app.HasExited -and !(Game-Processes)) {
    [void]$app.CloseMainWindow()
    [void]$app.WaitForExit(15000)
  }
  if ($app.HasExited -and !(Game-Processes)) {
    [IO.File]::WriteAllBytes($settings, $settingsBefore)
  } else {
    Write-Warning 'QA settings were not restored because the launcher or game is still running.'
  }
}
