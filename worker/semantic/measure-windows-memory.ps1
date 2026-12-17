# Mesure du témoin SRC-001-B dans une racine LPAC préparée selon evaluation.md.
param([Parameter(Mandatory)][string]$QualificationRoot, [switch]$Onnx, [switch]$DisableGraphOptimizations)

$ErrorActionPreference = 'Stop'
if ($DisableGraphOptimizations -and -not $Onnx) { throw 'Cette option exige -Onnx.' }
$root = (Resolve-Path -LiteralPath $QualificationRoot).Path
$runtime = Join-Path $root 'worker-runtime'
$python = (Get-Item -LiteralPath (Join-Path $runtime 'python.exe')).FullName
$inputs = @{
    'evaluation.py' = 'windows_full_corpus.py'
    'windows_cpu_probe.py' = 'windows_cpu_probe.py'
    'evaluation_corpus.py' = 'evaluation_corpus.py'
    'results.json' = 'results.json'
}
if ($Onnx) {
    $inputs.Remove('windows_cpu_probe.py')
    $inputs['evaluation.py'] = 'windows_onnx_corpus.py'
    $inputs['windows_full_corpus.py'] = 'windows_full_corpus.py'
    if ($DisableGraphOptimizations) {
        $inputs['windows_onnx_corpus.py'] = 'windows_onnx_corpus.py'
        $inputs['evaluation.py'] = 'windows_onnx_unoptimized.py'
    }
}
foreach ($file in $inputs.Keys) {
    $actual = Get-FileHash -LiteralPath (Join-Path $runtime $file)
    $expected = Get-FileHash -LiteralPath (Join-Path $PSScriptRoot $inputs[$file])
    if ($actual.Hash -ne $expected.Hash) { throw "Copie de qualification différente : $file" }
}

$start = [Diagnostics.ProcessStartInfo]::new((Join-Path $root 'qualify.exe'))
$start.Arguments = '--ignored --exact worker::windows::tests::confined_model_evaluation --nocapture'
$start.WorkingDirectory = $root
$start.UseShellExecute = $false
$start.CreateNoWindow = $true
$start.RedirectStandardOutput = $true
$start.StandardOutputEncoding = [Text.Encoding]::UTF8
$runner = [Diagnostics.Process]::Start($start)
try {
    $output = $runner.StandardOutput.ReadToEndAsync()
    $samples = 0
    $peakWorkingSet = 0L
    $peakPaged = 0L
    $workerId = $null
    while (-not $runner.WaitForExit(50)) {
        foreach ($process in @(Get-Process -Name python -ErrorAction SilentlyContinue)) {
            try {
                if ($process.Path -ne $python -or $process.HasExited) { continue }
                if ($process.StartTime -lt $runner.StartTime -or
                    ($null -ne $workerId -and $workerId -ne $process.Id)) {
                    throw 'Runtime partagé avec une autre qualification.'
                }
                $workerId = $process.Id
                $peakWorkingSet = [Math]::Max($peakWorkingSet, $process.PeakWorkingSet64)
                $peakPaged = [Math]::Max($peakPaged, $process.PeakPagedMemorySize64)
                $samples++
            } finally { $process.Dispose() }
        }
    }
    $lines = $output.GetAwaiter().GetResult() -split '\r?\n'
    if ($runner.ExitCode -ne 0) { throw ($lines -join [Environment]::NewLine) }
    $report = ($lines | Where-Object { $_.StartsWith('{') }) | ConvertFrom-Json
    if ($Onnx -and $report.graph_optimizations -ne (-not $DisableGraphOptimizations)) {
        throw 'Mode ONNX inattendu.'
    }
    if ($report.ok -ne $true -or $report.images -ne 30 -or $report.results.Count -ne 20 -or
        $peakWorkingSet -le 0 -or $peakPaged -le 0) { throw 'Qualification ou mesure incomplète.' }
    [ordered]@{
        max_abs_error = ($report.results.max_abs_error | Measure-Object -Maximum).Maximum
        onnxruntime = $report.onnxruntime
        graph_optimizations = $report.graph_optimizations
        observations = $samples
        peak_working_set_bytes = $peakWorkingSet
        peak_paged_memory_bytes = $peakPaged
        image_median_ms = $report.image_median_ms
        query_median_ms = $report.query_median_ms
    } | ConvertTo-Json
} finally { $runner.Dispose() }
