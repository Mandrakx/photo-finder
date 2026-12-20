#requires -Version 7.4
# Empaquette le binaire Cargo release et le runtime adjacent qualifié.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$ReleaseDirectory,
    [string]$MakeNsis
)

$ErrorActionPreference = 'Stop'
$release = (Get-Item -LiteralPath $ReleaseDirectory).FullName
$app = Join-Path $release 'photo-finder.exe'
& "$PSScriptRoot/../../src-tauri/tests/qualify-image-runtime.ps1" -AppExecutable $app -FacesOnly
& "$PSScriptRoot/verify-runtime.ps1" -Runtime (Join-Path $release 'worker-runtime') -FacePreview

if (!$MakeNsis) {
    $compiler = Get-Command makensis.exe -CommandType Application -ErrorAction SilentlyContinue
    $MakeNsis = if ($compiler) { $compiler.Source } else { Join-Path $env:LOCALAPPDATA 'tauri/NSIS/makensis.exe' }
}
$bundle = [IO.Directory]::CreateDirectory((Join-Path $release 'bundle/nsis')).FullName
$installer = Join-Path $bundle 'Photo-Finder-x64-setup.exe'
& $MakeNsis /V2 "/DRELEASE=$release" "/DOUTPUT=$installer" "$PSScriptRoot/photo-finder.nsi"
if ($LASTEXITCODE) { throw "Échec de la construction NSIS ($LASTEXITCODE)." }
Get-Item -LiteralPath $installer
