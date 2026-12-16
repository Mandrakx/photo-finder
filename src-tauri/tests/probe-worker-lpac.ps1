# Compatibilité avec la commande de qualification initiale.
[CmdletBinding()]
param([Parameter(Mandatory)][string]$PythonPath)

$python = Get-Item -LiteralPath $PythonPath
if ($python.Name -ne 'python.exe' -or $python.PSIsContainer) { throw 'CPython 3.12 requis.' }
& (Join-Path $PSScriptRoot 'qualify-worker.ps1') -PythonHome $python.DirectoryName
