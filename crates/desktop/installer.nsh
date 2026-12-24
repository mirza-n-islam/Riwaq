; The wallpaper service keeps running after the window closes, and Windows won't replace or delete a running program.
!macro NSIS_HOOK_PREINSTALL
  nsis_tauri_utils::KillProcessCurrentUser "riwaq-service.exe"
  Pop $0
  Sleep 300
!macroend

; Tells Windows that the pictures of programs changed, so an icon remembered from an older version is read again.
!macro NSIS_HOOK_POSTINSTALL
  System::Call "shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsis_tauri_utils::KillProcessCurrentUser "riwaq-service.exe"
  Pop $0
  Sleep 300
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Riwaq"
!macroend
