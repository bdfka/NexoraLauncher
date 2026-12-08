!macro NSIS_HOOK_POSTINSTALL
  ; Put a Nexora shortcut on the current user's desktop after installation.
  CreateShortCut "$DESKTOP\NexoraLauncher.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; Remove the desktop shortcut when NexoraLauncher is uninstalled.
  Delete "$DESKTOP\NexoraLauncher.lnk"
!macroend
