#requires -Version 7.4
# Vérifie le démarrage avec un PATH vide, depuis une copie temporaire par défaut.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Runtime,
    [switch]$InPlace,
    [switch]$FacePreview,
    [switch]$RequireSFace
)

$ErrorActionPreference = 'Stop'
$source = (Get-Item -LiteralPath $Runtime).FullName
$root = $source
$temp = $null
try {
    if (!$InPlace) {
        $temp = Join-Path ([IO.Path]::GetTempPath()) ('dist004-verify-' + [guid]::NewGuid().ToString('N'))
        Copy-Item -LiteralPath $source -Destination $temp -Recurse
        $root = $temp
    }
    $python = Join-Path $root 'python.exe'
    if (!(Test-Path -LiteralPath $python -PathType Leaf)) { throw "python.exe absent de $source" }
    $hasSFace = Test-Path -LiteralPath (Join-Path $root 'sface/model.onnx') -PathType Leaf
    if ($RequireSFace -and !$hasSFace) { throw "Poids SFace absents de $source." }

    function Invoke-Runtime([string[]]$Arguments, [byte[]]$InputBytes) {
        $start = [Diagnostics.ProcessStartInfo]::new($python)
        $start.UseShellExecute = $false
        $start.CreateNoWindow = $true
        $start.WorkingDirectory = $root
        $start.Environment.Clear()
        $start.Environment['SystemRoot'] = $env:SystemRoot
        $start.Environment['PATH'] = ''
        $start.RedirectStandardInput = $true
        $start.RedirectStandardOutput = $true
        $start.RedirectStandardError = $true
        foreach ($arg in $Arguments) { $start.ArgumentList.Add($arg) }
        $process = [Diagnostics.Process]::Start($start)
        try {
            $out = $process.StandardOutput.ReadToEndAsync()
            $err = $process.StandardError.ReadToEndAsync()
            if ($InputBytes) { $process.StandardInput.BaseStream.Write($InputBytes) }
            $process.StandardInput.BaseStream.Close()
            if (!$process.WaitForExit(15000)) {
                $process.Kill()
                $process.WaitForExit()
                throw 'Délai dépassé pendant la vérification du runtime Python.'
            }
            if ($process.ExitCode -ne 0) { throw "Échec ($($process.ExitCode)) : $($err.GetAwaiter().GetResult())" }
            $out.GetAwaiter().GetResult()
        } finally {
            $process.Dispose()
        }
    }

    $probe = @'
import sys
import sysconfig
from pathlib import Path

root = Path.cwd()
if sys.implementation.name != 'cpython' or sys.version_info[:3] != (3, 12, 10):
    sys.exit(f'CPython 3.12.10 attendu, version trouvee : {sys.version}')
platform = sysconfig.get_platform()
if platform != 'win-amd64':
    sys.exit(f'CPython Windows AMD64 attendu, plateforme trouvee : {platform}')
if Path(sys.executable) != root / 'python.exe' or Path(sys.prefix) != root or Path(sys.base_prefix) != root:
    sys.exit(f'Interpreteur ou prefixes hors du runtime : {sys.executable}, {sys.prefix}, {sys.base_prefix}')
if any(not Path(path).is_relative_to(root) for path in sys.path):
    sys.exit(f'Chemins de modules hors du runtime : {sys.path}')
'@
    Invoke-Runtime @('-I', '-B', '-S', '-c', $probe) $null | Out-Null
    $code = "import sys,runpy;sys.path.insert(0,'worker');runpy.run_module('core',run_name='__main__')"
    $workerArguments = @('-I', '-B', '-S', '-u', '-c', $code, '--stdio')
    $helloFrame = '{"version":1,"id":"verify","method":"hello","params":{}}' + "`n"
    $reply = Invoke-Runtime $workerArguments ([Text.Encoding]::UTF8.GetBytes($helloFrame))
    $hello = $reply | ConvertFrom-Json
    if ($hello.version -ne 1 -or $hello.id -cne 'verify' -or 1 -notin $hello.result.versions) {
        throw 'Réponse de négociation V1 inattendue.'
    }
    'OK : CPython 3.12.10 AMD64 embarqué négocie V1 avec un PATH vide.'
    if ($FacePreview -or $RequireSFace) {
        $checkMediaFoundation = @'
from ctypes import WinDLL

# These are native imports of the pinned Windows OpenCV wheel.
for library in ("mfplat.dll", "mf.dll", "mfreadwrite.dll"):
    try:
        WinDLL(library, winmode=0x800)  # LOAD_LIBRARY_SEARCH_SYSTEM32
    except OSError as error:
        raise SystemExit(
            f"Media Foundation indisponible pour OpenCV ({library}): {error} "
            "Sur Windows N, installer le Media Feature Pack et redemarrer."
        )
'@
        Invoke-Runtime @('-I', '-B', '-S', '-X', 'utf8', '-c', $checkMediaFoundation) $null | Out-Null
        'OK : les bibliothèques Media Foundation requises par OpenCV sont chargeables.'

        $makePreview = @'
from base64 import b64encode
from io import BytesIO
from PIL import Image

preview = BytesIO()
Image.new("RGB", (160, 160)).save(preview, format="JPEG")
print(b64encode(preview.getvalue()).decode("ascii"))
'@
        $encoded = Invoke-Runtime @('-I', '-B', '-S', '-c', $makePreview) $null
        $jpeg = [Convert]::FromBase64String($encoded)
        function Invoke-FacePreview([string]$Model, [string]$ModelVersion, [string]$Regions = '') {
            $token = [guid]::NewGuid().ToString()
            $inferFrame = @"
{"version":1,"id":"infer","method":"infer","params":{"model":"$Model","model_version":"$ModelVersion","items":[{"item_id":"blank","input_ref":"$token"}]}}
"@ + "`n"
            # Octets JPEG, éventuels repères, puis trames V1. Aucun chemin d’image.
            $payload = $jpeg + [Text.Encoding]::UTF8.GetBytes($Regions + $helloFrame + $inferFrame)
            $reply = Invoke-Runtime ($workerArguments + @("--$Model-preview", $token, "$($jpeg.Length)")) $payload
            $frames = $reply.TrimEnd("`r", "`n") -split '\r?\n'
            if ($frames.Count -ne 2) { throw "Deux réponses V1 attendues pour la sonde $Model." }
            $hello = $frames[0] | ConvertFrom-Json
            $infer = $frames[1] | ConvertFrom-Json
            $models = $hello.result.models
            $devices = $hello.result.devices
            $items = $infer.result.items
            if ($hello.version -ne 1 -or $hello.id -cne 'verify' -or 1 -notin $hello.result.versions -or
                $devices.Count -ne 1 -or $devices[0] -cne 'cpu' -or $models.Count -ne 1 -or
                $models[0].model -cne $Model -or $models[0].model_version -cne $ModelVersion) {
                throw "Capacités V1 inattendues pour la sonde $Model CPU."
            }
            if ($infer.version -ne 1 -or $infer.id -cne 'infer' -or $infer.result.model_version -cne $ModelVersion -or
                $items.Count -ne 1 -or $items[0].item_id -cne 'blank' -or !$items[0].output) {
                throw "Résultat V1 inattendu pour la sonde $Model CPU."
            }
            $items[0].output
        }
        $detection = Invoke-FacePreview 'yunet' '2023mar'
        if ($detection.faces -isnot [array] -or $detection.faces.Count -ne 0) {
            throw 'Résultat V1 inattendu pour le JPEG synthétique sans visage.'
        }
        'OK : le worker YuNet CPU traite un JPEG synthétique sur stdin avec un PATH vide.'
        if ($hasSFace) {
            $regions = '{"blank":[[0.35,0.38],[0.65,0.38],[0.50,0.53],[0.39,0.68],[0.61,0.68]]}' + "`n"
            $encoding = Invoke-FacePreview 'sface' '2021dec' $regions
            $vector = $encoding.embedding
            if ($vector -isnot [array] -or $vector.Count -ne 128 -or
                @($vector | Where-Object { $_ -isnot [double] -or ![double]::IsFinite($_) }).Count -or
                !@($vector | Where-Object { $_ -ne 0 }).Count) {
                throw 'Vecteur SFace inattendu pour les repères synthétiques.'
            }
            'OK : le worker SFace CPU renvoie un vecteur de 128 valeurs finies sur stdin avec un PATH vide.'
        }
    }
} finally {
    if ($temp -and (Test-Path -LiteralPath $temp)) { Remove-Item -LiteralPath $temp -Recurse -Force }
}
