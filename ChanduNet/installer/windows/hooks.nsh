; Stops running components before files are replaced or removed.
!macro ChanduNetStop
  IfFileExists "$INSTDIR\chandunet-core.exe" 0 +4
    nsExec::Exec '"$INSTDIR\chandunet-core.exe" --stop'
    Pop $0
    Sleep 2000
  nsExec::Exec 'taskkill /F /IM chandunet-host.exe'
  Pop $0
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro ChanduNetStop
!macroend

; Removes ChanduNet's own registrations. User data in %LOCALAPPDATA%\ChanduNet is kept.
!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec '"$INSTDIR\chandunet-core.exe" --remove-autostart'
  Pop $0
  !insertmacro ChanduNetStop
  nsExec::Exec 'powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$INSTDIR\scripts\unregister-native-host.ps1"'
  Pop $0
  nsExec::Exec 'schtasks /Delete /TN "ChanduNet Core" /F'
  Pop $0
!macroend
