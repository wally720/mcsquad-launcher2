$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$id = [guid]::NewGuid().ToString('N').Substring(0, 12)
$output = Join-Path $repo ".atl/updater-$id"
$key = Join-Path $output 'updater-qa.key'
$config = Join-Path $output 'tauri.conf.json'
$install = Join-Path $output 'installed'
$exe = Join-Path $install 'mcsquad-arcade-updater-qa.exe'
$product = "MCSquad Arcade Updater QA $id"

New-Item -ItemType Directory -Path $output -Force | Out-Null
Push-Location $repo
$oldTarget = $env:CARGO_TARGET_DIR
$oldKey = $env:TAURI_SIGNING_PRIVATE_KEY
$oldPassword = $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD
try {
    if (!$env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = Join-Path $repo 'src-tauri/target' }
    npm run tauri -- signer generate --ci --write-keys $key --password local-qa-only *> (Join-Path $output 'signer.log')
    if ($LASTEXITCODE -ne 0) { throw 'Could not create a disposable QA signing key.' }
    $settings = Get-Content tests/arcade-port/windows-package.conf.json -Raw | ConvertFrom-Json -AsHashtable
    $settings.identifier = "com.mcsquad.arcade-visual-qa-updater-$id"
    $settings.productName = $product
    $settings.mainBinaryName = 'mcsquad-arcade-updater-qa'
    $settings.plugins = @{ updater = @{
        pubkey = (Get-Content "${key}.pub" -Raw).Trim()
        endpoints = @('http://127.0.0.1:8453/latest.json')
        dangerousInsecureTransportProtocol = $true
        windows = @{ installMode = 'quiet' }
    }}
    foreach ($version in '0.0.0', '0.0.1') {
        $settings.version = $version
        $settings.bundle.createUpdaterArtifacts = $version -eq '0.0.1'
        $settings | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath $config
        $env:TAURI_SIGNING_PRIVATE_KEY = $key
        $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = 'local-qa-only'
        npm run tauri -- build --debug --bundles nsis --config tests/arcade-port/visual.conf.json --config $config *> (Join-Path $output "build-$version.log")
        if ($LASTEXITCODE -ne 0) { throw "Could not build QA NSIS $version; see $output." }
    }

    $nsis = Join-Path $env:CARGO_TARGET_DIR 'debug/bundle/nsis'
    $initial = Join-Path $nsis "${product}_0.0.0_x64-setup.exe"
    $update = Join-Path $nsis "${product}_0.0.1_x64-setup.exe"
    $setup = Start-Process -FilePath $initial -ArgumentList '/S', "/D=$install" -WindowStyle Hidden -Wait -PassThru
    if ($setup.ExitCode -ne 0 -or (Get-Item -LiteralPath $exe).VersionInfo.ProductVersion -ne '0.0.0') {
        throw 'Initial QA installation did not yield version 0.0.0.'
    }
    node tests/arcade-p4-visual.mjs $output "-updater-$id" updater $exe $update
    if ($LASTEXITCODE -ne 0) { throw 'WebView2 updater QA failed.' }

    $deadline = (Get-Date).AddSeconds(90)
    do {
        $installedVersion = (Get-Item -LiteralPath $exe -ErrorAction SilentlyContinue).VersionInfo.ProductVersion
        $restarted = Get-Process mcsquad-arcade-updater-qa -ErrorAction SilentlyContinue |
            Where-Object { $_.Path -eq $exe -and $_.MainWindowHandle -ne 0 } |
            Select-Object -First 1
        if ($installedVersion -eq '0.0.1' -and $restarted) { break }
        Start-Sleep -Milliseconds 250
    } while ((Get-Date) -lt $deadline)
    if ($installedVersion -ne '0.0.1' -or !$restarted) {
        throw 'The installed launcher did not upgrade and reopen as 0.0.1.'
    }
    $profile = Join-Path $env:LOCALAPPDATA $settings.identifier
    if (!(Select-String -LiteralPath (Join-Path $profile 'settings.toml') -Quiet -Pattern 'show_intro = false')) {
        throw 'QA launcher settings did not survive the upgrade.'
    }
    "PASS signed NSIS update from 0.0.0 to 0.0.1 in place, with restart and preserved settings. Evidence: $output"
} finally {
    if ($restarted -and !$restarted.HasExited) {
        $null = $restarted.CloseMainWindow()
        $null = $restarted.WaitForExit(10000)
    }
    $env:CARGO_TARGET_DIR = $oldTarget
    $env:TAURI_SIGNING_PRIVATE_KEY = $oldKey
    $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = $oldPassword
    Pop-Location
}
