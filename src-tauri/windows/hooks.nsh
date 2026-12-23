; Starts the app once, unseen, so the first real start is as fast as every other one.
!macro NSIS_HOOK_POSTINSTALL
  DetailPrint "Preparing mark-dawn for a fast first start..."
  ExecWait '"$INSTDIR\mark-dawn.exe" --warm-up'
!macroend
