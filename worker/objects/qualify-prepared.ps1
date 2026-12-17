# Exécuter dans une copie de qualification dédiée, après préparation du runtime.
param([Parameter(Mandatory)][string]$QualificationRoot)
$ErrorActionPreference = 'Stop'
$root = (Get-Item -LiteralPath $QualificationRoot).FullName
$source = Join-Path $root 'source'

function Get-FixtureState {
    (Get-Acl -LiteralPath $source).Sddl
    foreach ($file in (Get-ChildItem -Force -LiteralPath $source | Sort-Object Name)) {
        [ordered]@{
            name = $file.Name
            sha256 = (Get-FileHash -LiteralPath $file.FullName).Hash
            modified = $file.LastWriteTimeUtc.Ticks
            attributes = [int]$file.Attributes
            acl = (Get-Acl -LiteralPath $file.FullName).Sddl
        } | ConvertTo-Json -Compress
    }
}

$expected = 'c02019c4979c191eb739ddd944445ef408dad5679acab6fd520ef9d434bfbc63'
if ((Get-FileHash -LiteralPath (Join-Path $source 'bus.jpg')).Hash -ne $expected) {
    throw 'Empreinte de la copie indépendante inattendue.'
}
$before = @(Get-FixtureState)
try {
    $test = 'worker::windows::tests::confined_prepared_detector'
    $lines = & (Join-Path $root 'qualify.exe') --ignored --exact $test --nocapture
    if ($LASTEXITCODE -ne 0) { throw ($lines -join [Environment]::NewLine) }
    $reports = @($lines | Where-Object { $_.StartsWith('OBJ-001-G ') })
    if ($reports.Count -ne 1) { throw 'Réponse de qualification absente ou ambiguë.' }
} finally {
    if (Compare-Object $before @(Get-FixtureState) -SyncWindow 0) { throw 'La source a changé.' }
}
$reports[0].Substring('OBJ-001-G '.Length)
