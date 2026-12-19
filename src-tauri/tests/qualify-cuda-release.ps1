param(
    [Parameter(Mandatory)][string]$TestBinary,
    [Parameter(Mandatory)][string]$CudaPython
)

$ErrorActionPreference = 'Stop'
$test = 'library::background_jobs::tests::cuda_adopts_schedule_edit_while_face_job_stays_paused'
$binary = (Resolve-Path -LiteralPath $TestBinary).Path
$python = (Resolve-Path -LiteralPath $CudaPython).Path
$tests = & $binary --list --exact $test
if ($LASTEXITCODE -ne 0 -or "$test`: test" -notin $tests) {
    throw "Recette CUDA absente du binaire $binary"
}

function Get-DedicatedBytes([int]$WorkerId) {
    $rows = Get-CimInstance Win32_PerfRawData_GPUPerformanceCounters_GPUProcessMemory `
        -Filter "Name LIKE 'pid[_]${WorkerId}[_]%'"
    [long](($rows | Measure-Object DedicatedUsage -Sum).Sum)
}

$peak = @{}
$previous = $env:PHOTO_FINDER_GPU_TEST_PYTHON
try {
    $env:PHOTO_FINDER_GPU_TEST_PYTHON = $python
    $run = Start-Process -FilePath $binary -ArgumentList '--ignored','--exact',$test `
        -PassThru -WindowStyle Hidden
    while (!$run.HasExited) {
        $workers = Get-CimInstance Win32_Process -Filter "ParentProcessId = $($run.Id) AND Name = 'python.exe'"
        foreach ($worker in $workers) {
            if ($worker.ExecutablePath -ne $python) { continue }
            $id = [int]$worker.ProcessId
            $peak[$id] = [Math]::Max([long]$peak[$id], (Get-DedicatedBytes $id))
        }
        Start-Sleep -Milliseconds 50
    }
    if ($run.ExitCode -ne 0) { throw "Échec de la recette CUDA (code $($run.ExitCode))" }
} finally {
    $env:PHOTO_FINDER_GPU_TEST_PYTHON = $previous
}

if ($peak.Count -ne 2) { throw "Deux processus de lot attendus, $($peak.Count) observé(s)." }
foreach ($id in $peak.Keys) {
    if ($peak[$id] -le 0) { throw "Aucune allocation GPU dédiée observée pour le PID $id." }
    $deadline = [Diagnostics.Stopwatch]::StartNew()
    do {
        $remaining = Get-DedicatedBytes $id
        if ($remaining -eq 0) { break }
        Start-Sleep -Milliseconds 100
    } while ($deadline.Elapsed.TotalSeconds -lt 5)
    if ($remaining -ne 0) { throw "PID $id : $remaining octets GPU dédiés encore attribués." }
    Write-Output "pid=$id sampled_max_dedicated_bytes=$($peak[$id]) after_run_dedicated_bytes=$remaining"
}
