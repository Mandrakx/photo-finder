# Qualification sur un déploiement local Strawberry Perl et ExifTool déjà préparé.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$StrawberryRoot,
    [Parameter(Mandatory)][string]$ExifToolRoot,
    [switch]$Gallery
)
$ErrorActionPreference = 'Stop'
$project = Split-Path $PSScriptRoot
$target = if ($Gallery) { @('--bin', 'photo-finder') } else { @('--lib') }
$artifacts = cargo test --manifest-path (Join-Path $project 'Cargo.toml') --locked @target --no-run --message-format=json
if ($LASTEXITCODE) { throw 'Compilation du test Rust impossible.' }
$name = if ($Gallery) { 'photo-finder' } else { 'photo_finder' }
$binary = $artifacts | ConvertFrom-Json | Where-Object { $_.executable -and $_.target.name -eq $name } | Select-Object -ExpandProperty executable -Last 1
if (!$binary) { throw 'Binaire de qualification introuvable.' }
function Assert-DirectPath($path) {
    $item = Get-Item -LiteralPath $path -Force
    while ($item) {
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Chemin de qualification indirect.' }
        $item = if ($item -is [IO.FileInfo]) { $item.Directory } else { $item.Parent }
    }
}
Assert-DirectPath $StrawberryRoot
Assert-DirectPath $ExifToolRoot
Assert-DirectPath ([IO.Path]::GetTempPath())
$base = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ('photo-finder-idx005-' + [guid]::NewGuid().ToString('N')))
$runtime = New-Item -ItemType Directory -Path (Join-Path $base 'worker-runtime')
$source = New-Item -ItemType Directory -Path (Join-Path $base 'source')
$perl = New-Item -ItemType Directory -Path (Join-Path $runtime 'strawberry/perl')
$exif = New-Item -ItemType Directory -Path (Join-Path $runtime 'exiftool')
foreach ($entry in @(
    @{path=(Join-Path $StrawberryRoot 'perl/bin'); to=$perl},
    @{path=(Join-Path $StrawberryRoot 'perl/lib'); to=$perl},
    @{path=(Join-Path $ExifToolRoot 'exiftool'); to=$exif},
    @{path=(Join-Path $ExifToolRoot 'lib'); to=$exif}
)) {
    Assert-DirectPath $entry.path
    if ((Test-Path -LiteralPath $entry.path -PathType Container) -and (Get-ChildItem -LiteralPath $entry.path -Recurse -Force -Attributes ReparsePoint)) { throw 'Redirection dans le runtime.' }
    Copy-Item -LiteralPath $entry.path -Destination $entry.to.FullName -Recurse
}
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'fixtures/exiftool-qualification.jpg') -Destination (Join-Path $source 'fixture.jpg')
if ($Gallery) {
    foreach ($number in 1..35) {
        Copy-Item -LiteralPath (Join-Path $source 'fixture.jpg') -Destination (Join-Path $source ("copy-{0:D2}.jpg" -f $number))
    }
}
$test = Join-Path $base 'qualify.exe'
Copy-Item -LiteralPath $binary -Destination $test
icacls.exe $runtime.FullName /grant '*S-1-15-2-2:(OI)(CI)(RX)'
if ($LASTEXITCODE) { throw 'Droits de lecture du runtime indisponibles.' }
function Get-FixtureState {
    $dir = Get-Item -LiteralPath $source.FullName
    @($dir.LastWriteTimeUtc.Ticks, (Get-Acl -LiteralPath $dir.FullName).Sddl)
    Get-ChildItem -LiteralPath $dir.FullName -Force | Sort-Object Name | ForEach-Object {
        @($_.Name, $_.Length, $_.LastWriteTimeUtc.Ticks, (Get-FileHash -LiteralPath $_.FullName).Hash, (Get-Acl -LiteralPath $_.FullName).Sddl)
    }
}
$before = Get-FixtureState
$cases = if ($Gallery) {
    @('gallery::tests::qualify_local_import', 'gallery::tests::qualify_restarted_catalog')
} else { @('worker::windows::exiftool::tests::confined_extraction') }
try {
    foreach ($case in $cases) {
        if ((& $test --ignored --list) -notcontains "${case}: test") { throw 'Test LPAC absent.' }
        & $test --ignored --exact $case --nocapture
        if ($LASTEXITCODE) { throw 'Échec de la qualification ExifTool sous LPAC.' }
    }
} finally {
    if (Compare-Object $before (Get-FixtureState) -SyncWindow 0) { throw 'Modification de la source synthétique.' }
}
