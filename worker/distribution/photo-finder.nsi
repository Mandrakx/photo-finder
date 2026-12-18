Unicode true
Name "Photo Finder"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\Photo Finder"
RequestExecutionLevel user
SetCompressor zlib
Page instfiles

Section
    ; Cette première installation utilise une destination neuve.
    IfFileExists "$INSTDIR\." existing
    SetOutPath "$INSTDIR"
    File "${RELEASE}\photo-finder.exe"
    SetOutPath "$INSTDIR\worker-runtime"
    ; Les ACL du build ne sont pas transportées par NSIS. Les fichiers
    ; extraits ensuite héritent du droit de lecture/exécution du worker LPAC.
    nsExec::ExecToStack '"$SYSDIR\icacls.exe" "$INSTDIR\worker-runtime" /grant "*S-1-15-2-2:(OI)(CI)(RX)"'
    Pop $0
    Pop $1
    StrCmp $0 "0" extract
    SetErrorLevel 1
    Abort "Impossible de préparer les droits du moteur facial."
extract:
    File /r "${RELEASE}\worker-runtime\*"
    Goto done
existing:
    SetErrorLevel 1
    Abort "Photo Finder requiert un nouveau dossier pour cette installation."
done:
SectionEnd
