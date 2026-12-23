# Opens the built app like a person would, times it, and keeps a screenshot. Used by the Windows workflow.
$ErrorActionPreference = 'Stop'
$samples = Join-Path $PWD 'src\samples'

function Wait-Title($process, $text, $seconds = 40) {
  $clock = [Diagnostics.Stopwatch]::StartNew()
  while ($clock.Elapsed.TotalSeconds -lt $seconds) {
    $process.Refresh()
    if ($process.HasExited) { throw "The app closed with code $($process.ExitCode)" }
    if ($process.MainWindowTitle -like "*$text*") { return $clock.ElapsedMilliseconds }
    Start-Sleep -Milliseconds 20
  }
  throw "No '$text' after $seconds s. Title: '$($process.MainWindowTitle)'"
}

# Install silently, then test the installed copy rather than the build output.
$setup = Get-ChildItem 'src-tauri\target\release\bundle\nsis\*.exe' | Select-Object -First 1
Start-Process $setup.FullName -ArgumentList '/S' -Wait
$exe = Join-Path $env:LOCALAPPDATA 'mark-dawn\mark-dawn.exe'
if (-not (Test-Path $exe)) { throw "Not installed at $exe" }

$times = foreach ($run in 1..3) {
  $app = Start-Process $exe -ArgumentList "`"$samples\mixed.md`"" -PassThru
  Wait-Title $app 'mixed.md'
  if ($run -lt 3) {
    Start-Sleep -Seconds 2
    [void]$app.CloseMainWindow()
    if (-not $app.WaitForExit(10000)) { throw 'The app did not close.' }
  }
}

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$shots = New-Item -ItemType Directory -Force 'windows-screenshots'
function Save-Screen($name) {
  $area = [Windows.Forms.Screen]::PrimaryScreen.Bounds
  $image = New-Object Drawing.Bitmap $area.Width, $area.Height
  [Drawing.Graphics]::FromImage($image).CopyFromScreen($area.Location, [Drawing.Point]::Empty, $area.Size)
  $image.Save((Join-Path $shots "$name.png"))
}
Start-Sleep -Seconds 3
Save-Screen 'read'

# Another program changes the open file: the page must follow by itself.
$note = Join-Path $samples 'mixed.md'
[IO.File]::WriteAllText($note, "# Changed by another program`n`n" + [IO.File]::ReadAllText($note))
Start-Sleep -Seconds 4
Save-Screen 'refreshed'

# Type and save with the keyboard only, then read the file back. Clicking is the fallback that tells us which part failed.
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Native {
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
}
'@
function Try-Typing($word) {
  [Windows.Forms.SendKeys]::SendWait('^e')
  Start-Sleep -Seconds 3
  [Windows.Forms.SendKeys]::SendWait($word)
  Start-Sleep -Seconds 1
  Save-Screen "edit-$word"
  [Windows.Forms.SendKeys]::SendWait('^s')
  Start-Sleep -Seconds 2
  return [IO.File]::ReadAllText($note).Contains($word)
}
$app.Refresh()
[void](New-Object -ComObject WScript.Shell).AppActivate($app.Id)
[void][Native]::SetForegroundWindow($app.MainWindowHandle)
Start-Sleep -Seconds 1
$front = [Native]::GetForegroundWindow() -eq $app.MainWindowHandle
$typing = 'keyboard only'
if (-not (Try-Typing 'typed')) {
  $area = [Windows.Forms.Screen]::PrimaryScreen.WorkingArea
  [void][Native]::SetCursorPos($area.Width / 2, $area.Height / 2)
  foreach ($flag in 2, 4) { [Native]::mouse_event($flag, 0, 0, 0, [UIntPtr]::Zero) }
  Start-Sleep -Seconds 1
  if (-not (Try-Typing 'clicked')) {
    # F11 is recognised differently, so this shows whether any key arrives at all.
    [Windows.Forms.SendKeys]::SendWait('{F11}'); Start-Sleep -Seconds 2; Save-Screen 'after-f11'
    throw "Typing and saving failed even after a click. In front: $front" }
  $typing = "only after a click (in front: $front)"
}

# The editor must scroll: the top and the end of the document have to look different.
[Windows.Forms.SendKeys]::SendWait('^{HOME}')
Start-Sleep -Seconds 1
Save-Screen 'editor-top'
[Windows.Forms.SendKeys]::SendWait('^{END}')
Start-Sleep -Seconds 1
Save-Screen 'editor-end'
$top = [Drawing.Bitmap]::FromFile((Join-Path $shots 'editor-top.png'))
$end = [Drawing.Bitmap]::FromFile((Join-Path $shots 'editor-end.png'))
$checked = 0; $different = 0
for ($x = [int]($top.Width * 0.2); $x -lt $top.Width * 0.8; $x += 4) {
  for ($y = [int]($top.Height * 0.25); $y -lt $top.Height * 0.8; $y += 4) {
    $checked++
    if ($top.GetPixel($x, $y) -ne $end.GetPixel($x, $y)) { $different++ }
  }
}
$top.Dispose(); $end.Dispose()
$changed = [math]::Round(100 * $different / $checked, 1)
if ($changed -lt 2) { throw "The editor did not scroll: only $changed % of the page changed." }

# The look on real Windows: Settings, the snap layout chooser over the maximise button, and maximising with it.
[Windows.Forms.SendKeys]::SendWait('^,')
Start-Sleep -Seconds 2
Save-Screen 'settings'
[Windows.Forms.SendKeys]::SendWait('{ESC}')
Start-Sleep -Seconds 1
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Frame {
  [StructLayout(LayoutKind.Sequential)] public struct Box { public int Left, Top, Right, Bottom; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out Box b);
  [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr h);
  [DllImport("user32.dll")] public static extern int GetDpiForWindow(IntPtr h);
}
'@
$box = New-Object Frame+Box
[void][Frame]::GetWindowRect($app.MainWindowHandle, [ref]$box)
$scale = [Frame]::GetDpiForWindow($app.MainWindowHandle) / 96
$x = [int]($box.Right - 69 * $scale); $y = [int]($box.Top + 17 * $scale)
# The app is in its dark look here, so the frame and the page must be dark: white means the backdrop is missing.
Save-Screen 'frame'
$frame = [Drawing.Bitmap]::FromFile((Join-Path $shots 'frame.png'))
$middle = [int](($box.Left + $box.Right) / 2)
$bright = @(($middle, ($box.Top + 6)), ($middle, ($box.Bottom - 6)), (($box.Left + 30), ($box.Top + 300)) | ForEach-Object { [int](255 * $frame.GetPixel([int]$_[0], [int]$_[1]).GetBrightness()) })
$frame.Dispose()
if (($bright | Measure-Object -Maximum).Maximum -gt 110) { throw "The window is not dark: brightness $($bright -join ', ') of 255" }
# The menu over text, to see that glass hides what is behind it. The interface is Persian here, so it sits on the left.
[void][Native]::SetCursorPos([int]($box.Left + 25 * $scale), [int]($box.Top + 24 * $scale)); Start-Sleep -Milliseconds 300
foreach ($flag in 2, 4) { [Native]::mouse_event($flag, 0, 0, 0, [UIntPtr]::Zero) }
Start-Sleep -Seconds 1
Save-Screen 'menu'
[Windows.Forms.SendKeys]::SendWait('{ESC}')
[void][Native]::SetCursorPos($x - 200, $y + 200); Start-Sleep -Milliseconds 300
[void][Native]::SetCursorPos($x, $y); Start-Sleep -Seconds 2
Save-Screen 'snap-layouts'
[Windows.Forms.SendKeys]::SendWait('{ESC}'); Start-Sleep -Seconds 1
foreach ($flag in 2, 4) { [Native]::mouse_event($flag, 0, 0, 0, [UIntPtr]::Zero) }
Start-Sleep -Seconds 2
Save-Screen 'maximised'
if (-not [Frame]::IsZoomed($app.MainWindowHandle)) { throw 'The maximise button does not work.' }
$buttons = 'work'

# A second launch must reuse the open window.
Start-Process $exe -ArgumentList "`"$samples\guide.md`""
[void](Wait-Title $app 'guide.md')
Start-Sleep -Seconds 1
$count = @(Get-Process mark-dawn).Count
if ($count -ne 1) { throw "Expected one app process, found $count" }

$size = [math]::Round($setup.Length / 1MB, 1)
@"
| Check | Result |
| --- | --- |
| Installer size | $size MB |
| Document open, first start | $($times[0]) ms |
| Document open, next starts | $($times[1]) ms, $($times[2]) ms |
| Typing and saving | $typing |
| Editor scrolls to the end | yes ($changed % of the page changed) |
| Window buttons | $buttons |
| Backdrop brightness (dark look) | $($bright -join ', ') of 255 |
| Second file opens in the same window | yes |
$(Get-Content update-result.txt -ErrorAction SilentlyContinue)
"@ | Tee-Object -Append $env:GITHUB_STEP_SUMMARY
Stop-Process $app
