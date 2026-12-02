Unicode true
RequestExecutionLevel user
ManifestDPIAware true
!include "MUI2.nsh"

!define PRODUCT_KEY "Software\colaace\SoundTrack"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\SoundTrack"
Name "SoundTrack"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\SoundTrack"
InstallDirRegKey HKCU "${PRODUCT_KEY}" ""
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "SoundTrack"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "CompanyName" "colaace"
VIAddVersionKey "FileDescription" "SoundTrack Setup"
VIAddVersionKey "LegalCopyright" "SoundTrack contributors"

!define MUI_ICON "${APP_ICON}"
!define MUI_UNICON "${APP_ICON}"
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_LICENSE "${LICENSE_FILE}"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "SoundTrack"
  SetOutPath "$INSTDIR"
  ClearErrors
  File /oname=soundtrack-desktop.exe "${DESKTOP_EXE}"
  IfErrors 0 +2
    Abort "Close SoundTrack and try the installation again."
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\SoundTrack.lnk" "$INSTDIR\soundtrack-desktop.exe"
  WriteRegStr HKCU "${PRODUCT_KEY}" "" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "SoundTrack"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "colaace"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\soundtrack-desktop.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$\"$INSTDIR$\""
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" "$\"$INSTDIR\uninstall.exe$\""
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" "$\"$INSTDIR\uninstall.exe$\" /S"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "MainBinaryName" "soundtrack-desktop.exe"
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\soundtrack-desktop.exe"
  Delete "$INSTDIR\uninstall.exe"
  Delete "$SMPROGRAMS\SoundTrack.lnk"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegValue HKCU "${PRODUCT_KEY}" ""
  DeleteRegKey /ifempty HKCU "${PRODUCT_KEY}"
  RMDir "$INSTDIR"
SectionEnd
