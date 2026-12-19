#requires -Version 7.4
# Vérifie le démarrage avec un PATH vide, depuis une copie temporaire par défaut.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Runtime,
    [switch]$InPlace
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

    function Invoke-Runtime([string[]]$Arguments, [string]$Line) {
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
            if ($Line) { $process.StandardInput.WriteLine($Line) }
            $process.StandardInput.Close()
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
from pathlib import Path

root = Path.cwd()
if sys.implementation.name != 'cpython' or sys.version_info[:3] != (3, 12, 10):
    sys.exit(f'CPython 3.12.10 attendu, version trouvee : {sys.version}')
if Path(sys.executable) != root / 'python.exe' or Path(sys.prefix) != root or Path(sys.base_prefix) != root:
    sys.exit(f'Interpreteur ou prefixes hors du runtime : {sys.executable}, {sys.prefix}, {sys.base_prefix}')
if any(not Path(path).is_relative_to(root) for path in sys.path):
    sys.exit(f'Chemins de modules hors du runtime : {sys.path}')
'@
    Invoke-Runtime @('-I', '-B', '-S', '-c', $probe) $null | Out-Null
    $code = "import sys,runpy;sys.path.insert(0,'worker');runpy.run_module('core',run_name='__main__')"
    $reply = Invoke-Runtime @('-I', '-B', '-S', '-u', '-c', $code, '--stdio') '{"version":1,"id":"verify","method":"hello","params":{}}'
    $hello = $reply | ConvertFrom-Json
    if ($hello.version -ne 1 -or $hello.id -cne 'verify' -or 1 -notin $hello.result.versions) {
        throw 'Réponse de négociation V1 inattendue.'
    }
    'OK : CPython 3.12.10 embarqué négocie V1 avec un PATH vide.'
} finally {
    if ($temp -and (Test-Path -LiteralPath $temp)) { Remove-Item -LiteralPath $temp -Recurse -Force }
}
