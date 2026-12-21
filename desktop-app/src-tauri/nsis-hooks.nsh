; hooks d'installation NSIS de Toolé : j'ouvre les ports UDP 58199/58200
; dans le pare-feu Windows, y compris sur les réseaux classés « Public » (un
; Wi-Fi domestique l'est souvent), et je retire la règle à la désinstallation.
; L'installeur est en mode perMachine (droits admin), donc netsh peut créer la
; règle ; le nom est volontairement ASCII pour ne pas dépendre de l'encodage
; du script par NSIS.
!macro NSIS_HOOK_POSTINSTALL
  nsExec::ExecToLog 'netsh advfirewall firewall add rule name="Toole UDP" dir=in action=allow protocol=UDP localport=58199,58200 profile=private,domain,public'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="Toole UDP"'
!macroend
