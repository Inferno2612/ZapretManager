!define ZM_RUN "Software\Microsoft\Windows\CurrentVersion\Run"

!macro NSIS_HOOK_POSTINSTALL
  Push $0
  SetRegView 64
  ReadRegStr $0 HKCU "${ZM_RUN}" "ZapretManager"
  ${If} $0 == ""
  ${AndIf} $UpdateMode <> 1
  ${AndIf} $PassiveMode <> 1
    IfSilent zm_finish
    MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "Открывать Zapret Manager при входе в Windows? $\r$\n$\r$\nЭто настройка окна приложения. Автозапуск службы Zapret настраивается отдельно внутри программы." IDNO zm_finish
    WriteRegStr HKCU "${ZM_RUN}" "ZapretManager" '"$INSTDIR\${MAINBINARYNAME}.exe"'
  ${EndIf}
  zm_finish:
  Pop $0
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Push $0
  SetRegView 64
  ReadRegStr $0 HKCU "${ZM_RUN}" "ZapretManager"
  ${If} $UpdateMode <> 1
  ${AndIf} $0 == '"$INSTDIR\${MAINBINARYNAME}.exe"'
    DeleteRegValue HKCU "${ZM_RUN}" "ZapretManager"
  ${EndIf}
  Pop $0
!macroend

