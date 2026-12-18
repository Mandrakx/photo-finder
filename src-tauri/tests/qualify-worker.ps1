# Qualify either a local CPython 3.12 installation or the pinned embedded archive.
[CmdletBinding()]
param(
    [Parameter(Mandatory, ParameterSetName='Installed')][string]$PythonHome,
    [Parameter(Mandatory, ParameterSetName='Embedded')][string]$Archive
)
$ErrorActionPreference = 'Stop'
$project = Split-Path $PSScriptRoot
$repo = Split-Path $project
$manifest = Join-Path $project 'Cargo.toml'
$artifacts = cargo test --manifest-path $manifest --locked --lib --no-run --message-format=json
if ($LASTEXITCODE) { throw 'Compilation du test Rust impossible.' }
$binary = $artifacts | ConvertFrom-Json | Where-Object { $_.executable -and $_.target.name -eq 'photo_finder' } | Select-Object -ExpandProperty executable -Last 1
if (!$binary) { throw 'Binaire de qualification introuvable.' }
$target = Join-Path $project 'target'
New-Item -ItemType Directory -Force -Path $target | Out-Null
if ((Get-Item -LiteralPath $target).Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Destination indirecte.' }
$base = New-Item -ItemType Directory -Path (Join-Path $target ('sec006-' + [guid]::NewGuid().ToString('N')))
$source = New-Item -ItemType Directory -Path (Join-Path $base 'source')
$fixture = Join-Path $source 'fixture.bin'
[IO.File]::WriteAllBytes($fixture, [byte[]](3,1,4,1,5))
function Get-SyntheticState {
    Get-ChildItem -LiteralPath $source -Force | ForEach-Object {
        @($_.Name, $_.LastWriteTimeUtc.Ticks, (Get-FileHash -LiteralPath $_.FullName).Hash, (Get-Acl -LiteralPath $_.FullName).Sddl)
    }
    (Get-Acl -LiteralPath $source.FullName).Sddl
}
$before = Get-SyntheticState
$test = Join-Path $base 'qualify.exe'
Copy-Item -LiteralPath $binary -Destination $test
if ($PSCmdlet.ParameterSetName -eq 'Embedded') {
    $prepared = & (Join-Path $repo 'worker/distribution/prepare-runtime.ps1') -Archive $Archive
    Copy-Item -LiteralPath $prepared -Destination $base.FullName -Recurse
    $runtime = Get-Item -LiteralPath (Join-Path $base 'worker-runtime')
} else {
    $runtime = New-Item -ItemType Directory -Path (Join-Path $base 'worker-runtime')
    foreach ($file in 'python.exe','python312.dll','python3.dll','vcruntime140.dll','vcruntime140_1.dll','DLLs') {
        Copy-Item -LiteralPath (Join-Path $PythonHome $file) -Destination $runtime.FullName -Recurse
    }
    $lib = New-Item -ItemType Directory -Path (Join-Path $runtime 'Lib')
    Get-ChildItem (Join-Path $PythonHome 'Lib') -File -Filter '*.py' | Copy-Item -Destination $lib.FullName
    foreach ($package in 'encodings','collections','json','re','importlib','urllib','logging','concurrent','asyncio') {
        Copy-Item -LiteralPath (Join-Path $PythonHome "Lib/$package") -Destination $lib.FullName -Recurse
    }
    $worker = New-Item -ItemType Directory -Path (Join-Path $runtime 'worker/core')
    Get-ChildItem (Join-Path $repo 'worker/core') -Filter '*.py' -File | Copy-Item -Destination $worker.FullName
    $contracts = New-Item -ItemType Directory -Path (Join-Path $runtime 'contracts/v1')
    Copy-Item -LiteralPath (Join-Path $repo 'contracts/v1/error-codes.json') -Destination $contracts.FullName
}
foreach ($probe in 'security_probe.py','inference_probe.py') {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot $probe) -Destination $runtime.FullName
}
icacls.exe $runtime.FullName /grant '*S-1-15-2-2:(OI)(CI)(RX)'
if ($LASTEXITCODE) { throw 'Droits de lecture du runtime indisponibles.' }
try {
    $cases = & $test --ignored --list
    if ($cases -notcontains 'worker::windows::tests::confined_transport: test') { throw 'Test LPAC absent.' }
    & $test --ignored --exact worker::windows::tests::confined_transport --nocapture
    if ($LASTEXITCODE) { throw 'Échec de la qualification LPAC.' }
} finally {
    if (Compare-Object $before (Get-SyntheticState) -SyncWindow 0) { throw 'Modification de la source synthétique.' }
}
