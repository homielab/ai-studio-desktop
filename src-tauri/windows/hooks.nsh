; Installer hooks (tauri.conf.json > bundle > windows > nsis > installerHooks).
;
; Versions 1.5.x and older were built with Electron and set up by another
; installer: a different folder and a different entry in Windows' app list.
; Their updater runs this installer as
;   setup.exe --updated /S --force-run
; so the hooks remove that install first and start the app when asked to.

; The key electron-builder derives from the app id com.homielab.aistudio.
!define ELECTRON_APP_KEY "Software\bd6d8e10-fdb2-5d1b-b345-5f164f1df582"

!macro NSIS_HOOK_PREINSTALL
  ; Only an install for the current user: one made for all users needs
  ; administrator rights to remove, and stays until the user uninstalls it.
  ReadRegStr $R0 HKCU "${ELECTRON_APP_KEY}" "InstallLocation"
  ${If} $R0 != ""
  ${AndIf} $R0 != $INSTDIR
  ${AndIf} ${FileExists} "$R0\Uninstall ${PRODUCTNAME}.exe"
    ; Run a copy, in place (_?=), so ExecWait waits for it and it can remove
    ; its own folder. It closes the old app if that is still quitting, keeps
    ; the user's data, and leaves the shortcuts for this installer to repoint.
    InitPluginsDir
    CopyFiles /SILENT "$R0\Uninstall ${PRODUCTNAME}.exe" "$PLUGINSDIR\electron-uninstaller.exe"
    ExecWait '"$PLUGINSDIR\electron-uninstaller.exe" /S /KEEP_APP_DATA /currentuser --keep-shortcuts --updated _?=$R0'
    Delete "$PLUGINSDIR\electron-uninstaller.exe"
    SetOutPath $INSTDIR
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; The Electron updater asks for the app to start again with --force-run
  ; (this installer's own flag for that is /R).
  ${If} ${Silent}
    ClearErrors
    ${GetOptions} $CMDLINE "--force-run" $R0
    ${IfNot} ${Errors}
      Exec '"$INSTDIR\${MAINBINARYNAME}.exe"'
    ${EndIf}
  ${EndIf}
!macroend
