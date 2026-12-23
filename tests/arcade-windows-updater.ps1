$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$id = [guid]::NewGuid().ToString('N').Substring(0, 12)
$output = Join-Path $repo ".atl/updater-$id"
$key = Join-Path $output 'updater-qa.key'
$config = Join-Path $output 'tauri.conf.json'
$install = Join-Path $output 'installed'
$exe = Join-Path $install 'mcsquad-arcade-updater-qa.exe'
$product = "MCSquad Arcade Updater QA $id"
$knownGoodRef = 'f044f89367b41aaa299611ac4c796d4288cde06b'
$knownGood = Join-Path $output 'known-good'

New-Item -ItemType Directory -Path $output -Force | Out-Null
Push-Location $repo
$oldTarget = $env:CARGO_TARGET_DIR
$oldKey = $env:TAURI_SIGNING_PRIVATE_KEY
$oldPassword = $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD
try {
    if (!$env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = Join-Path $repo 'src-tauri/target' }
    $env:CARGO_TARGET_DIR = [IO.Path]::GetFullPath($env:CARGO_TARGET_DIR)
    $archive = Join-Path $output 'known-good.zip'
    $gitRoot = git rev-parse --show-toplevel
    if ($LASTEXITCODE -ne 0) { throw 'Run QA within the launcher repository.' }
    git -C $gitRoot archive --format=zip --output=$archive $knownGoodRef
    if ($LASTEXITCODE -ne 0) { throw "The launcher history must contain $knownGoodRef." }
    Expand-Archive -LiteralPath $archive -DestinationPath $knownGood
    New-Item -ItemType Junction -Path (Join-Path $knownGood 'node_modules') -Target (Join-Path $repo 'node_modules') | Out-Null

    npm run tauri -- signer generate --ci --write-keys $key --password local-qa-only *> (Join-Path $output 'signer.log')
    if ($LASTEXITCODE -ne 0) { throw 'Could not create a disposable QA signing key.' }
    $settings = Get-Content tests/arcade-port/windows-package.conf.json -Raw | ConvertFrom-Json -AsHashtable
    $settings.identifier = "com.mcsquad.arcade-visual-qa-updater-$id"
    $settings.productName = $product
    $settings.mainBinaryName = 'mcsquad-arcade-updater-qa'
    $windows = Get-Content src-tauri/tauri.windows.conf.json -Raw | ConvertFrom-Json -AsHashtable
    $settings.bundle.windows.allowDowngrades = $windows.bundle.windows.allowDowngrades
    $settings.plugins = @{ updater = @{
        pubkey = (Get-Content "${key}.pub" -Raw).Trim()
        endpoints = @('http://127.0.0.1:8453/latest.json')
        dangerousInsecureTransportProtocol = $true
        windows = @{ installMode = 'quiet' }
    }}
    $env:TAURI_SIGNING_PRIVATE_KEY = $key
    $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = 'local-qa-only'
    foreach ($version in '0.0.0', '0.0.1', '0.0.2') {
        $settings.version = $version
        $settings.bundle.createUpdaterArtifacts = $version -ne '0.0.0'
        $settings | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath $config
        Push-Location $(if ($version -eq '0.0.1') { $repo } else { $knownGood })
        try {
            npm run tauri -- build --debug --bundles nsis --config tests/arcade-port/visual.conf.json --config $config -- --locked *> (Join-Path $output "build-$version.log")
            if ($LASTEXITCODE -ne 0) { throw "Could not build QA NSIS $version; see $output." }
        } finally {
            Pop-Location
        }
    }

    $nsis = Join-Path $env:CARGO_TARGET_DIR 'debug/bundle/nsis'
    $initial = Join-Path $nsis "${product}_0.0.0_x64-setup.exe"
    $update = Join-Path $nsis "${product}_0.0.1_x64-setup.exe"
    $recovery = Join-Path $nsis "${product}_0.0.2_x64-setup.exe"
    $setup = Start-Process -FilePath $initial -ArgumentList '/S', "/D=$install" -WindowStyle Hidden -Wait -PassThru
    if ($setup.ExitCode -ne 0 -or (Get-Item -LiteralPath $exe).VersionInfo.ProductVersion -ne '0.0.0') {
        throw 'Initial QA installation did not yield version 0.0.0.'
    }
    node tests/arcade-p4-visual.mjs $output "-updater-$id" updater $exe $update
    if ($LASTEXITCODE -ne 0) { throw 'WebView2 updater QA failed.' }

    $profile = Join-Path $env:LOCALAPPDATA $settings.identifier
    $expected = Get-Content (Join-Path $output 'expected-profile.json') -Raw | ConvertFrom-Json -AsHashtable
    foreach ($version in '0.0.1', '0.0.2') {
        $deadline = (Get-Date).AddSeconds(90)
        do {
            $installedVersion = (Get-Item -LiteralPath $exe -ErrorAction SilentlyContinue).VersionInfo.ProductVersion
            $restarted = Get-Process mcsquad-arcade-updater-qa -ErrorAction SilentlyContinue |
                Where-Object { $_.Path -eq $exe -and $_.MainWindowHandle -ne 0 } |
                Select-Object -First 1
            $page = $null
            if ($installedVersion -eq $version -and $restarted) {
                try {
                    $page = Invoke-RestMethod 'http://127.0.0.1:8451/json/list' -TimeoutSec 2 |
                        Where-Object { $_.type -eq 'page' -and $_.url -like 'http://tauri.localhost/*' }
                } catch {
                    # WebView2 may not be accepting requests yet.
                }
                if ($page) { break }
            }
            Start-Sleep -Milliseconds 250
        } while ((Get-Date) -lt $deadline)
        if ($installedVersion -ne $version -or !$page) {
            throw "The installed launcher did not upgrade and reopen as $version."
        }
        foreach ($file in $expected.Keys) {
            if ((Get-FileHash -LiteralPath (Join-Path $profile $file)).Hash -ne $expected[$file]) {
                throw "QA profile changed after $version."
            }
        }
        $null = $restarted.CloseMainWindow()
        if (!$restarted.WaitForExit(10000)) { throw "QA launcher $version did not close." }
        "PASS signed NSIS $version reopened; settings, synthetic profile and game options survived."

        if ($version -eq '0.0.1') {
            $older = Start-Process -FilePath $initial -ArgumentList '/S', "/D=$install" -WindowStyle Hidden -Wait -PassThru
            if ($older.ExitCode -eq 0 -or (Get-Item -LiteralPath $exe).VersionInfo.ProductVersion -ne $version) {
                throw 'NSIS did not reject an in-place downgrade.'
            }
            'PASS Windows NSIS: direct downgrade rejected.'
            node tests/arcade-p4-visual.mjs $output "-updater-$id" updater $exe $recovery recovery
            if ($LASTEXITCODE -ne 0) { throw 'WebView2 recovery QA failed.' }
        }
    }
    "PASS forward recovery from source $knownGoodRef. Evidence: $output"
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
