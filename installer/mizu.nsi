; Mizu Windows Installer (NSIS Modern UI 2)
; Per-user install into %LOCALAPPDATA%\Programs\Mizu (matches Mizu's built-in --install path)

Unicode True

!ifndef VERSION
  !define VERSION "1.0.0"
!endif

!define APP_NAME "Mizu"
!define APP_PUBLISHER "Shubz World"
!define APP_URL "https://github.com/theshubzworld/Mizu"
!define APP_EXE "mizu.exe"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mizu"
!define RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"

!include "MUI2.nsh"
!include "FileFunc.nsh"

Name "${APP_NAME} ${VERSION}"
OutFile "..\out\Mizu-Setup-${VERSION}.exe"
InstallDir "$LOCALAPPDATA\Programs\Mizu"
InstallDirRegKey HKCU "${UNINSTALL_KEY}" "InstallLocation"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ShowInstDetails nevershow
ShowUninstDetails nevershow

; Version metadata on installer executable
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP_NAME}"
VIAddVersionKey "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey "FileDescription" "${APP_NAME} Setup (${VERSION})"
VIAddVersionKey "FileVersion" "${VERSION}.0"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Shubz World (based on Smooth, GPL-3.0)"

; Modern UI appearance
!define MUI_ICON "..\crates\shell\res\mizu.ico"
!define MUI_UNICON "..\crates\shell\res\mizu.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Install ${APP_NAME} ${VERSION}"
!define MUI_WELCOMEPAGE_TEXT "Liquid-Glass Dock & Living Desktop for Windows 11.$\r$\n$\r$\nThis wizard will install ${APP_NAME} to your user programs folder (no administrator privileges required). Any existing Smooth settings will be migrated automatically on first launch."
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${APP_NAME}"
!define MUI_FINISHPAGE_LINK "Visit Mizu on GitHub"
!define MUI_FINISHPAGE_LINK_LOCATION "${APP_URL}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "Mizu Desktop Shell (Required)" SecCore
  SectionIn RO

  ; Gracefully ask any running Mizu instance to quit so the taskbar is restored cleanly
  IfFileExists "$INSTDIR\${APP_EXE}" 0 +3
    nsExec::ExecToLog '"$INSTDIR\${APP_EXE}" --quit'
    Sleep 600

  SetOutPath "$INSTDIR"
  File "..\target\release\${APP_EXE}"
  File "..\LICENSE"

  ; Start Menu shortcut
  CreateShortCut "$SMPROGRAMS\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0

  ; Write Uninstaller
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ; Register in Windows Installed Apps (per-user HKCU)
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "URLInfoAbout" "${APP_URL}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${APP_EXE},0"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1

  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" "$0"
SectionEnd

Section "Desktop Shortcut" SecDesktop
  CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0
SectionEnd

Section /o "Start Mizu with Windows" SecStartup
  WriteRegStr HKCU "${RUN_KEY}" "${APP_NAME}" '"$INSTDIR\${APP_EXE}"'
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecCore} "Installs ${APP_NAME} (${APP_EXE}), Start Menu shortcut, and uninstaller."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} "Adds a ${APP_NAME} shortcut to your Desktop."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecStartup} "Automatically starts ${APP_NAME} when you sign in to Windows."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  ; Cleanly stop running Mizu and restore taskbar before removing files
  IfFileExists "$INSTDIR\${APP_EXE}" 0 +3
    nsExec::ExecToLog '"$INSTDIR\${APP_EXE}" --quit'
    Sleep 600

  Delete "$SMPROGRAMS\${APP_NAME}.lnk"
  Delete "$DESKTOP\${APP_NAME}.lnk"
  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  DeleteRegValue HKCU "${RUN_KEY}" "${APP_NAME}"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
SectionEnd
