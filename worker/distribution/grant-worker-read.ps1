# Le lanceur Windows utilise un processus LPAC. Ses lectures couvrent aussi les DLL et le modèle.
param([Parameter(Mandatory)][string]$Runtime)

& icacls.exe $Runtime /grant '*S-1-15-2-2:(OI)(CI)(RX)' | Out-Null
if ($LASTEXITCODE) { throw "Échec des droits de lecture et d’exécution du worker sur $Runtime." }
