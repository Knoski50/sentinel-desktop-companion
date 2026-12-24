Unicode true
RequestExecutionLevel user
Name "Sentinel 0.3.4"
OutFile "dist\Sentinel-Setup-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\Sentinel"
!define MUI_ICON "assets\Sentinel.ico"
!define MUI_UNICON "assets\Sentinel.ico"
!include MUI2.nsh
!include LogicLib.nsh
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\Sentinel.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE English
!define Key "Software\Microsoft\Windows\CurrentVersion\Uninstall\Sentinel"
!define RunKey "Software\Microsoft\Windows\CurrentVersion\Run"
!macro CloseApp
 FindWindow $0 "SentinelEmblem" "Sentinel"
 ${If} $0 != 0
 SendMessage $0 0x10 0 0 /TIMEOUT=2000
 StrCpy $1 80
 ${Do}
 Sleep 100
 FindWindow $0 "SentinelEmblem" "Sentinel"
 IntOp $1 $1 - 1
 ${If} $1 == 0
 MessageBox MB_OK "Close Sentinel and retry."
 Abort
 ${EndIf}
 ${LoopUntil} $0 == 0
 ${EndIf}
!macroend
Section "Sentinel (required)"
 SectionIn RO
 !insertmacro CloseApp
 SetOutPath "$INSTDIR"
 File /oname=Sentinel.new "dist\Sentinel.exe"
 Delete "$INSTDIR\Sentinel.old"
 IfFileExists "$INSTDIR\Sentinel.exe" 0 install
 ClearErrors
 Rename "$INSTDIR\Sentinel.exe" "$INSTDIR\Sentinel.old"
 IfErrors fail
install:
 ClearErrors
 Rename "$INSTDIR\Sentinel.new" "$INSTDIR\Sentinel.exe"
 IfErrors 0 done
 Rename "$INSTDIR\Sentinel.old" "$INSTDIR\Sentinel.exe"
fail:
 Abort "Could not replace Sentinel."
done:
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 WriteRegStr HKCU "${Key}" "DisplayName" "Sentinel"
 WriteRegStr HKCU ${Key} "DisplayIcon" "$INSTDIR\Sentinel.exe,0"
 WriteRegStr HKCU "${Key}" "DisplayVersion" "0.3.4"
 WriteRegStr HKCU "${Key}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
 CreateShortcut "$SMPROGRAMS\Sentinel.lnk" "$INSTDIR\Sentinel.exe" "" "$INSTDIR\Sentinel.exe" 0
SectionEnd
Section /o "Desktop shortcut"
 CreateShortcut "$DESKTOP\Sentinel.lnk" "$INSTDIR\Sentinel.exe" "" "$INSTDIR\Sentinel.exe" 0
SectionEnd
Section /o "Launch at sign-in"
 WriteRegStr HKCU "${RunKey}" "SentinelEmblem" '"$INSTDIR\Sentinel.exe"'
SectionEnd
Section "Uninstall"
 !insertmacro CloseApp
 Delete "$SMPROGRAMS\Sentinel.lnk"
 Delete "$DESKTOP\Sentinel.lnk"
 Delete "$INSTDIR\Sentinel.exe"
 Delete "$INSTDIR\Sentinel.old"
 Delete "$INSTDIR\Sentinel.exe.previous"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir "$INSTDIR"
 DeleteRegKey HKCU "${Key}"
 ReadRegStr $0 HKCU "${RunKey}" "SentinelEmblem"
 ${If} $0 == '"$INSTDIR\Sentinel.exe"'
 DeleteRegValue HKCU "${RunKey}" "SentinelEmblem"
 ${EndIf}
 MessageBox MB_YESNO|MB_DEFBUTTON1 "Keep Sentinel preferences?" IDYES keep
 Delete "$LOCALAPPDATA\Sentinel\emblem.json"
 Delete "$LOCALAPPDATA\Sentinel\emblem.json.previous"
 Delete "$LOCALAPPDATA\Sentinel\events.log"
keep:
SectionEnd
