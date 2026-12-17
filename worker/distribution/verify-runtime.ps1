#requires -Version 7.4
# Vérifie qu'un runtime préparé (sortie de prepare-runtime.ps1) démarre le worker une fois copié
# ailleurs, sans aucun Python système visible. N'écrit que dans un dossier temporaire.
[CmdletBinding()]
param([Parameter(Mandatory)][string]$Runtime)

$ErrorActionPreference = 'Stop'
$source = (Get-Item -LiteralPath $Runtime).FullName
$temp = Join-Path ([IO.Path]::GetTempPath()) ('dist004-verify-' + [guid]::NewGuid().ToString('N'))
try {
    Copy-Item -LiteralPath $source -Destination $temp -Recurse
    $python = Join-Path $temp 'python.exe'
    if (!(Test-Path -LiteralPath $python)) { throw "python.exe absent de $source" }

    function Invoke-Runtime([string[]]$Arguments, [string]$Line) {
        $start = [Diagnostics.ProcessStartInfo]::new($python)
        $start.UseShellExecute = $false
        $start.WorkingDirectory = $temp
        # Seul le dossier système Windows reste visible : aucun Python installé n'y vit.
        $start.Environment.Clear()
        $start.Environment['SystemRoot'] = $env:SystemRoot
        $start.Environment['PATH'] = Join-Path $env:SystemRoot 'System32'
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
            if (!$process.WaitForExit(15000)) { $process.Kill(); throw 'Délai dépassé.' }
            if ($process.ExitCode -ne 0) { throw "Échec ($($process.ExitCode)) : $($err.GetAwaiter().GetResult())" }
            $out.GetAwaiter().GetResult()
        } finally {
            $process.Dispose()
        }
    }

    $prefix = (Invoke-Runtime @('-I', '-c', 'import sys;print(sys.prefix)') $null).Trim()
    if (-not $prefix.StartsWith($temp, [StringComparison]::OrdinalIgnoreCase)) {
        throw "Le runtime utilise un autre Python : $prefix"
    }
    $code = "import sys,runpy;sys.path.insert(0,'worker');runpy.run_module('core',run_name='__main__')"
    $reply = Invoke-Runtime @('-I', '-B', '-S', '-u', '-c', $code, '--stdio') '{"version":1,"id":"verify","method":"hello","params":{}}'
    $hello = $reply | ConvertFrom-Json
    if ($hello.version -ne 1 -or $hello.id -cne 'verify' -or 1 -notin $hello.result.versions) {
        throw 'Réponse de négociation V1 inattendue.'
    }
    'OK : le runtime embarqué négocie V1 sans Python système.'
} finally {
    if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp -Recurse -Force }
}
