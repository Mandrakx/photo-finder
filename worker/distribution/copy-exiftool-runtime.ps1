# Installe uniquement les composants de métadonnées d’un runtime qualifié.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$StrawberryRoot,
    [Parameter(Mandatory)][string]$ExifToolRoot,
    [Parameter(Mandatory)][string]$Destination,
    [switch]$GrantWorkerRead
)
$ErrorActionPreference = 'Stop'
function Assert-DirectPath($path) {
    $item = Get-Item -LiteralPath $path -Force
    while ($item) {
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Chemin de qualification indirect.' }
        $item = if ($item -is [IO.FileInfo]) { $item.Directory } else { $item.Parent }
    }
}
$inputs = @(
    @{path=(Join-Path $StrawberryRoot 'perl/bin'); to='strawberry/perl'},
    @{path=(Join-Path $StrawberryRoot 'perl/lib'); to='strawberry/perl'},
    @{path=(Join-Path $ExifToolRoot 'exiftool'); to='exiftool'},
    @{path=(Join-Path $ExifToolRoot 'lib'); to='exiftool'}
)
foreach ($file in (Join-Path $StrawberryRoot 'perl/bin/perl.exe'), (Join-Path $ExifToolRoot 'exiftool')) {
    if (!(Test-Path -LiteralPath $file -PathType Leaf)) { throw "Fichier du runtime absent : $file" }
}
foreach ($entry in $inputs) {
    Assert-DirectPath $entry.path
    if ((Test-Path -LiteralPath $entry.path -PathType Container) -and (Get-ChildItem -LiteralPath $entry.path -Recurse -Force -Attributes ReparsePoint)) {
        throw 'Redirection dans le runtime.'
    }
}
foreach ($entry in $inputs) {
    $source = Get-Item -LiteralPath $entry.path
    $parent = [IO.Directory]::CreateDirectory((Join-Path $Destination $entry.to))
    if ($source.FullName -ne (Join-Path $parent.FullName $source.Name)) {
        Copy-Item -LiteralPath $source.FullName -Destination $parent.FullName -Recurse -Force
    }
}
if ($GrantWorkerRead) {
    & (Join-Path $PSScriptRoot 'grant-worker-read.ps1') -Runtime $Destination
}
