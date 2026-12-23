# Temporary: start-up time of the previous build against this one, taking turns on the same machine.
$ErrorActionPreference = 'Stop'
$note = Join-Path $PWD 'src\samples\guide.md'
$old = Join-Path $PWD 'previous\app'
7z x (Get-ChildItem previous\*.exe | Select-Object -First 1).FullName "-o$old" -y | Out-Null
$apps = [ordered]@{ previous = (Join-Path $old 'mark-dawn.exe'); new = (Join-Path $env:LOCALAPPDATA 'mark-dawn\mark-dawn.exe') }
$window = @{ previous = @(); new = @() }
$document = @{ previous = @(); new = @() }
$steps = @()
$timing = Join-Path $PWD 'timing.json'

function Start-Once($name) {
  Remove-Item $timing -ErrorAction SilentlyContinue
  $env:MARK_DAWN_TIMING = $timing
  $clock = [Diagnostics.Stopwatch]::StartNew()
  $app = Start-Process $apps[$name] -ArgumentList "`"$note`"" -PassThru
  $seen = $null; $open = $null
  while (-not $open -and $clock.Elapsed.TotalSeconds -lt 40) {
    $app.Refresh()
    if (-not $seen -and $app.MainWindowHandle -ne 0) { $seen = $clock.ElapsedMilliseconds }
    if ($app.MainWindowTitle -like '*guide.md*') { $open = $clock.ElapsedMilliseconds }
    Start-Sleep -Milliseconds 5
  }
  if (-not $open) { throw "$name did not open the document" }
  Start-Sleep -Milliseconds 1500
  $began = ([DateTimeOffset]$app.StartTime).ToUnixTimeMilliseconds()
  [void]$app.CloseMainWindow()
  if (-not $app.WaitForExit(10000)) { $app.Kill(); $app.WaitForExit() }
  Start-Sleep -Milliseconds 700
  $detail = if (Test-Path $timing) { Get-Content $timing -Raw | ConvertFrom-Json }
  return @{ window = $seen; document = $open; began = $began; detail = $detail }
}
function Median($list) { $sorted = @($list | Sort-Object); return $sorted[[int][math]::Floor($sorted.Count / 2)] }

[void](Start-Once 'previous'); [void](Start-Once 'new')
foreach ($round in 1..10) {
  $order = if ($round % 2) { 'previous', 'new' } else { 'new', 'previous' }
  foreach ($name in $order) {
    $run = Start-Once $name
    $window[$name] += $run.window; $document[$name] += $run.document
    if ($run.detail) {
      $d = $run.detail
      $steps += [pscustomobject]@{
        Program = $d.steps.main - $run.began; Prepare = $d.steps.setup - $d.steps.main; Window = $d.steps.window - $d.steps.setup
        Page = $d.opened - $d.steps.window; Draw = $d.drawn - $d.opened; Total = $d.drawn - $run.began
      }
    }
  }
}
$lines = @('| Median of 10 | Previous | New |', '| --- | --- | --- |',
  "| Window appears | $(Median $window.previous) ms | $(Median $window.new) ms |",
  "| Document open | $(Median $document.previous) ms | $(Median $document.new) ms |",
  "| Document open, all | $(($document.previous | Sort-Object) -join ' ') | $(($document.new | Sort-Object) -join ' ') |", '',
  '| New build, step by step | Median |', '| --- | --- |')
foreach ($part in 'Program', 'Prepare', 'Window', 'Page', 'Draw', 'Total') { $lines += "| Step $part | $([math]::Round((Median $steps.$part))) ms |" }
$lines | Tee-Object -Append $env:GITHUB_STEP_SUMMARY
