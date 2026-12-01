$ErrorActionPreference = 'Stop'

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
$nsisCandidates = @(
    (Join-Path $env:LOCALAPPDATA 'electron-builder\Cache\nsis\nsis-3.0.4.1\Bin\makensis.exe'),
    (Join-Path $env:ProgramFiles 'NSIS\makensis.exe'),
    (Join-Path ${env:ProgramFiles(x86)} 'NSIS\makensis.exe')
)
$makensis = (Get-Command makensis.exe -ErrorAction SilentlyContinue).Source
if (-not $makensis) {
    $makensis = $nsisCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not (Test-Path $cargo)) {
    throw "Cargo was not found at $cargo. Install the stable Rust toolchain first."
}
if (-not $makensis) {
    throw 'NSIS was not found. Install NSIS 3.x and make makensis.exe available.'
}

$manifest = Get-Content (Join-Path $repoRoot 'Cargo.toml') -Raw
$versionMatch = [regex]::Match($manifest, '(?m)^version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"\s*$')
if (-not $versionMatch.Success) {
    throw 'Cargo.toml must define a three-part package version, such as 2.0.0.'
}
$version = $versionMatch.Groups[1].Value
$outputDir = Join-Path $repoRoot 'artifacts\windows'
New-Item -ItemType Directory -Path $outputDir -Force | Out-Null

Push-Location $repoRoot
try {
    & $cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed with exit code $LASTEXITCODE" }

    $nsisRoot = $repoRoot.Replace('\', '/')
    $nsisOutput = $outputDir.Replace('\', '/')
    & $makensis '/V3' "/DREPO_ROOT=$nsisRoot" "/DOUTPUT_DIR=$nsisOutput" "/DAPP_VERSION=$version" (Join-Path $repoRoot 'packaging\mark-dawn.nsi')
    if ($LASTEXITCODE -ne 0) { throw "makensis failed with exit code $LASTEXITCODE" }
}
finally {
    Pop-Location
}

$installer = Join-Path $outputDir "mark-dawn-Setup-$version.exe"
if (-not (Test-Path $installer)) {
    throw "NSIS completed without producing $installer"
}
Get-Item $installer | Select-Object FullName, Length, LastWriteTime
