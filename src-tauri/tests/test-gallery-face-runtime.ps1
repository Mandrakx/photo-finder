# Contrôle de la sélection du déploiement, sans compilation ni bureau interactif.
# Cargo et le pilote WebView sont remplacés aux deux extrémités de la recette.
$ErrorActionPreference = 'Stop'
$tempRoot = [IO.Path]::GetTempPath()
$testRoot = Join-Path $tempRoot ('u01-runtime-' + [guid]::NewGuid().ToString('N'))
$previousTemp = $env:TEMP
try {
    $env:TEMP = $testRoot
    $support = New-Item -ItemType Directory -Path "$testRoot/support" -Force
    $output = New-Item -ItemType Directory -Path "$testRoot/cargo/debug" -Force
    $binaryPath = (New-Item -ItemType File -Path "$output/photo-finder.exe").FullName
    $alternate = New-Item -ItemType Directory -Path "$testRoot/qualification/worker-runtime" -Force
    $null = New-Item -ItemType File -Path "$alternate/python.exe"
    $entry = Join-Path $testRoot 'qualify-gallery-webview.ps1'
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'qualify-gallery-webview.ps1') -Destination $entry
    Set-Content -LiteralPath "$support/gallery-webview.ps1" -Value @'
param($Case, $Project, $AppExecutable, $FaceFixtures, $RuntimeRoot)
if ($AppExecutable -ne $binaryPath -or !$FaceFixtures -or $RuntimeRoot) {
    throw 'La recette doit lancer le binaire Cargo sur place.'
}
'Binaire Cargo sélectionné'
'@
    function cargo {
        $global:LASTEXITCODE = 0
        @{ executable = $binaryPath; target = @{ name = 'photo-finder' } } | ConvertTo-Json -Compress
    }

    $options = @{ Project = $testRoot; FrontendDist = $testRoot; FaceFixtures = 'copies' }
    try {
        & $entry @options -RuntimeRoot $alternate
        throw 'La recette accepte encore le runtime de qualification séparé.'
    } catch [System.Management.Automation.ParameterBindingException] {
        if ($_.FullyQualifiedErrorId -notlike 'AmbiguousParameterSet*') { throw }
    }
    try {
        & $entry @options
        throw 'La recette accepte un déploiement sans Python adjacent.'
    } catch {
        if ($_.Exception.Message -ne "Python embarqué absent à côté du binaire Cargo : $output\worker-runtime") { throw }
    }

    Copy-Item -LiteralPath $alternate -Destination "$output/worker-runtime" -Recurse
    if ('Binaire Cargo sélectionné' -notin @(& $entry @options)) { throw 'Binaire Cargo non transmis.' }
    'OK · runtime séparé refusé, Python absent détecté, binaire Cargo transmis au pilote.'
} finally {
    $env:TEMP = $previousTemp
    $resolved = (Resolve-Path -LiteralPath $testRoot).Path
    if ((Split-Path $resolved) -eq $tempRoot.TrimEnd('\') -and (Split-Path $resolved -Leaf) -match '^u01-runtime-[0-9a-f]{32}$') {
        Remove-Item -LiteralPath $resolved -Recurse -Force
    }
}
