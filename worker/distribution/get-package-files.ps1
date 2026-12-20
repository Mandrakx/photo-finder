#requires -Version 7.4
param(
    [Parameter(Mandatory)][string]$Root,
    [switch]$BuildInput
)

$ErrorActionPreference = 'Stop'
$directory = (Get-Item -LiteralPath $Root).FullName
$files = if ($BuildInput) {
    Get-Item -LiteralPath (Join-Path $directory 'photo-finder.exe')
    Get-ChildItem -LiteralPath (Join-Path $directory 'worker-runtime') -File -Recurse -Force
} else {
    Get-ChildItem -LiteralPath $directory -File -Recurse -Force
}
foreach ($file in $files) {
    $path = [IO.Path]::GetRelativePath($directory, $file.FullName).Replace('\', '/')
    # Reproduire les exclusions /x de la commande File /r dans photo-finder.nsi.
    # Un motif NSIS terminé par « .* » sélectionne aussi les noms sans extension.
    # Filtrer uniquement l'entrée de build, afin de contrôler tout fichier installé.
    if ($BuildInput -and $path -match '(^|/)(arcface|scrfd|stdio_(arcface|scrfd)(\.[^/]*)?)(/|$)') {
        continue
    }
    $entry = [ordered]@{
        Path = $path
        Length = $file.Length
        Sha256 = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash
    }
    if (!$BuildInput) {
        $entry.LastWriteTimeUtc = $file.LastWriteTimeUtc.Ticks
    }
    [pscustomobject]$entry
}
