; Cai Sandboxie-Plus ngay khi cai Leo MultiBox.
; Bo cai chay perMachine (da co quyen admin) nen ExecWait chay installer truc tiep.
; Bo qua neu may da co Sandboxie (dich vu SbieSvc da ton tai).

!macro NSIS_HOOK_POSTINSTALL
  ReadRegStr $0 HKLM "SYSTEM\CurrentControlSet\Services\SbieSvc" "ImagePath"
  StrCmp $0 "" 0 leo_sbie_done
  IfFileExists "$INSTDIR\resources\sandboxie\SandboxiePlus-setup.exe" 0 leo_sbie_done
    DetailPrint "Installing Sandboxie-Plus..."
    ExecWait '"$INSTDIR\resources\sandboxie\SandboxiePlus-setup.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-' $1
    StrCmp $1 "0" leo_sbie_done
      MessageBox MB_ICONEXCLAMATION|MB_OK "Sandboxie-Plus chua cai duoc (ma $1). Ban co the cai lai trong Leo MultiBox > Cai dat."
  leo_sbie_done:
!macroend
