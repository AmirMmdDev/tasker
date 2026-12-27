Unicode true
!include MUI2.nsh
!include nsDialogs.nsh
!include LogicLib.nsh
!include x64.nsh
!include WinVer.nsh
!ifndef APP_VERSION
!define APP_VERSION "2.0.0"
!endif
Name "Tasker ${APP_VERSION}"
VIProductVersion "${APP_VERSION}.0"
VIAddVersionKey "ProductName" "Tasker"
VIAddVersionKey "FileDescription" "Tasker Installer"
VIAddVersionKey "FileVersion" "${APP_VERSION}"
VIAddVersionKey "ProductVersion" "${APP_VERSION}"
!ifndef TASKER_EXE
!define TASKER_EXE "..\target\release\tasker.exe"
!endif
OutFile "Tasker-${APP_VERSION}-Setup-x64.exe"
SetCompressor /SOLID lzma
InstallDir "$LOCALAPPDATA\Programs\Tasker"
RequestExecutionLevel user
Var Icon
Var Box
!define MUI_ICON app.ico
!define MUI_UNICON app.ico
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
Page custom IconPage IconLeave
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\tasker.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "Tasker requires 64-bit Windows 10 or 11." /SD IDOK
    Abort
  ${EndIf}
  ${IfNot} ${AtLeastWin10}
    MessageBox MB_OK|MB_ICONSTOP "Tasker requires Windows 10 or 11." /SD IDOK
    Abort
  ${EndIf}
  SetRegView 32
  ReadRegStr $0 HKLM "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
    ReadRegStr $0 HKCU "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${EndIf}
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
    MessageBox MB_OK|MB_ICONSTOP "Microsoft Edge WebView2 Runtime is required. Install the Evergreen Runtime from https://developer.microsoft.com/microsoft-edge/webview2/ and run Tasker Setup again." /SD IDOK
    Abort
  ${EndIf}
  SetRegView 32
  ReadRegStr $1 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Tasker" "InstallLocation"
  ${If} $1 != ""
    StrCpy $INSTDIR $1
  ${EndIf}
FunctionEnd
Function IconPage
  nsDialogs::Create 1018
  Pop $0
  ${NSD_CreateLabel} 0 0 100% 24u "Shortcut icon (.ico). Leave empty to use the default icon."
  Pop $0
  ${NSD_CreateFileRequest} 0 30u 78% 13u "$Icon"
  Pop $Box
  ${NSD_CreateBrowseButton} 80% 30u 20% 13u "Browse..."
  Pop $0
  ${NSD_OnClick} $0 Browse
  nsDialogs::Show
FunctionEnd
Function Browse
  nsDialogs::SelectFileDialog open "" "Icon files|*.ico"
  Pop $0
  ${If} $0 != ""
    ${NSD_SetText} $Box $0
  ${EndIf}
FunctionEnd
Function IconLeave
  ${NSD_GetText} $Box $Icon
FunctionEnd
Section
  SetOutPath $INSTDIR
  File /oname=tasker.exe "${TASKER_EXE}"
  File WebView2Loader.dll
  File app.ico
  ${If} ${FileExists} "$Icon"
    CopyFiles /SILENT "$Icon" "$INSTDIR\app.ico"
  ${EndIf}
  CreateShortcut "$DESKTOP\Tasker.lnk" "$INSTDIR\tasker.exe" "" "$INSTDIR\app.ico"
  CreateShortcut "$SMPROGRAMS\Tasker.lnk" "$INSTDIR\tasker.exe" "" "$INSTDIR\app.ico"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Tasker" "DisplayName" "Tasker"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Tasker" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Tasker" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Tasker" "DisplayIcon" "$INSTDIR\app.ico"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Tasker" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Tasker" "NoRepair" 1
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Tasker" "UninstallString" '"$INSTDIR\uninstall.exe"'
SectionEnd
Section Uninstall
  Delete "$INSTDIR\tasker.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\app.ico"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$DESKTOP\Tasker.lnk"
  Delete "$SMPROGRAMS\Tasker.lnk"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Tasker"
SectionEnd
