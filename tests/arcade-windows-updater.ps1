param([switch]$Preview)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$id = [guid]::NewGuid().ToString('N').Substring(0, 12)
$output = Join-Path $repo ".atl/updater-$id"
$key = Join-Path $output 'updater-qa.key'
$config = Join-Path $output 'tauri.conf.json'
$install = Join-Path $output 'installed'
$exe = Join-Path $install 'mcsquad-arcade-updater-qa.exe'
$product = "MCSquad Arcade Updater QA $id"
$knownGoodRef = 'e9a64eda218db477c36c21fe44c9ed9abb23d67e'
$knownGood = Join-Path $output 'known-good'
$candidate = if ($Preview) { '0.0.1-1' } else { '0.0.1' }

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

    cmd /c "npm run tauri -- signer generate --ci --write-keys `"$key`" --password local-qa-only >nul 2>&1"
    if ($LASTEXITCODE -ne 0) { throw 'Could not create a disposable QA signing key.' }
    $settings = Get-Content tests/arcade-port/windows-package.conf.json -Raw | ConvertFrom-Json
    $settings.identifier = "com.mcsquad.arcade-visual-qa-updater-$id"
    $settings.productName = $product
    $settings.mainBinaryName = 'mcsquad-arcade-updater-qa'
    $settings | Add-Member -NotePropertyName version -NotePropertyValue '0.0.0'
    $settings.bundle | Add-Member -NotePropertyName createUpdaterArtifacts -NotePropertyValue $false
    $settings | Add-Member -NotePropertyName plugins -NotePropertyValue @{ mcsquadUpdates = @{
        prereleaseEndpoint = 'http://127.0.0.1:8453/prerelease.json'
    }; updater = @{
        pubkey = (Get-Content "${key}.pub" -Raw).Trim()
        endpoints = @('http://127.0.0.1:8453/latest.json')
        dangerousInsecureTransportProtocol = $true
        windows = @{ installMode = 'quiet' }
    }}
    $env:TAURI_SIGNING_PRIVATE_KEY = $key
    $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = 'local-qa-only'
    foreach ($version in '0.0.0', $candidate, '0.0.2') {
        $settings.version = $version
        $settings.bundle.createUpdaterArtifacts = $version -ne '0.0.0'
        $settings | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath $config -Encoding ascii
        Push-Location $(if ($version -eq $candidate) { $repo } else { $knownGood })
        try {
            cmd /c "npm run tauri -- build --debug --bundles nsis --config `"$config`" -- --locked >`"$output/build-$version.log`" 2>&1"
            if ($LASTEXITCODE -ne 0) { throw "Could not build QA NSIS $version; see $output." }
        } finally {
            Pop-Location
        }
    }

    $nsis = Join-Path $env:CARGO_TARGET_DIR 'debug/bundle/nsis'
    $initial = Join-Path $nsis "${product}_0.0.0_x64-setup.exe"
    $update = Join-Path $nsis "${product}_${candidate}_x64-setup.exe"
    $recovery = Join-Path $nsis "${product}_0.0.2_x64-setup.exe"
    $setup = Start-Process -FilePath $initial -ArgumentList '/S', '/NS', "/D=$install" -WindowStyle Hidden -Wait -PassThru
    if ($setup.ExitCode -ne 0 -or (Get-Item -LiteralPath $exe).VersionInfo.ProductVersion -ne '0.0.0') {
        throw 'Initial QA installation did not yield version 0.0.0.'
    }
    node tests/arcade-p4-visual.mjs $output "-updater-$id" updater $exe $update install $candidate
    if ($LASTEXITCODE -ne 0) { throw 'WebView2 updater QA failed.' }

    $profile = Join-Path $env:LOCALAPPDATA $settings.identifier
    $expected = Get-Content (Join-Path $output 'expected-profile.json') -Raw | ConvertFrom-Json
    foreach ($version in $candidate, '0.0.2') {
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
        foreach ($file in $expected.PSObject.Properties) {
            if ((Get-FileHash -LiteralPath (Join-Path $profile $file.Name)).Hash -ne $file.Value) {
                throw "QA profile changed after $version."
            }
        }
        $null = $restarted.CloseMainWindow()
        if (!$restarted.WaitForExit(10000)) { throw "QA launcher $version did not close." }
        "PASS signed NSIS $version reopened; settings, synthetic profile and game options survived."

        if ($version -eq $candidate) {
            $older = Start-Process -FilePath $initial -ArgumentList '/S', '/NS', "/D=$install" -WindowStyle Hidden -Wait -PassThru
            if ($older.ExitCode -eq 0 -or (Get-Item -LiteralPath $exe).VersionInfo.ProductVersion -ne $version) {
                throw 'NSIS did not reject an in-place downgrade.'
            }
            'PASS Windows NSIS: direct downgrade rejected.'
            node tests/arcade-p4-visual.mjs $output "-updater-$id" updater $exe $recovery recovery $candidate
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
    $uninstaller = Join-Path $install 'uninstall.exe'
    if (Test-Path -LiteralPath $uninstaller -PathType Leaf) {
        $cleanup = Start-Process -FilePath $uninstaller -ArgumentList '/S' -Wait -PassThru
        if ($cleanup.ExitCode -or (Test-Path -LiteralPath $uninstaller)) { throw "QA uninstall failed: $install" }
    }
}
