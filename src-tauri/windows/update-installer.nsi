; Murmure update installer: Murmure_x64-update.exe
;
; For people who already have Murmure installed. It replaces only
; murmure.exe (~45 MB) instead of re-shipping the full ~600 MB installer,
; and leaves the speech model, AI engine, AI model and settings untouched.
;
; Build: makensis /DSRC_EXE=<path to murmure.exe> /DOUT=<output exe> update-installer.nsi
; (see build-update-installer.ps1 in the repo root).

Unicode true
SetCompressor /SOLID lzma
RequestExecutionLevel user

!ifndef SRC_EXE
  !error "Pass /DSRC_EXE=<path to the built murmure.exe>"
!endif
!ifndef OUT
  !define OUT "Murmure_x64-update.exe"
!endif

!include "MUI2.nsh"
!include "LogicLib.nsh"

Name "Murmure update"
OutFile "${OUT}"
BrandingText "Murmure"
ShowInstDetails show

!define MUI_ICON "..\icons\icon.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Update Murmure"
!define MUI_WELCOMEPAGE_TEXT "This updates your existing Murmure install to the latest version.$\r$\n$\r$\nYour settings, dictionary, speech model and built-in AI model are kept. Murmure will close while it updates and reopen afterwards.$\r$\n$\r$\nClick Next to update."
!define MUI_FINISHPAGE_TITLE "Murmure is up to date"
!define MUI_FINISHPAGE_TEXT "Murmure has been updated and is running again."
!define MUI_FINISHPAGE_NOREBOOTSUPPORT

!insertmacro MUI_PAGE_WELCOME
!define MUI_PAGE_CUSTOMFUNCTION_PRE CheckInstalled
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_LANGUAGE "English"

Function .onInit
  ; Same place the full installer records it (Tauri NSIS, currentUser mode).
  ReadRegStr $INSTDIR HKCU "Software\al1x-ai\murmure" ""
  ${If} $INSTDIR == ""
    StrCpy $INSTDIR "$LOCALAPPDATA\murmure"
  ${EndIf}
  ; Silent runs (/S) skip the pages, so check here too.
  IfSilent 0 +2
    Call CheckInstalled
FunctionEnd

Function CheckInstalled
  ${IfNot} ${FileExists} "$INSTDIR\murmure.exe"
    MessageBox MB_ICONEXCLAMATION|MB_OK "Murmure isn't installed on this computer, so there's nothing to update.$\r$\n$\r$\nDownload and run Murmure_x64-setup.exe instead." /SD IDOK
    Quit
  ${EndIf}
FunctionEnd

Section "Update"
  DetailPrint "Closing Murmure..."
  nsExec::Exec 'taskkill /IM murmure.exe /F'
  Pop $0
  nsExec::Exec 'taskkill /IM llama-server.exe /F'
  Pop $0

  ; The exe can stay locked for a moment while its WebView2 children exit.
  SetOutPath "$INSTDIR"
  StrCpy $1 0
  retry:
    ClearErrors
    SetOverwrite on
    File "/oname=murmure.exe.new" "${SRC_EXE}"
    Delete "$INSTDIR\murmure.exe"
    Rename "$INSTDIR\murmure.exe.new" "$INSTDIR\murmure.exe"
    ${If} ${Errors}
      IntOp $1 $1 + 1
      ${If} $1 < 15
        Sleep 1000
        Goto retry
      ${EndIf}
      ${If} ${FileExists} "$INSTDIR\murmure.exe"
        Delete "$INSTDIR\murmure.exe.new"
      ${EndIf}
      MessageBox MB_ICONSTOP|MB_OK "Couldn't replace murmure.exe because it's still in use. Quit Murmure from the tray icon and run this update again." /SD IDOK
      Abort
    ${EndIf}

  DetailPrint "Updated $INSTDIR\murmure.exe"

  ; Shortcuts may point at a murmure.ico next to the exe; keep it in step
  ; with the exe's icon, then make the shell drop its cached icons so the
  ; taskbar and Start menu show the new one.
  ${If} ${FileExists} "$INSTDIR\murmure.ico"
    File "/oname=murmure.ico" "..\icons\icon.ico"
  ${EndIf}
  nsExec::Exec '"$SYSDIR\ie4uinit.exe" -show'
  Pop $0

  Exec '"$INSTDIR\murmure.exe"'
SectionEnd
