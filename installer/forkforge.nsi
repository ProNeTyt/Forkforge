Unicode True

!include "MUI2.nsh"

!ifndef APP_VERSION
  !error "Pass APP_VERSION when compiling this installer."
!endif
!ifndef APP_EXE
  !error "Pass APP_EXE when compiling this installer."
!endif
!ifndef APP_LICENSE
  !error "Pass APP_LICENSE when compiling this installer."
!endif
!ifndef OUTPUT_FILE
  !error "Pass OUTPUT_FILE when compiling this installer."
!endif

!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Forkforge"

Name "Forkforge"
Caption "Forkforge ${APP_VERSION} Setup"
OutFile "${OUTPUT_FILE}"
InstallDir "$PROGRAMFILES64\Forkforge"
InstallDirRegKey HKLM "${UNINSTALL_KEY}" "InstallLocation"
RequestExecutionLevel admin

!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\forkforge.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${APP_LICENSE}"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function .onInit
  SetShellVarContext all
  SetRegView 64
FunctionEnd

Function un.onInit
  SetShellVarContext all
  SetRegView 64
FunctionEnd

Section "Forkforge" MainSection
  SetOutPath "$INSTDIR"
  File "${APP_EXE}"

  CreateDirectory "$SMPROGRAMS\Forkforge"
  CreateShortcut "$SMPROGRAMS\Forkforge\Forkforge.lnk" "$INSTDIR\forkforge.exe"

  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "DisplayName" "Forkforge"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "Publisher" "ProNeTyt"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "UninstallString" "$\"$INSTDIR\uninstall.exe$\""
SectionEnd

Section "Uninstall"
  Delete "$SMPROGRAMS\Forkforge\Forkforge.lnk"
  RMDir "$SMPROGRAMS\Forkforge"
  Delete "$INSTDIR\forkforge.exe"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKLM "${UNINSTALL_KEY}"
SectionEnd
