# Run from PowerShell 7 on an interactive Windows desktop, after building the frontend.
# RuntimeRoot is the already-qualified worker-runtime containing Strawberry Perl and ExifTool.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$RuntimeRoot,
    [string]$Project = (Split-Path (Split-Path $PSScriptRoot)),
    [string]$FrontendDist = (Join-Path $Project 'dist'),
    [string]$SemanticQualificationRoot,
    [string]$FaceFixtures,
    [switch]$FolderTree
)
$ErrorActionPreference = 'Stop'
if ($FaceFixtures -and ($FolderTree -or $SemanticQualificationRoot)) {
    throw 'La recette Visages utilise son propre dossier de copies.'
}
# Build a unique native application identifier, so both launches share only this test's catalog.
$case = 'int014' + [guid]::NewGuid().ToString('N')
$identifier = "io.github.mandrakx.$case"

$profileParent = [Environment]::GetFolderPath('LocalApplicationData')

$profile = Join-Path $profileParent $identifier
if (Test-Path -LiteralPath $profile) { throw 'Profil de recette déjà présent.' }
$base = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) $case)
Write-Output "Recette $case"
$previousConfig = $env:TAURI_CONFIG
try {
    $frontend = [IO.Path]::GetRelativePath((Join-Path $Project 'src-tauri'), (Resolve-Path -LiteralPath $FrontendDist).Path)
    if ([IO.Path]::IsPathRooted($frontend)) { throw 'Le frontend et le projet doivent partager le même volume.' }
    $env:TAURI_CONFIG = @{ identifier=$identifier; build=@{ frontendDist=$frontend.Replace('\','/') } } | ConvertTo-Json -Compress
    $manifest = Join-Path $Project 'src-tauri/Cargo.toml'
    $build = cargo build --locked --manifest-path $manifest --bin photo-finder --message-format=json-render-diagnostics
    if ($LASTEXITCODE) { throw 'Compilation de la recette impossible.' }
    $binary = $build | ConvertFrom-Json | Where-Object { $_.executable -and $_.target.name -eq 'photo-finder' } | Select-Object -ExpandProperty executable -Last 1
    $exe = Join-Path $base 'photo-finder.exe'
    [IO.File]::Copy($binary, $exe, $false)
} finally { $env:TAURI_CONFIG = $previousConfig }

& (Join-Path $PSScriptRoot 'support/gallery-webview.ps1') -Case $case -RuntimeRoot $RuntimeRoot -Project $Project -SemanticQualificationRoot $SemanticQualificationRoot -FolderTree:$FolderTree -FaceFixtures $FaceFixtures
