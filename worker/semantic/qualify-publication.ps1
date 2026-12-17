# Utiliser un dossier de qualification distinct, avec les deux copies isolées.
param([Parameter(Mandatory)][string]$QualificationRoot)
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

$expected = @{
    'astronaut.png' = '88431cd9653ccd539741b555fb0a46b61558b301d4110412b5bc28b5e3ea6cb5'
    'rocket.jpg' = 'c2dd0de7c538df8d111e479619b129464d0269d0ae5fd18ca91d33a7fdfea95c'
}
foreach ($name in $expected.Keys) {
    if ((Get-FileHash -LiteralPath (Join-Path $source $name)).Hash -ne $expected[$name]) {
        throw "Empreinte inattendue pour la copie $name."
    }
}
$before = @(Get-FixtureState)
try {
    $test = 'worker::windows::tests::library_publishes_streamed_image_vectors'
    $lines = & (Join-Path $root 'qualify.exe') --ignored --exact $test --nocapture
    if ($LASTEXITCODE -ne 0) { throw ($lines -join [Environment]::NewLine) }
    $reports = @($lines | Where-Object { $_.StartsWith('SRC-002 ') })
    if ($reports.Count -ne 1) { throw 'Réponse de qualification absente ou ambiguë.' }
} finally {
    if (Compare-Object $before @(Get-FixtureState) -SyncWindow 0) { throw 'La source a changé.' }
}
$reports[0].Substring('SRC-002 '.Length)
