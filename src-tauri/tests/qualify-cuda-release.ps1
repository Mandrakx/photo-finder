#Requires -Version 7.0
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
$info = [Diagnostics.ProcessStartInfo]::new($binary)
$info.UseShellExecute = $false
$info.CreateNoWindow = $true
$info.RedirectStandardInput = $true
$info.RedirectStandardError = $true
$info.Environment['PHOTO_FINDER_GPU_TEST_PYTHON'] = $python
$info.Environment['PHOTO_FINDER_OBSERVE_CUDA_RELEASE'] = '1'
foreach ($arg in '--ignored','--exact',$test,'--nocapture') { $info.ArgumentList.Add($arg) }

$run = [Diagnostics.Process]::Start($info)
$confirmed = $false
$clock = [Diagnostics.Stopwatch]::StartNew()
try {
    $line = $run.StandardError.ReadLineAsync()
    while (!$run.HasExited) {
        if ($clock.Elapsed.TotalSeconds -gt 90) { throw 'Délai de recette CUDA dépassé.' }
        $workers = Get-CimInstance Win32_Process -Filter "ParentProcessId = $($run.Id) AND Name = 'python.exe'"
        foreach ($worker in $workers) {
            if ($worker.ExecutablePath -ne $python) { continue }
            $id = [int]$worker.ProcessId
            $peak[$id] = [Math]::Max([long]$peak[$id], (Get-DedicatedBytes $id))
        }
        while ($line.IsCompleted) {
            $message = $line.GetAwaiter().GetResult()
            if ($null -eq $message) { break }
            Write-Output $message
            if ($message -eq 'cuda_second_batch_waiting') {
                if ($peak.Count -ne 1) { throw 'Un seul processus CUDA attendu avant reprise.' }
                $first = @($peak.Keys)[0]
                if ($peak[$first] -le 0) { throw 'Aucune allocation dédiée observée avant suspension.' }
                $wait = [Diagnostics.Stopwatch]::StartNew()
                while ((Get-DedicatedBytes $first) -ne 0) {
                    if ($wait.Elapsed.TotalSeconds -gt 5) { throw 'Mémoire CUDA encore attribuée pendant la suspension.' }
                    Start-Sleep -Milliseconds 50
                }
                Write-Output "pid=$first while_second_waits_dedicated_bytes=0"
                $confirmed = $true
                $run.StandardInput.WriteLine('resume')
            }
            $line = $run.StandardError.ReadLineAsync()
        }
        Start-Sleep -Milliseconds 50
    }
    $last = $line.GetAwaiter().GetResult()
    if ($last) { Write-Output $last }
    Write-Output $run.StandardError.ReadToEnd()
    if ($run.ExitCode -ne 0) { throw "Échec de la recette CUDA (code $($run.ExitCode))" }
    if (!$confirmed) { throw 'Restitution entre lots non observée.' }
} finally {
    if (!$run.HasExited) { $run.Kill($true) }
    $run.Dispose()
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
