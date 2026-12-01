param(
    [string] $PreviousVersion = '2.1.0',
    [string] $Version = '2.2.0'
)

$ErrorActionPreference = 'Stop'

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$cargoApp = Join-Path $repoRoot 'target\release\mark-dawn.exe'
$makensisCandidates = @(
    (Join-Path $env:LOCALAPPDATA 'electron-builder\Cache\nsis\nsis-3.0.4.1\Bin\makensis.exe'),
    (Join-Path $env:ProgramFiles 'NSIS\makensis.exe'),
    (Join-Path ${env:ProgramFiles(x86)} 'NSIS\makensis.exe')
)
$makensis = (Get-Command makensis.exe -ErrorAction SilentlyContinue).Source
if (-not $makensis) {
    $makensis = $makensisCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not (Test-Path $cargoApp)) { throw 'Build the Rust release executable before verifying the installer.' }
if (-not $makensis) { throw 'NSIS was not found. Install NSIS 3.x and make makensis.exe available.' }

$runId = [Guid]::NewGuid().ToString('N')
$tempRoot = [IO.Path]::GetFullPath((Join-Path $env:TEMP "mark-dawn-upgrade-verify-$runId"))
$tempPrefix = [IO.Path]::GetFullPath($env:TEMP).TrimEnd('\') + '\'
if (-not $tempRoot.StartsWith($tempPrefix, [StringComparison]::OrdinalIgnoreCase)) {
    throw "Refusing to use a test path outside the temp directory: $tempRoot"
}
$testInstallDir = Join-Path $env:TEMP "mark-dawn-upgrade-test-$runId"
$outputDir = Join-Path $tempRoot 'setups'
$setupScript = Join-Path $repoRoot 'packaging\mark-dawn.nsi'
$nsisRoot = $repoRoot.Replace('\', '/')
$nsisOutputDir = $outputDir.Replace('\', '/')
$uninstallKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\mark-dawn-upgrade-test-$runId"
$appKey = "HKCU:\Software\mark-dawn-upgrade-test-$runId"
$userDataMarker = Join-Path $tempRoot 'user-data\settings.json'
$desktopShortcut = Join-Path ([Environment]::GetFolderPath('Desktop')) "mark-dawn-upgrade-test-$runId.lnk"

function Build-TestSetup([string] $version) {
    & $makensis '/V3' '/DTEST_BUILD' "/DTEST_ID=$runId" "/DREPO_ROOT=$nsisRoot" "/DOUTPUT_DIR=$nsisOutputDir" "/DAPP_VERSION=$version" $setupScript | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "NSIS test setup build failed with exit code $LASTEXITCODE" }
    return (Join-Path $outputDir "mark-dawn-Setup-$version.exe")
}

function Install-TestSetup([string] $path) {
    $process = Start-Process -FilePath $path -ArgumentList '/S' -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "Silent installer exited with code $($process.ExitCode): $path" }
}

function Assert-DesktopShortcut([string] $installedExe) {
    if (-not (Test-Path -LiteralPath $desktopShortcut)) { throw 'The installer did not create a desktop shortcut.' }
    $shell = New-Object -ComObject WScript.Shell
    $shortcut = $shell.CreateShortcut($desktopShortcut)
    if (-not [string]::Equals($shortcut.TargetPath, $installedExe, [StringComparison]::OrdinalIgnoreCase)) {
        throw "Desktop shortcut target is incorrect: $($shortcut.TargetPath)"
    }
    $expectedIcon = "$installedExe,0"
    if (-not [string]::Equals($shortcut.IconLocation, $expectedIcon, [StringComparison]::OrdinalIgnoreCase)) {
        throw "Desktop shortcut icon is incorrect: $($shortcut.IconLocation)"
    }
}

New-Item -ItemType Directory -Path $outputDir -Force | Out-Null
try {
    $firstSetup = Build-TestSetup $PreviousVersion
    Install-TestSetup $firstSetup

    $installedExe = Join-Path $testInstallDir 'mark-dawn.exe'
    if (-not (Test-Path $installedExe)) { throw "The first installer did not create $installedExe" }
    Assert-DesktopShortcut $installedExe
    $firstVersion = (Get-ItemProperty -LiteralPath $uninstallKey).DisplayVersion
    if ($firstVersion -ne $PreviousVersion) { throw "Expected version $PreviousVersion, got $firstVersion" }

    New-Item -ItemType Directory -Path (Split-Path $userDataMarker) -Force | Out-Null
    Set-Content -LiteralPath $userDataMarker -Value '{"theme":"keep"}' -NoNewline -Encoding UTF8
    $userDataHash = (Get-FileHash -LiteralPath $userDataMarker -Algorithm SHA256).Hash
    Set-Content -LiteralPath $installedExe -Value 'stale previous executable' -NoNewline -Encoding ASCII

    $secondSetup = Build-TestSetup $Version
    Install-TestSetup $secondSetup

    Assert-DesktopShortcut $installedExe
    $sourceHash = (Get-FileHash -LiteralPath $cargoApp -Algorithm SHA256).Hash
    $installedHash = (Get-FileHash -LiteralPath $installedExe -Algorithm SHA256).Hash
    if ($installedHash -ne $sourceHash) { throw 'The update did not replace the previous executable.' }
    $installedVersion = (Get-ItemProperty -LiteralPath $uninstallKey).DisplayVersion
    if ($installedVersion -ne $Version) { throw "Expected version $Version, got $installedVersion" }
    $recordedDir = (Get-ItemProperty -LiteralPath $uninstallKey).InstallLocation
    if (-not [string]::Equals($recordedDir, $testInstallDir, [StringComparison]::OrdinalIgnoreCase)) {
        throw "The update changed its install folder: $recordedDir"
    }
    if (-not (Test-Path $userDataMarker)) { throw 'The update removed data outside the install directory.' }
    if ((Get-FileHash -LiteralPath $userDataMarker -Algorithm SHA256).Hash -ne $userDataHash) {
        throw 'The update changed data outside the install directory.'
    }

    Write-Output "PASS: $PreviousVersion upgraded to $Version in the same install directory."
    Write-Output 'PASS: the update replaced the executable, retained external data, and created the desktop shortcut with the app icon.'
}
finally {
    $uninstaller = Join-Path $testInstallDir 'uninstall.exe'
    if (Test-Path $uninstaller) {
        $cleanup = Start-Process -FilePath $uninstaller -ArgumentList '/S' -Wait -PassThru
        if ($cleanup.ExitCode -ne 0) { Write-Warning "Test app uninstaller exited with code $($cleanup.ExitCode)." }
    }
    foreach ($key in @($uninstallKey, $appKey)) {
        if (Test-Path -LiteralPath $key) { Remove-Item -LiteralPath $key -Recurse -Force }
    }
    $programs = [IO.Path]::GetFullPath([Environment]::GetFolderPath('Programs')).TrimEnd('\') + '\'
    $shortcutDir = Join-Path $programs "mark-dawn-upgrade-test-$runId"
    if (Test-Path -LiteralPath $shortcutDir) {
        $resolvedShortcutDir = [IO.Path]::GetFullPath((Resolve-Path -LiteralPath $shortcutDir).Path)
        if (-not $resolvedShortcutDir.StartsWith($programs, [StringComparison]::OrdinalIgnoreCase)) {
            throw "Refusing to remove a shortcut outside Start Menu: $resolvedShortcutDir"
        }
        Remove-Item -LiteralPath $resolvedShortcutDir -Recurse -Force
    }
    if (Test-Path -LiteralPath $desktopShortcut) { Remove-Item -LiteralPath $desktopShortcut -Force }
    foreach ($key in @("HKCU:\Software\Classes\mark-dawn-upgrade-test-$runId.markdown", "HKCU:\Software\Classes\Applications\mark-dawn-upgrade-test-$runId.exe")) {
        if (Test-Path -LiteralPath $key) { Remove-Item -LiteralPath $key -Recurse -Force }
    }
    foreach ($extension in @('.md', '.markdown')) {
        $openWith = "HKCU:\Software\Classes\$extension\OpenWithProgids"
        if (Test-Path -LiteralPath $openWith) {
            Remove-ItemProperty -LiteralPath $openWith -Name "mark-dawn-upgrade-test-$runId.markdown" -ErrorAction SilentlyContinue
        }
    }
    if (Test-Path -LiteralPath $testInstallDir) {
        $resolvedInstallDir = [IO.Path]::GetFullPath((Resolve-Path -LiteralPath $testInstallDir).Path)
        if (-not $resolvedInstallDir.StartsWith($tempPrefix, [StringComparison]::OrdinalIgnoreCase)) {
            throw "Refusing to remove an install path outside temp: $resolvedInstallDir"
        }
        Remove-Item -LiteralPath $resolvedInstallDir -Recurse -Force
    }
    if (Test-Path -LiteralPath $tempRoot) {
        $resolvedTempRoot = [IO.Path]::GetFullPath((Resolve-Path -LiteralPath $tempRoot).Path)
        if (-not $resolvedTempRoot.StartsWith($tempPrefix, [StringComparison]::OrdinalIgnoreCase)) {
            throw "Refusing to remove a test path outside temp: $resolvedTempRoot"
        }
        Remove-Item -LiteralPath $resolvedTempRoot -Recurse -Force
    }
}
