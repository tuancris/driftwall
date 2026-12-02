; Driftwall Windows installer (NSIS 3).
;
; Built by scripts/build-windows.ps1, or manually:
;   makensis /DVERSION=0.1.0 /DBINARY=..\..\target\release\driftwall.exe /DOUTFILE=..\..\dist\Driftwall-0.1.0-windows-x64-setup.exe installer.nsi
;
; Installs per user (no admin prompt) into %LOCALAPPDATA%\Programs\Driftwall.

Unicode true
SetCompressor /SOLID lzma

!ifndef VERSION
  !error "pass /DVERSION=x.y.z"
!endif
!ifndef BINARY
  !error "pass /DBINARY=path\to\driftwall.exe"
!endif
!ifndef OUTFILE
  !define OUTFILE "Driftwall-${VERSION}-windows-x64-setup.exe"
!endif

!define APP     "Driftwall"
!define EXE     "driftwall.exe"
!define UNINST  "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP}"
!define RUNKEY  "Software\Microsoft\Windows\CurrentVersion\Run"

!include "MUI2.nsh"

Name "${APP} ${VERSION}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\${APP}"
InstallDirRegKey HKCU "${UNINST}" "InstallLocation"
RequestExecutionLevel user
BrandingText "${APP} ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "FileDescription" "${APP} installer"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "MIT License"

!define MUI_ICON   "..\..\assets\icon\driftwall.ico"
!define MUI_UNICON "..\..\assets\icon\driftwall.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Start ${APP} now"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\..\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

; Close a running copy so its exe can be replaced.
!macro StopApp
  nsExec::Exec 'taskkill /F /IM "${EXE}"'
  Sleep 500
!macroend

Section "${APP}" SecMain
  SectionIn RO
  !insertmacro StopApp
  SetOutPath "$INSTDIR"
  File "/oname=${EXE}" "${BINARY}"
  File "..\..\LICENSE"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateShortcut "$SMPROGRAMS\${APP}.lnk" "$INSTDIR\${EXE}"

  WriteRegStr   HKCU "${UNINST}" "DisplayName"     "${APP}"
  WriteRegStr   HKCU "${UNINST}" "DisplayVersion"  "${VERSION}"
  WriteRegStr   HKCU "${UNINST}" "Publisher"       "${APP} contributors"
  WriteRegStr   HKCU "${UNINST}" "DisplayIcon"     "$INSTDIR\${EXE}"
  WriteRegStr   HKCU "${UNINST}" "InstallLocation" "$INSTDIR"
  WriteRegStr   HKCU "${UNINST}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${UNINST}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST}" "NoRepair" 1
SectionEnd

Section "Start with Windows" SecAutostart
  WriteRegStr HKCU "${RUNKEY}" "${APP}" '"$INSTDIR\${EXE}"'
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecMain}      "The Driftwall app."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecAutostart} "Start Driftwall automatically when you sign in."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  !insertmacro StopApp
  Delete "$INSTDIR\${EXE}"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\uninstall.exe"
  RMDir  "$INSTDIR"
  Delete "$SMPROGRAMS\${APP}.lnk"
  DeleteRegValue HKCU "${RUNKEY}" "${APP}"
  DeleteRegKey   HKCU "${UNINST}"
  ; User settings in %APPDATA%\Driftwall are kept on purpose.
SectionEnd
