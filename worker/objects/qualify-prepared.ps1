# Exécuter dans une copie de qualification dédiée, après préparation du runtime.
param([Parameter(Mandatory)][string]$QualificationRoot, [switch]$OrientedBatch, [switch]$StalePublication, [switch]$AirplaneBatch, [switch]$FormationBatch, [switch]$PublishedRegions, [switch]$StreamedRegions)
$ErrorActionPreference = 'Stop'
$root = (Get-Item -LiteralPath $QualificationRoot).FullName
$source = Join-Path $root 'source'

function Get-FixtureState {
    (Get-Acl -LiteralPath $source).Sddl
    foreach ($file in (Get-ChildItem -Force -LiteralPath $source | Sort-Object Name)) {
        [ordered]@{
            name = $file.Name
            bytes = $file.Length
            sha256 = (Get-FileHash -LiteralPath $file.FullName).Hash
            modified = $file.LastWriteTimeUtc.Ticks
            attributes = [int]$file.Attributes
            acl = (Get-Acl -LiteralPath $file.FullName).Sddl
        } | ConvertTo-Json -Compress
    }
}

if ((@($OrientedBatch, $StalePublication, $AirplaneBatch, $FormationBatch, $PublishedRegions, $StreamedRegions) | Where-Object { $_ }).Count -gt 1) { throw 'Choisir une seule recette.' }
if ($FormationBatch -or $PublishedRegions -or $StreamedRegions) {
    $expected = @{
        'formation.jpg' = 'acf16b46214cba12de4f9393aaea6e5105de3b1538a2e3d2affdfd4536fb4f22'
        'masked-lower.jpg' = '3a3e55e9f672b09d921190b10d685816e756a6013628b18077536f35f7361509'
        'empty-sky.jpg' = '2f0af12121ee35a5875985d073e91aaac029bec61cd1c58c4b25a0e62d69a6e9'
    }
    $test = 'worker::windows::tests::confined_formation_detector_batch'
    $prefix = 'OBJ-001-M '
    if ($PublishedRegions -or $StreamedRegions) {
        $expected.Remove('masked-lower.jpg')
    }
    if ($PublishedRegions) {
        $test = 'worker::windows::tests::confined_detector_publishes_object_regions'
        $prefix = 'OBJ-003-D '
    }
    if ($StreamedRegions) {
        $test = 'worker::windows::tests::library_publishes_streamed_object_regions'
        $prefix = 'OBJ-003-E '
        $prepared = Join-Path $root 'worker-runtime/prepared'
        if (Test-Path -LiteralPath $prepared) { throw 'La recette par flux doit démarrer sans dossier des aperçus.' }
    }
} elseif ($AirplaneBatch) {
    $expected = @{
        'airplane.jpg' = '1f20d7e6cae8381c15cfea7de8e8985c3acbd2a5c6915cbcc54ebb193412a135'
        'masked-airplane.jpg' = '6336916e0ad9e56c0b72f53f4fd154326e77102fa9a43c669f03a62d8d8e0b64'
    }
    $test = 'worker::windows::tests::confined_airplane_detector_batch'
    $prefix = 'OBJ-001-K '
} elseif ($OrientedBatch -or $StalePublication) {
    $expected = @{
        'blank.jpg' = '548e196782fe159a79e4a0d996ae372cf4871a208f4ad43ec302d73dafecaf03'
        'oriented.jpg' = '9fc9fa6db98eddbabc37457535152d0150eb0705050a1d21a0005271e3cc32d5'
    }
    $test = 'worker::windows::tests::confined_oriented_detector_batch'
    $prefix = 'OBJ-001-H '
    if ($StalePublication) {
        $test = 'worker::windows::tests::confined_detector_refuses_stale_publication'
        $prefix = 'OBJ-001-I '
    }
} else {
    $expected = @{ 'bus.jpg' = 'c02019c4979c191eb739ddd944445ef408dad5679acab6fd520ef9d434bfbc63' }
    $test = 'worker::windows::tests::confined_prepared_detector'
    $prefix = 'OBJ-001-G '
}
foreach ($name in $expected.Keys) {
    if ((Get-FileHash -LiteralPath (Join-Path $source $name)).Hash -ne $expected[$name]) {
        throw "Empreinte inattendue pour la copie $name."
    }
}
$before = @(Get-FixtureState)
try {
    $lines = & (Join-Path $root 'qualify.exe') --ignored --exact $test --nocapture
    if ($LASTEXITCODE -ne 0) { throw ($lines -join [Environment]::NewLine) }
    $reports = @($lines | Where-Object { $_.StartsWith($prefix) })
    if ($reports.Count -ne 1) { throw 'Réponse de qualification absente ou ambiguë.' }
} finally {
    if (Compare-Object $before @(Get-FixtureState) -SyncWindow 0) { throw 'La source a changé.' }
    if ($StreamedRegions -and (Test-Path -LiteralPath $prepared)) { throw 'Un dossier des aperçus a été créé.' }
}
$reports[0].Substring($prefix.Length)
