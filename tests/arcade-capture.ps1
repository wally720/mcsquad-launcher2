param(
  [Parameter(Mandatory)] [string]$Output,
  [ValidatePattern('^com\.mcsquad\.arcade-a-qa(?:-[a-z0-9]+)?$')]
  [string]$Profile = 'com.mcsquad.arcade-a-qa'
)

$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA $Profile
if (Test-Path $root) { throw "QA profile already exists: $root" }
$repo = Split-Path $PSScriptRoot
$exe = Join-Path $repo 'src-tauri/target/debug/mcsquad-arcade-qa.exe'
if (!(Test-Path $exe)) { throw 'Build the isolated Arcade QA binary first.' }
$catalogPath = Join-Path $root 'catalog/distribution.json'
New-Item -ItemType Directory -Path (Split-Path $catalogPath) -Force | Out-Null
$catalog = Get-Content "$repo/docs/fixtures/distribution-v1.0.116.sanitized.json" -Raw -Encoding utf8 | ConvertFrom-Json
$server = $catalog.servers[0]
$server.id = 'AxiosMC-1.21.1'
$copy = Get-Content "$PSScriptRoot/arcade-visual-fixture.txt" -Encoding utf8
$server.name = $copy[0]
$server.description = $copy[1]
$alternate = $server | ConvertTo-Json -Depth 100 | ConvertFrom-Json
$alternate.id = 'arcade-qa-alternate'
$alternate.name = 'Servidor alternativo QA'
$alternate.mainServer = $false
$catalog.servers += $alternate
$encoding = [System.Text.UTF8Encoding]::new($false)
[IO.File]::WriteAllText($catalogPath, ($catalog | ConvertTo-Json -Depth 100 -Compress), $encoding)
$id = 'b3a37f0bbcf040748735545b92c062c4'
$accounts = Join-Path $root 'accounts-c758efe5-f006-4e45-9d7c-ace227457a97.json'
[IO.File]::WriteAllText($accounts, (@{profiles=@{$id=@{id=$id;name='ArcadeQA'}};selected=$id} | ConvertTo-Json -Depth 5 -Compress), $encoding)
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=8451'
$env:HTTPS_PROXY = 'http://127.0.0.1:9'

foreach ($state in @('ready', 'unavailable', 'signed-out')) {
  if ($state -eq 'unavailable') { Set-Content "$root/settings.toml" 'selected_server = "missing"' }
  if ($state -eq 'signed-out') {
    Clear-Content "$root/settings.toml"
    Move-Item $accounts "$accounts.disabled"
  }
  $app = Start-Process -FilePath $exe -PassThru
  try {
    Start-Sleep -Seconds 4
    node "$PSScriptRoot/arcade-capture.mjs" http://127.0.0.1:8451 $Output $state
    if ($LASTEXITCODE -ne 0) { throw "Capture failed: $state" }
  } finally {
    if (!$app.HasExited) {
      $null = $app.CloseMainWindow()
      $app.WaitForExit(4000) | Out-Null
    }
  }
  if ($state -eq 'ready' -and (Get-Content "$root/settings.toml" -Raw) -notmatch 'selected_server = "arcade-qa-alternate"') {
    throw 'Native server selection did not persist.'
  }
}
