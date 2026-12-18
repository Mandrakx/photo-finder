# Installe un worker-runtime préparé à côté de l'exécutable de développement, puis le qualifie sur place.
# Ainsi la recette porte sur le binaire réellement lancé, et non sur un runtime isolé sous target/priorites.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Runtime,
    [switch]$FacesOnly,
    [string]$AppExecutable = (Join-Path (Split-Path (Split-Path $PSScriptRoot)) 'target/debug/photo-finder.exe')
)

$ErrorActionPreference = 'Stop'
$source = Get-Item -LiteralPath $Runtime
if (!$source.PSIsContainer -or $source.Name -ne 'worker-runtime') { throw 'Runtime doit désigner un dossier worker-runtime préparé.' }
$application = Get-Item -LiteralPath $AppExecutable
$destination = Join-Path $application.DirectoryName 'worker-runtime'
if (Test-Path -LiteralPath $destination) {
    throw "Un worker-runtime existe déjà à côté de l'exécutable : $destination. Le renommer avant de réinstaller."
}
# Copie et non lien : le lanceur refuse un runtime atteint par un lien.
$stage = Join-Path $application.DirectoryName ("worker-runtime-" + [guid]::NewGuid().ToString('N'))
$qualify = Join-Path $PSScriptRoot 'qualify-image-runtime.ps1'
try {
    Copy-Item -LiteralPath $source.FullName -Destination $stage -Recurse
    & (Join-Path $PSScriptRoot '../../worker/distribution/grant-worker-read.ps1') -Runtime $stage
    & $qualify -RuntimeRoot $stage -FacesOnly:$FacesOnly
    [IO.Directory]::Move($stage, $destination)
} finally {
    if (Test-Path -LiteralPath $stage) {
        $resolved = Get-Item -LiteralPath $stage
        if ($resolved.Parent.FullName -eq $application.DirectoryName -and $resolved.Name -match '^worker-runtime-[a-f0-9]{32}$') {
            Remove-Item -LiteralPath $resolved.FullName -Recurse -Force
        }
    }
}
& $qualify -AppExecutable $application.FullName -FacesOnly:$FacesOnly
