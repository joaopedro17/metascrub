; Hooks into Tauri's NSIS installer: a page after the installation with an
; "Add the metascrub command" box, off unless the command was already on
; PATH. The app itself edits PATH (src/cli_path.rs): NSIS strings stop at
; 1024 characters and would cut a longer PATH short.
;
; Tauri includes this file before its own defines and variables, so
; everything that uses them sits inside the macros, which it inserts later.
; Saved as UTF-8 with a BOM for the Portuguese text.

!define METASCRUB_LANG_PTBR 1046

Var MetaScrubCliBox
Var MetaScrubCliWasOn

; Runs before any page, so before the reinstall page can uninstall the
; previous version and take its folder off PATH.
!define MUI_CUSTOMFUNCTION_GUIINIT MetaScrubGuiInit

!macro NSIS_HOOK_PREFINISHPAGE
  Page custom MetaScrubCliPage MetaScrubCliLeave

  Function MetaScrubGuiInit
    StrCpy $MetaScrubCliWasOn 0
    ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
      ClearErrors
      ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --cli-on-path' $0
      ${IfNot} ${Errors}
      ${AndIf} $0 = 0
        StrCpy $MetaScrubCliWasOn 1
      ${EndIf}
    ${EndIf}
  FunctionEnd

  Function MetaScrubCliPage
    ${If} $PassiveMode = 1
      Abort
    ${EndIf}
    ${If} $LANGUAGE = ${METASCRUB_LANG_PTBR}
      !insertmacro MUI_HEADER_TEXT "Comando no terminal" "Use o MetaScrub também pela linha de comando."
      StrCpy $1 "Com esta opção, você pode digitar metascrub em qualquer terminal novo. O comando fica em $INSTDIR\bin e sai do PATH quando você desinstala o MetaScrub."
      StrCpy $2 "Adicionar o comando metascrub"
    ${Else}
      !insertmacro MUI_HEADER_TEXT "Command line" "Use MetaScrub from the terminal too."
      StrCpy $1 "With this, you can type metascrub in any new terminal. The command lives in $INSTDIR\bin and leaves PATH when you uninstall MetaScrub."
      StrCpy $2 "Add the metascrub command"
    ${EndIf}
    nsDialogs::Create 1018
    Pop $0
    ${NSD_CreateLabel} 0 0 100% 36u $1
    Pop $0
    ${NSD_CreateCheckbox} 0 44u 100% 12u $2
    Pop $MetaScrubCliBox
    ${If} $MetaScrubCliWasOn = 1
      ${NSD_Check} $MetaScrubCliBox
    ${EndIf}
    nsDialogs::Show
  FunctionEnd

  Function MetaScrubCliLeave
    ${NSD_GetState} $MetaScrubCliBox $1
    ${If} $1 = ${BST_CHECKED}
      StrCpy $2 "--add-cli-to-path"
    ${ElseIf} $MetaScrubCliWasOn = 1
      StrCpy $2 "--remove-cli-from-path"
    ${Else}
      Return
    ${EndIf}
    ClearErrors
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" $2' $0
    ${If} ${Errors}
    ${OrIf} $0 <> 0
      ${If} $LANGUAGE = ${METASCRUB_LANG_PTBR}
        MessageBox MB_ICONEXCLAMATION|MB_OK "Não foi possível alterar o PATH. O comando continua em $INSTDIR\bin."
      ${Else}
        MessageBox MB_ICONEXCLAMATION|MB_OK "MetaScrub couldn't change PATH. The command is still in $INSTDIR\bin."
      ${EndIf}
    ${EndIf}
  FunctionEnd
!macroend

; An update keeps the command; a real uninstall takes it off PATH.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --remove-cli-from-path'
  ${EndIf}
!macroend
