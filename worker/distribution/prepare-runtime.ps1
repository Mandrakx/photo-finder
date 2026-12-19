#requires -Version 7.4
# -FaceAssets ajoute le modèle YuNet (model.onnx) et les trois wheels Windows
# épinglées ci-dessous depuis un dossier d'entrées local. Préparation hors ligne.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Archive,
    [string]$FaceAssets,
    [string]$CargoProfileDirectory
)

$ErrorActionPreference = 'Stop'
if (!$IsWindows -or [Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne 'X64') {
    throw 'La qualification du runtime exige Windows x64.'
}
$repo = (Get-Item -LiteralPath $PSScriptRoot).Parent.Parent
$target = Join-Path $repo.FullName 'target'
if ($CargoProfileDirectory) {
    $target = (Get-Item -LiteralPath $CargoProfileDirectory).FullName
}
for ($directory = [IO.DirectoryInfo]::new($target); $null -ne $directory; $directory = $directory.Parent) {
    if ($directory.Exists -and ($directory.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw "Destination indirecte : $directory"
    }
}

# Verify the same bytes that will be extracted, before creating any output.
$bytes = [IO.File]::ReadAllBytes((Get-Item -LiteralPath $Archive).FullName)
$digest = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes))
if ($digest -ne '4acbed6dd1c744b0376e3b1cf57ce906f9dc9e95e68824584c8099a63025a3c3') {
    throw 'Empreinte incorrecte pour CPython 3.12.10 embarqué AMD64.'
}
[void][IO.Directory]::CreateDirectory($target)
$stage = New-Item -ItemType Directory -Path (Join-Path $target ('dist004-' + [guid]::NewGuid().ToString('N')))
$runtime = Join-Path $stage.FullName 'worker-runtime'
$stream = [IO.MemoryStream]::new($bytes, $false)
try {
    [IO.Compression.ZipFile]::ExtractToDirectory($stream, $runtime)
} finally {
    $stream.Dispose()
}
$core = New-Item -ItemType Directory -Path (Join-Path $runtime 'worker/core')
Get-ChildItem -LiteralPath (Join-Path $repo.FullName 'worker/core') -File -Filter '*.py' |
    Copy-Item -Destination $core.FullName
$contract = New-Item -ItemType Directory -Path (Join-Path $runtime 'contracts/v1')
Copy-Item -LiteralPath (Join-Path $repo.FullName 'contracts/v1/error-codes.json') -Destination $contract.FullName

if ($FaceAssets) {
    $wheels = [ordered]@{
        'numpy-2.2.6-cp312-cp312-win_amd64.whl' = 'c1f9540be57940698ed329904db803cf7a402f3fc200bfe599334c9bd84a40b2'
        'opencv_python_headless-4.12.0.88-cp37-abi3-win_amd64.whl' = '86b413bdd6c6bf497832e346cd5371995de148e579b9774f8eba686dee3f5528'
        'pillow-11.3.0-cp312-cp312-win_amd64.whl' = 'a6444696fce635783440b7f7a9fc24b3ad10a9ea3f0ab66c5905be1c19ccf17d'
    }
    $packages = Join-Path $runtime 'packages'
    foreach ($name in $wheels.Keys) {
        $path = (Get-Item -LiteralPath (Join-Path $FaceAssets $name)).FullName
        if ((Get-FileHash -LiteralPath $path).Hash -ne $wheels[$name]) {
            throw "Empreinte incorrecte pour $name."
        }
        [IO.Compression.ZipFile]::ExtractToDirectory($path, $packages)
    }
    Add-Content -LiteralPath (Join-Path $runtime 'python312._pth') -Value "`npackages" -Encoding ascii
    $faces = New-Item -ItemType Directory -Path (Join-Path $runtime 'worker/faces')
    Copy-Item -LiteralPath (Join-Path $repo.FullName 'worker/faces/stdio_detector.py') -Destination $faces.FullName
    Copy-Item -LiteralPath (Join-Path $repo.FullName 'worker/faces/stdio_encoder.py') -Destination $faces.FullName
    # Les entrées historiques de détection peuvent être préparées sans SFace.
    $sfaceAsset = Join-Path $FaceAssets 'sface.onnx'
    if (Test-Path -LiteralPath $sfaceAsset -PathType Leaf) {
        $sface = New-Item -ItemType Directory -Path (Join-Path $runtime 'sface')
        $weights = Join-Path $sface.FullName 'model.onnx'
        Copy-Item -LiteralPath $sfaceAsset -Destination $weights
        if ((Get-FileHash -LiteralPath $weights).Hash -ne '0ba9fbfa01b5270c96627c4ef784da859931e02f04419c829e83484087c34e79') {
            throw 'Empreinte incorrecte pour SFace 2021dec.'
        }
    }
    $yunet = New-Item -ItemType Directory -Path (Join-Path $runtime 'yunet')
    Copy-Item -LiteralPath (Join-Path $FaceAssets 'model.onnx') -Destination $yunet.FullName
    & (Join-Path $repo.FullName 'src-tauri/tests/qualify-image-runtime.ps1') -RuntimeRoot $runtime -FacesOnly | Write-Host
}

& (Join-Path $PSScriptRoot 'grant-worker-read.ps1') -Runtime $runtime
# Exercise the command used by the Rust launcher with only the staged interpreter.
$start = [Diagnostics.ProcessStartInfo]::new((Join-Path $runtime 'python.exe'))
$start.UseShellExecute = $false
$start.WorkingDirectory = $runtime
$start.Environment['PATH'] = ''
$start.Environment.Remove('PYTHONHOME') | Out-Null
$start.Environment.Remove('PYTHONPATH') | Out-Null
$start.RedirectStandardInput = $true
$start.RedirectStandardOutput = $true
foreach ($arg in '-I','-B','-S','-u','-c',"import sys,runpy;sys.path.insert(0,'worker');runpy.run_module('core',run_name='__main__')",'--stdio') {
    $start.ArgumentList.Add($arg)
}
$process = [Diagnostics.Process]::Start($start)
try {
    $reply = $process.StandardOutput.ReadToEndAsync()
    $process.StandardInput.WriteLine('{"version":1,"id":"dist004","method":"hello","params":{}}')
    $process.StandardInput.Close()
    if (!$process.WaitForExit(15000)) {
        $process.Kill()
        throw 'Délai de négociation V1 dépassé.'
    }
    if ($process.ExitCode -ne 0) { throw "Échec du worker ($($process.ExitCode))." }
    $hello = $reply.GetAwaiter().GetResult() | ConvertFrom-Json
    if ($hello.version -ne 1 -or $hello.id -cne 'dist004' -or 1 -notin $hello.result.versions) {
        throw 'Réponse de négociation V1 inattendue.'
    }
} finally {
    $process.Dispose()
}
# Re-verify a relocated copy with no system Python; a throw fails the preparation.
& (Join-Path $PSScriptRoot 'verify-runtime.ps1') -Runtime $runtime | Write-Host
if ($CargoProfileDirectory) {
    $destination = Join-Path $target 'worker-runtime'
    [IO.Directory]::Move($runtime, $destination)
    [IO.Directory]::Delete($stage.FullName)
    $runtime = $destination
}
$runtime
