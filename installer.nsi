Unicode true
!include "MUI2.nsh"
!define MUI_ICON "assets\icon.ico"
!define MUI_UNICON "assets\icon.ico"
Name "ScanLink 0.1.0"
OutFile "ScanLink-Setup-0.1.0.exe"
InstallDir "$LOCALAPPDATA\Programs\ScanLink"
RequestExecutionLevel user
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\scanlink.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Portuguese"
Section
 SetOutPath "$INSTDIR"
 File "target\release\scanlink.exe"
 WriteUninstaller "$INSTDIR\uninstall.exe"
 CreateDirectory "$SMPROGRAMS\ScanLink"
 CreateShortCut "$SMPROGRAMS\ScanLink\ScanLink.lnk" "$INSTDIR\scanlink.exe"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ScanLink" "DisplayName" "ScanLink"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ScanLink" "DisplayIcon" "$INSTDIR\scanlink.exe,0"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ScanLink" "DisplayVersion" "0.1.0"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ScanLink" "UninstallString" '"$INSTDIR\uninstall.exe"'
SectionEnd
Section "Uninstall"
 Delete "$SMPROGRAMS\ScanLink\ScanLink.lnk"
 RMDir "$SMPROGRAMS\ScanLink"
 Delete "$INSTDIR\scanlink.exe"
 Delete "$INSTDIR\uninstall.exe"
 RMDir "$INSTDIR"
 DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ScanLink"
SectionEnd
