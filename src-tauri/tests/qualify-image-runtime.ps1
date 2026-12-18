# Vérifie qu'un runtime d'application contient les deux moteurs visibles dans la visionneuse.
[CmdletBinding(DefaultParameterSetName='Application')]
param(
    [Parameter(Mandatory, ParameterSetName='Application')][string]$AppExecutable,
    [Parameter(Mandatory, ParameterSetName='Runtime')][string]$RuntimeRoot,
    [switch]$FacesOnly
)

$ErrorActionPreference = 'Stop'
if ($PSCmdlet.ParameterSetName -eq 'Application') {
    $application = Get-Item -LiteralPath $AppExecutable
    if ($application.PSIsContainer) { throw 'AppExecutable doit désigner le binaire Tauri.' }
    $runtimePath = Join-Path $application.DirectoryName 'worker-runtime'
} else {
    $runtimePath = $RuntimeRoot
}

$runtime = Get-Item -LiteralPath $runtimePath -ErrorAction Stop
if (!$runtime.PSIsContainer) { throw 'worker-runtime doit être un dossier.' }
$runtimePath = $runtime.FullName

$requiredFiles = @(
    'python.exe', 'python312.dll', 'python3.dll', 'python312._pth',
    'worker/core/__main__.py', 'worker/core/stdio.py', 'worker/core/inference.py',
    'worker/core/batches.py', 'worker/core/preview.py',
    'contracts/v1/error-codes.json',
    'worker/faces/stdio_detector.py', 'yunet/model.onnx',
    'packages/cv2/__init__.py', 'packages/numpy/__init__.py', 'packages/PIL/__init__.py'
)
if (!$FacesOnly) {
    $requiredFiles += @(
        'worker/objects/stdio_detector.py', 'worker/objects/evaluation_native.py',
        'worker/objects/detections.py', 'worker/objects/regions.py', 'worker/objects/labels_fr.py',
        'model.onnx', 'config.json', 'preprocessor_config.json', 'provider.txt',
        'reference.py', 'detections.py',
        'eval-packages/numpy/__init__.py', 'eval-packages/PIL/__init__.py',
        'eval-packages/onnxruntime/__init__.py', 'eval-packages/onnxruntime/capi/onnxruntime.dll'
    )
}
$missing = @($requiredFiles | Where-Object { !(Test-Path -LiteralPath (Join-Path $runtimePath $_) -PathType Leaf) })
if ($missing.Count) {
    throw "Runtime incomplet : $($missing -join ', ')"
}

$python = Join-Path $runtimePath 'python.exe'
$probe = @'
import hashlib, json, os, sys
from pathlib import Path

root = Path(sys.argv[1]).resolve()
runtime_paths = {Path(path).resolve() for path in sys.path if path}
if (root / "packages").resolve() not in runtime_paths:
    print("python312._pth ne rend pas les dépendances packages visibles au worker.", file=sys.stderr)
    raise SystemExit(1)
sys.path[:0] = [str(root), str(root / "worker")]
for path in (root / "packages", root / "packages" / "cv2", root / "packages" / "numpy.libs",
             root / "eval-packages" / "onnxruntime" / "capi"):
    if path.is_dir():
        os.add_dll_directory(str(path))

def fail(message):
    print(message, file=sys.stderr)
    raise SystemExit(1)

def sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()

if sys.version_info[:2] != (3, 12):
    fail("Python embarqué attendu : 3.12.")
yunet = root / "yunet" / "model.onnx"
if yunet.stat().st_size != 232589 or sha256(yunet) != "8f2383e4dd3cfbb4553ea8718107fc0423210dc964f9f4280604804ed2552fa4":
    fail("Poids YuNet absents ou empreinte incorrecte.")

import core
import faces.stdio_detector

import cv2
import numpy

if sys.argv[2] == "faces":
    from PIL import Image
    from faces.stdio_detector import PreviewDetector
    from types import SimpleNamespace
    detector = PreviewDetector(yunet, "blank", Image.new("RGB", (160, 160)))
    item = SimpleNamespace(input_ref="blank", item_id="blank")
    if detector.infer_batch("yunet", "2023mar", [item]) != {"blank": {"faces": []}}:
        fail("Résultat inattendu sur le témoin synthétique.")
    print("Runtime facial conforme, témoin synthétique sans visage.")
    raise SystemExit(0)

import objects.stdio_detector
sys.path.insert(0, str(root / "eval-packages"))
import onnxruntime as ort
from PIL import Image
import reference
from objects.labels_fr import SLUGS

if not hasattr(cv2, "FaceDetectorYN"):
    fail("OpenCV embarqué ne fournit pas FaceDetectorYN.")
if not hasattr(Image, "open") or not hasattr(numpy, "asarray"):
    fail("Pillow ou NumPy embarqué est incomplet.")
if not {"CPUExecutionProvider", "DmlExecutionProvider"}.intersection(ort.get_available_providers()):
    fail("ONNX Runtime ne fournit aucun fournisseur attendu.")

model = root / "model.onnx"
if sha256(model) != "b1a6aa26c56b7838b02c2b5fa66d312deee1295095ea5e85f5679a6f41eee855":
    fail("Poids RT-DETR absents ou empreinte incorrecte.")
reference.verify_files(root, {
    "model.onnx": "b1a6aa26c56b7838b02c2b5fa66d312deee1295095ea5e85f5679a6f41eee855",
    "config.json": reference.MODEL_FILES["config.json"],
    "preprocessor_config.json": reference.MODEL_FILES["preprocessor_config.json"],
})
expected = {str(index): slug for index, slug in enumerate(SLUGS)}
if json.loads((root / "config.json").read_text(encoding="utf-8"))["id2label"] != expected:
    fail("Le vocabulaire RT-DETR ne correspond pas aux libellés attendus.")
provider = (root / "provider.txt").read_text(encoding="ascii").strip()
if provider not in {"CPUExecutionProvider", "DmlExecutionProvider"} or provider not in ort.get_available_providers():
    fail("Le fournisseur configuré est absent de cet ONNX Runtime.")
print("Runtime objets et visages conforme.")
'@

$start = [Diagnostics.ProcessStartInfo]::new($python)
$start.UseShellExecute = $false
$start.WorkingDirectory = $runtimePath
$start.Environment.Clear()
foreach ($key in @('LOCALAPPDATA', 'SystemDrive', 'SystemRoot', 'USERPROFILE', 'windir')) {
    $value = [Environment]::GetEnvironmentVariable($key)
    if (!$value) { throw "Variable Windows requise absente : $key" }
    $start.Environment[$key] = $value
}
$start.RedirectStandardOutput = $true
$start.RedirectStandardError = $true
$mode = if ($FacesOnly) { 'faces' } else { 'all' }
foreach ($argument in @('-I', '-B', '-S', '-c', $probe, $runtimePath, $mode)) {
    $start.ArgumentList.Add($argument)
}
$process = [Diagnostics.Process]::Start($start)
try {
    $stdout = $process.StandardOutput.ReadToEndAsync()
    $stderr = $process.StandardError.ReadToEndAsync()
    if (!$process.WaitForExit(30000)) {
        $process.Kill()
        throw 'Délai dépassé pendant la vérification des imports du worker.'
    }
    if ($process.ExitCode -ne 0) {
        throw "Runtime d'analyse invalide : $($stderr.GetAwaiter().GetResult().Trim())"
    }
    $stdout.GetAwaiter().GetResult().Trim()
} finally {
    $process.Dispose()
}
