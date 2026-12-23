# Installs the published 2.2.2 the way a user has it, then runs the new installer over it. Used by the Windows workflow.
$ErrorActionPreference = 'Stop'
$oldKey = 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\b8f40be2-c04d-580c-98d2-3835b353afe0'
$newKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\mark-dawn'
$oldExe = Join-Path $env:ProgramFiles 'mark-dawn\mark-dawn.exe'
$newExe = Join-Path $env:LOCALAPPDATA 'mark-dawn\mark-dawn.exe'
$setup = Get-ChildItem 'src-tauri\target\release\bundle\nsis\*.exe' | Select-Object -First 1
function Assert($ok, $what) { if (-not $ok) { throw "Update check failed: $what" }; "PASS  $what" }
function Command-Of($id) { (Get-ItemProperty "HKCU:\Software\Classes\$id\shell\open\command" -ErrorAction SilentlyContinue).'(default)' }

$old = Get-ChildItem 'previous\*.exe' | Select-Object -First 1
Start-Process $old.FullName -ArgumentList '/S' -Wait
Assert ((Test-Path $oldKey) -and (Test-Path $oldExe)) '2.2.2 is installed'

# What a 2.2.2 user has: settings, a note, and .md files set to open with the old program.
$note = Join-Path $env:USERPROFILE 'my-note.md'
[IO.File]::WriteAllText($note, "# یادداشت من`n`nسلام از mark-dawn قدیمی.`n")
$folder = Join-Path $env:APPDATA 'markdawn\mark-dawn\config'
[void](New-Item -ItemType Directory -Force $folder)
@{ language = 'persian'; theme = 'midnight'; auto_theme = $false; dark = $true; recent_files = @($note) } | ConvertTo-Json | Set-Content -Encoding utf8NoBOM (Join-Path $folder 'settings.json')
[void](New-Item -Force 'HKCU:\Software\Classes\mark-dawn.markdown\shell\open\command' -Value "`"$oldExe`" `"%1`"")

$running = Start-Process $oldExe -PassThru
Start-Sleep -Seconds 3
Start-Process $setup.FullName -ArgumentList '/S' -Wait
Assert ($running.HasExited) 'the open old version was closed first'
Assert (-not (Test-Path $oldKey)) 'the old version is gone from the installed apps'
Assert (-not (Test-Path (Split-Path $oldExe))) 'the old program and its folder are removed'
Assert (Test-Path $newExe) 'the new version is installed'
$entries = @(Get-ChildItem 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall', 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' |
  Where-Object { $_.GetValue('DisplayName') -like 'mark-dawn*' })
Assert ($entries.Count -eq 1) "Windows lists exactly one mark-dawn (found $($entries.Count))"
Assert ((Command-Of 'mark-dawn.markdown') -like "*$newExe*") 'files set to open with the old version open with the new one'
$links = @(Get-ChildItem "$env:PUBLIC\Desktop", "$env:USERPROFILE\Desktop" -Filter 'mark-dawn*.lnk' -ErrorAction SilentlyContinue)
Assert ($links.Count -eq 1) "one desktop shortcut (found $($links.Count))"
Assert ((New-Object -ComObject WScript.Shell).CreateShortcut($links[0].FullName).TargetPath -eq $newExe) 'and it starts the new version'
Assert (Test-Path $note) 'documents are untouched'

function Save-Screen($name) {
  Add-Type -AssemblyName System.Windows.Forms, System.Drawing
  $area = [Windows.Forms.Screen]::PrimaryScreen.Bounds
  $image = New-Object Drawing.Bitmap $area.Width, $area.Height
  [Drawing.Graphics]::FromImage($image).CopyFromScreen($area.Location, [Drawing.Point]::Empty, $area.Size)
  $image.Save((Join-Path (New-Item -ItemType Directory -Force 'windows-screenshots') "$name.png"))
}
$app = Start-Process $newExe -PassThru
Start-Sleep -Seconds 4
Save-Screen 'updated-from-2.2.2'
$session = Get-Content (Join-Path $env:APPDATA 'com.markdawn.app\session.json') -Raw -ErrorAction SilentlyContinue
[void]$app.CloseMainWindow(); [void]$app.WaitForExit(10000)
$session = Get-Content (Join-Path $env:APPDATA 'com.markdawn.app\session.json') -Raw | ConvertFrom-Json
Assert ($session.theme -eq 'dark') 'the theme came over'
Assert ($session.recent -contains $note) 'the recent files came over'

# The next update runs like a double-click: no questions, then the app opens by itself.
Set-ItemProperty $newKey DisplayVersion '3.0.0'
$update = Start-Process $setup.FullName -PassThru
$clock = [Diagnostics.Stopwatch]::StartNew()
$welcome = $false
while (-not $update.HasExited -and $clock.Elapsed.TotalSeconds -lt 60) {
  if ($clock.Elapsed.TotalSeconds -gt 3 -and -not $welcome) { Save-Screen 'updating-3x'; $welcome = $true }
  Start-Sleep -Milliseconds 300
}
Assert $update.HasExited 'updating 3.x needs no clicks'
Start-Sleep -Seconds 3
$open = Get-Process mark-dawn -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 }
Assert ($open) 'the updated app opens by itself'
Assert ((Get-ItemProperty $newKey).DisplayVersion -eq $setup.Name.Split('_')[1]) 'the version number is updated'
Assert (@(Get-ChildItem "$env:PUBLIC\Desktop", "$env:USERPROFILE\Desktop" -Filter 'mark-dawn*.lnk' -ErrorAction SilentlyContinue).Count -eq 1) 'still one desktop shortcut'
$open | ForEach-Object { [void]$_.CloseMainWindow(); [void]$_.WaitForExit(10000) }

# Someone who already removed 2.2.2 by hand still has its leftover entry; that is cleaned up too.
[void](New-Item -Force $oldKey); Set-ItemProperty $oldKey UninstallString "`"$env:ProgramFiles\mark-dawn\uninstall.exe`" /allusers"; Set-ItemProperty $oldKey DisplayName 'mark-dawn'
Start-Process $setup.FullName -ArgumentList '/S' -Wait
Assert (-not (Test-Path $oldKey)) 'a leftover entry of 2.2.2 is cleaned up'
"| Update from 2.2.2 and over 3.x | works |" | Set-Content update-result.txt
