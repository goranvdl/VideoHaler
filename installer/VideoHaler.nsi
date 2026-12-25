; Parameters, bestandslijst en versie komen uit scripts/package.ps1.
Unicode true
RequestExecutionLevel user
ManifestDPIAware true
CRCCheck force
SetCompressor /SOLID zlib
!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"
!include "Sections.nsh"
!include "${PAYLOAD}\files.nsh"

Name "${PRODUCT}"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\${PRODUCT}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=1033 "ProductName" "${PRODUCT}"
VIAddVersionKey /LANG=1033 "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "FileVersion" "${VERSION}.0"
VIAddVersionKey /LANG=1033 "FileDescription" "${PRODUCT} setup"
VIAddVersionKey /LANG=1033 "LegalCopyright" "© 2026 goranvdl · VideoHaler GPLv3"
!define MUI_ICON "${PAYLOAD}\${PRODUCT}.ico"
!define MUI_UNICON "${PAYLOAD}\${PRODUCT}.ico"
!ifdef SIGNTOOL
  !uninstfinalize '"${SIGNTOOL}" sign /sha1 ${CERT} /fd SHA256 /tr "${TSA}" /td SHA256 "%1"' = 0
!endif

!define MUI_ABORTWARNING
!define MUI_COMPONENTSPAGE_NODESC
!ifdef PUBLIC_SETUP
  !define MUI_COMPONENTSPAGE_TEXT_TOP "After setup, choose English or Nederlands. Install all four tools in one click from GitHub (about 187 MB) or use a local folder."
!endif
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!ifdef PUBLIC_SETUP
  !define MUI_FINISHPAGE_TEXT "${PRODUCT} is installed. On first launch, choose English or Nederlands and click $\"Install all tools$\" to finish setup. You can also use a local folder."
!endif
!define MUI_FINISHPAGE_RUN "$INSTDIR\${PRODUCT}.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${PRODUCT}"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_COMPONENTS
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Dutch"

LangString CloseFirst ${LANG_ENGLISH} "Close ${PRODUCT} and try again."
LangString CloseFirst ${LANG_DUTCH} "Sluit ${PRODUCT} eerst normaal af en probeer het opnieuw."
LangString RemoveApp ${LANG_ENGLISH} "Uninstall ${PRODUCT}"
LangString RemoveApp ${LANG_DUTCH} "${PRODUCT} verwijderen"
LangString RemovePrefs ${LANG_ENGLISH} "Also delete my settings"
LangString RemovePrefs ${LANG_DUTCH} "Ook mijn voorkeuren wissen"

!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT}"
!define TESTKEY "Software\${PRODUCT}InstallerTest"
Var key
Var start
Var desk
Var data
Var stage
Var lock
Var testRoot

; Dezelfde mutex als de GUI. Houd de start geblokkeerd gedurende de bestandswissel.
!macro LockApp
  retry:
  System::Call 'kernel32::CreateMutexW(p0,i0,w "Local\${PRODUCT}")p.r0 ?e'
  Pop $1
  ${If} $0 == 0
  ${OrIf} $1 == 183
    System::Call 'kernel32::CloseHandle(p r0)'
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(CloseFirst)" /SD IDCANCEL IDRETRY retry
    SetErrorLevel 32
    Quit
  ${EndIf}
  StrCpy $lock $0
!macroend

!macro Paths
  SetShellVarContext current
  SetRegView 64
  StrCpy $key "${UNKEY}"
  StrCpy $start "$SMPROGRAMS"
  StrCpy $desk "$DESKTOP"
  StrCpy $data "$LOCALAPPDATA\${PRODUCT}"
!macroend

!macro TestPaths
  StrCpy $key "${TESTKEY}"
  StrCpy $start "$testRoot\start"
  StrCpy $desk "$testRoot\desktop"
  StrCpy $data "$testRoot\data"
!macroend

!macro BackupAndReplace item
  ${If} ${FileExists} "$INSTDIR\${item}"
    ClearErrors
    Rename "$INSTDIR\${item}" "$stage\old\${item}"
    IfErrors rollback
  ${EndIf}
  ClearErrors
  Rename "$stage\${item}" "$INSTDIR\${item}"
  IfErrors rollback
!macroend

!macro Restore item
  ; Pas na volledige uitpakking wordt gewisseld. Ontbreekt het bestand in
  ; de stagingmap, dan is precies dat nieuwe bestand al geplaatst.
  IfFileExists "$stage\${item}" +2 0
  Delete "$INSTDIR\${item}"
  IfFileExists "$stage\old\${item}" 0 +2
  Rename "$stage\old\${item}" "$INSTDIR\${item}"
!macroend

!macro RemoveOld item
  Delete "$stage\old\${item}"
!macroend

!macro RemoveNew item
  Delete "$stage\${item}"
!macroend

!macro UninstallFile item
  IfFileExists "$INSTDIR\${item}" 0 +2
  Delete "$INSTDIR\${item}"
!macroend

!macro CheckDirectory path fail
  System::Call 'kernel32::GetFileAttributesW(w "${path}")i.r0'
  ${If} $0 != -1
    IntOp $0 $0 & 0x410
    IntCmp $0 16 +2 0 0
    Goto ${fail}
  ${EndIf}
!macroend

Function CleanStage
  !insertmacro ForEveryFile RemoveNew
  RMDir "$stage\tools"
  RMDir "$stage\licenses"
  RMDir "$stage\old\tools"
  RMDir "$stage\old\licenses"
  RMDir "$stage\old"
  RMDir "$stage"
FunctionEnd

!ifdef PUBLIC_SETUP
Section "${PRODUCT} and licenses" Main
!else
Section "${PRODUCT} and tools" Main
!endif
  SectionIn RO
  !insertmacro LockApp
  !insertmacro CheckDirectory "$INSTDIR" bad
  !insertmacro CheckDirectory "$INSTDIR\tools" bad
  !insertmacro CheckDirectory "$INSTDIR\licenses" bad
  ; Verander een bestaande map met vreemde inhoud nooit in een installatie.
  ReadRegStr $0 HKCU "$key" "InstallLocation"
  ${If} $0 != "$INSTDIR"
  ${AndIf} ${FileExists} "$INSTDIR\*.*"
    Goto bad
  ${EndIf}
  ClearErrors
  CreateDirectory "$INSTDIR"
  GetTempFileName $stage "$INSTDIR"
  IfErrors bad
  Delete "$stage"
  CreateDirectory "$stage"
  CreateDirectory "$stage\tools"
  CreateDirectory "$stage\licenses"
  CreateDirectory "$stage\old\tools"
  CreateDirectory "$stage\old\licenses"
  IfErrors bad
  ClearErrors
  SetOverwrite try
  SetOutPath "$stage"
  !insertmacro ExtractPayload
  WriteUninstaller "$stage\Uninstall.exe"
  SetOutPath "$INSTDIR"
  IfErrors prepareFailed
  CreateDirectory "$INSTDIR\tools"
  CreateDirectory "$INSTDIR\licenses"
  IfErrors prepareFailed
  !insertmacro ForEveryFile BackupAndReplace
  ClearErrors
  WriteRegStr HKCU "$key" "DisplayName" "${PRODUCT}"
  WriteRegStr HKCU "$key" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "$key" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "$key" "DisplayIcon" '"$INSTDIR\${PRODUCT}.exe",0'
  WriteRegStr HKCU "$key" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "$key" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "$key" "EstimatedSize" ${SIZE_KB}
  WriteRegDWORD HKCU "$key" "NoModify" 1
  WriteRegDWORD HKCU "$key" "NoRepair" 1
  CreateDirectory "$start"
  CreateShortcut "$start\${PRODUCT}.lnk" "$INSTDIR\${PRODUCT}.exe"
  IfErrors rollback
  !insertmacro ForEveryFile RemoveOld
  Call CleanStage
  Goto done

  rollback:
    !insertmacro ForEveryFile Restore
  prepareFailed:
    Call CleanStage
  bad:
    MessageBox MB_OK|MB_ICONSTOP "Installation failed. Check the destination folder and available disk space, then close any open files and try again." /SD IDOK
    SetErrorLevel 5
    Quit
  done:
SectionEnd

Section /o "Create a desktop shortcut" DesktopShortcut
  CreateDirectory "$desk"
  CreateShortcut "$desk\${PRODUCT}.lnk" "$INSTDIR\${PRODUCT}.exe"
  WriteRegDWORD HKCU "$key" "DesktopShortcut" 1
SectionEnd

Section -Finish
  System::Call 'kernel32::CloseHandle(p $lock)'
SectionEnd

Function .onInit
  StrCpy $LANGUAGE ${LANG_ENGLISH}
  !insertmacro Paths
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP|MB_OK "This version requires 64-bit Windows." /SD IDOK
    SetErrorLevel 10
    Quit
  ${EndIf}
  ; Negeer /D. Alleen een expliciet gemarkeerde, geïsoleerde proefmap mag afwijken.
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\${PRODUCT}"
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/TESTDIR=" $testRoot
  ${IfNot} ${Errors}
    GetFullPathName $testRoot "$testRoot"
    ${IfNot} ${FileExists} "$testRoot\.videohaler-installtest"
      SetErrorLevel 11
      Quit
    ${EndIf}
    !insertmacro TestPaths
    StrCpy $INSTDIR "$testRoot\program"
  ${EndIf}
  ReadRegDWORD $0 HKCU "$key" "DesktopShortcut"
  ${If} $0 == 1
    !insertmacro SelectSection ${DesktopShortcut}
  ${EndIf}
FunctionEnd

Function un.onInit
  StrCpy $LANGUAGE ${LANG_ENGLISH}
  !insertmacro Paths
  ReadRegStr $0 HKCU "${TESTKEY}" "InstallLocation"
  ${If} $0 == "$INSTDIR"
    GetFullPathName $testRoot "$INSTDIR\.."
    ${IfNot} ${FileExists} "$testRoot\.videohaler-installtest"
      Goto unsafe
    ${EndIf}
    !insertmacro TestPaths
  ${ElseIf} $INSTDIR != "$LOCALAPPDATA\Programs\${PRODUCT}"
    Goto unsafe
  ${EndIf}
  ReadRegStr $0 HKCU "$key" "InstallLocation"
  StrCmp $0 "$INSTDIR" 0 unsafe
  !insertmacro CheckDirectory "$INSTDIR" unsafe
  !insertmacro CheckDirectory "$INSTDIR\tools" unsafe
  !insertmacro CheckDirectory "$INSTDIR\licenses" unsafe
  ; Settings::save schrijft de taal als tweede eigenschap in UTF-8 (ASCII-regel).
  ; Lees alleen het begin van onze eigen instellingen en gebruik anders Engels.
  FileOpen $1 "$data\settings.json" r
  IfErrors ready
  StrCpy $2 6
  readLanguage:
    ClearErrors
    FileRead $1 $3
    IfErrors closeSettings
    StrCpy $3 $3 18
    StrCmp $3 '  "language": "nl"' dutch
    IntOp $2 $2 - 1
    IntCmp $2 0 closeSettings closeSettings readLanguage
  dutch:
    StrCpy $LANGUAGE ${LANG_DUTCH}
  closeSettings:
    FileClose $1
  ready:
  Return
  unsafe:
    SetErrorLevel 11
    Quit
FunctionEnd

Section "un.$(RemoveApp)" un.Main
  SectionIn RO
  !insertmacro LockApp
  SetOutPath "$TEMP"
  ClearErrors
  !insertmacro ForRemoval UninstallFile
  IfErrors 0 +3
    SetErrorLevel 5
    Quit
  Delete "$start\${PRODUCT}.lnk"
  ReadRegDWORD $0 HKCU "$key" "DesktopShortcut"
  ${If} $0 == 1
    Delete "$desk\${PRODUCT}.lnk"
  ${EndIf}
  DeleteRegKey HKCU "$key"
  RMDir "$INSTDIR\tools"
  RMDir "$INSTDIR\licenses"
  RMDir "$INSTDIR"
SectionEnd

Section /o "un.$(RemovePrefs)"
  !insertmacro CheckDirectory "$data" skipData
  Delete "$data\settings.json"
  RMDir "$data"
  skipData:
SectionEnd
