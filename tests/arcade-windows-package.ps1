param([Parameter(Mandatory)][string]$Installer)

$ErrorActionPreference = 'Stop'
$setup = Get-Item -LiteralPath $Installer
if ($setup.PSIsContainer -or $setup.Name -notmatch '^MCSquad Launcher Arcade Windows QA_[^_]+_x64-setup\.exe$') {
    throw 'Use the x64 NSIS artifact from windows-package.conf.json.'
}

$repo = Split-Path -Parent $PSScriptRoot
$output = Join-Path $repo ".atl/arcade-windows-package-$([guid]::NewGuid().ToString('N'))"
$install = Join-Path $output 'installed'
$profile = Join-Path $env:LOCALAPPDATA 'com.mcsquad.arcade-visual-qa-windows-package'
if (Test-Path -LiteralPath $profile) { throw 'The isolated Windows package QA profile already exists.' }
New-Item -ItemType Directory -Path $output | Out-Null

$uninstaller = Join-Path $install 'uninstall.exe'
Push-Location $repo
try {
    # Suppress shortcuts and keep the unquoted /D argument last.
    $process = Start-Process -FilePath $setup.FullName -ArgumentList '/S', '/NS', "/D=$install" -WindowStyle Hidden -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "NSIS exited with $($process.ExitCode)." }
    $exe = Join-Path $install 'mcsquad-arcade-windows-qa.exe'
    foreach ($file in $exe, $uninstaller) {
        if (!(Test-Path -LiteralPath $file -PathType Leaf)) { throw "Expected installed file missing: $file" }
    }
    'PASS NSIS: Arcade QA installed into a fresh directory without elevation.'
    node tests/arcade-p4-visual.mjs (Join-Path $output 'evidence') -windows-package launch-progress $exe
    if ($LASTEXITCODE -ne 0) { throw "Installed Arcade QA failed ($LASTEXITCODE)." }
} finally {
    Pop-Location
    if (Test-Path -LiteralPath $uninstaller -PathType Leaf) {
        $cleanup = Start-Process -FilePath $uninstaller -ArgumentList '/S' -Wait -PassThru
        if ($cleanup.ExitCode -or (Test-Path -LiteralPath $uninstaller)) { throw "QA uninstall failed: $install" }
    }
}
"Local QA evidence: $output"
