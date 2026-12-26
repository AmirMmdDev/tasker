Unicode true
!include MUI2.nsh
!include nsDialogs.nsh
Name "Tasker"
OutFile "Tasker-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Tasker"
RequestExecutionLevel user
Var Icon
Var Box
!define MUI_ICON app.ico
!insertmacro MUI_PAGE_DIRECTORY
Page custom IconPage IconLeave
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\tasker.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_LANGUAGE "English"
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
  File ..\target\x86_64-pc-windows-gnu\release\tasker.exe
  File WebView2Loader.dll
  File app.ico
  ${If} ${FileExists} "$Icon"
    CopyFiles /SILENT "$Icon" "$INSTDIR\app.ico"
  ${EndIf}
  CreateShortcut "$DESKTOP\Tasker.lnk" "$INSTDIR\tasker.exe" "" "$INSTDIR\app.ico"
  CreateShortcut "$SMPROGRAMS\Tasker.lnk" "$INSTDIR\tasker.exe" "" "$INSTDIR\app.ico"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Tasker" "DisplayName" "Tasker"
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
