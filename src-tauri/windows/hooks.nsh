; mark-dawn 1.0 and 2.x were installed for all users under this fixed key. This version is
; installed per user, so it has to replace them itself to count as an update.
!define OLD_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\b8f40be2-c04d-580c-98d2-3835b353afe0"

; Double-clicking the installer over an installed 3.x just updates it: progress, done, app opens again.
Var UpdatedInPlace
!define MUI_CUSTOMFUNCTION_GUIINIT UpdateInPlace
!macro NSIS_HOOK_PREFINISHPAGE
  Function UpdateInPlace
    Push $0
    ReadRegStr $0 SHCTX "${UNINSTKEY}" "DisplayVersion"
    ${If} $0 != ""
      StrCpy $UpdateMode 1
      StrCpy $PassiveMode 1
      StrCpy $UpdatedInPlace 1
    ${EndIf}
    Pop $0
  FunctionEnd
!macroend

; Leaves the path of the old uninstaller in $R0, or nothing when there is no old version.
!macro FIND_OLD_VERSION
  SetRegView 64
  ReadRegStr $R0 HKLM "${OLD_KEY}" "UninstallString"
  SetRegView lastused
  ${If} $R0 != ""
    ; "C:\...\uninstall.exe" /allusers -> C:\...\uninstall.exe
    StrCpy $R1 $R0 1
    ${If} $R1 == '"'
      StrCpy $R0 $R0 "" 1
    ${EndIf}
    StrCpy $R1 0
    ${Do}
      StrCpy $R2 $R0 1 $R1
      ${If} $R2 == '"'
      ${OrIf} $R2 == ""
        ${ExitDo}
      ${EndIf}
      IntOp $R1 $R1 + 1
    ${Loop}
    StrCpy $R0 $R0 $R1
  ${EndIf}
!macroend

; Before anything changes: if the old version is open, ask to close it, so unsaved work is not lost.
!macro NSIS_HOOK_PREINSTALL
  !insertmacro FIND_OLD_VERSION
  ${If} $R0 != ""
    ${GetParent} "$R0" $R5
    !insertmacro CheckIfAppIsRunning "$R5\mark-dawn.exe" "${PRODUCTNAME}"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; The new version is in place at this point, so nobody is left without the app if this step is refused.
  !insertmacro FIND_OLD_VERSION
  ${If} $R0 != ""
    DetailPrint "Replacing the previous version of mark-dawn..."
    SetShellVarContext all
    StrCpy $R3 ""
    ${If} ${FileExists} "$DESKTOP\mark-dawn.lnk"
      StrCpy $R3 1
    ${EndIf}
    SetShellVarContext current

    StrCpy $R4 ""
    ; It lives in Program Files, so Windows asks for permission once.
    ${If} ${FileExists} "$R0"
      ClearErrors
      ExecShellWait "runas" "$R0" "/S /allusers" SW_HIDE
      ${If} ${Errors}
        StrCpy $R4 1
      ${EndIf}
    ${EndIf}
    ; The old uninstaller continues from a temporary copy; wait for it to finish.
    StrCpy $R1 0
    ${Do}
      SetRegView 64
      ReadRegStr $R2 HKLM "${OLD_KEY}" "UninstallString"
      SetRegView lastused
      ${If} $R2 == ""
      ${OrIf} $R4 == 1
      ${OrIf} $R1 >= 120
        ${ExitDo}
      ${EndIf}
      Sleep 500
      IntOp $R1 $R1 + 1
    ${Loop}

    SetRegView 64
    ReadRegStr $R2 HKLM "${OLD_KEY}" "UninstallString"
    SetRegView lastused
    ${If} $R2 != ""
      MessageBox MB_ICONINFORMATION|MB_OK "The new mark-dawn is installed, but the previous version could not be removed. You can remove it in Windows Settings > Apps." /SD IDOK
    ${EndIf}
    ${If} $R3 == 1
      Call CreateOrUpdateDesktopShortcut
    ${EndIf}
  ${EndIf}

  ; Files that were set to open with the previous version now open with this one.
  WriteRegStr HKCU "Software\Classes\mark-dawn.markdown" "" "Markdown document"
  WriteRegStr HKCU "Software\Classes\mark-dawn.markdown\DefaultIcon" "" "$INSTDIR\mark-dawn.exe,0"
  WriteRegStr HKCU "Software\Classes\mark-dawn.markdown\shell\open\command" "" '"$INSTDIR\mark-dawn.exe" "%1"'
  WriteRegStr HKCU "Software\Classes\Applications\mark-dawn.exe\shell\open\command" "" '"$INSTDIR\mark-dawn.exe" "%1"'
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0x0000, p 0, p 0)'

  ; Starts the app once, unseen, so the first real start is as fast as every other one.
  DetailPrint "Preparing mark-dawn for a fast first start..."
  ExecWait '"$INSTDIR\mark-dawn.exe" --warm-up'
  ${If} $UpdatedInPlace == 1
    Exec '"$INSTDIR\mark-dawn.exe"'
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    DeleteRegKey HKCU "Software\Classes\mark-dawn.markdown"
    DeleteRegKey HKCU "Software\Classes\Applications\mark-dawn.exe"
    System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0x0000, p 0, p 0)'
  ${EndIf}
!macroend
