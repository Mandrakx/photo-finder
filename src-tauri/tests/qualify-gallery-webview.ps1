# Run from PowerShell 7 on an interactive Windows desktop, after building the frontend.
# RuntimeRoot is the already-qualified worker-runtime containing Strawberry Perl and ExifTool.
[CmdletBinding(DefaultParameterSetName='Gallery')]
param(
    [Parameter(Mandatory, ParameterSetName='AdjacentIndex')][string]$IndexingExecutable,
    [Parameter(ParameterSetName='AdjacentIndex')][switch]$MetadataRecovery,
    [Parameter(Mandatory, ParameterSetName='Gallery')]
    [Parameter(Mandatory, ParameterSetName='FaceJobs')][string]$RuntimeRoot,
    [Parameter(Mandatory, ParameterSetName='FaceJobs')][string]$FaceJobFixtures,
    [Parameter(ParameterSetName='FaceJobs')][switch]$FaceJobControls,
    [Parameter(ParameterSetName='FaceJobs')][switch]$FaceJobLowUsage,
    [Parameter(ParameterSetName='FaceJobs')][switch]$FaceJobGpuUnavailable,
    [Parameter(ParameterSetName='FaceJobs')][switch]$FaceJobActivity,
    [Parameter(ParameterSetName='FaceJobs')][switch]$FaceJobRunNow,
    [Parameter(ParameterSetName='FaceJobs')][switch]$FaceJobCombined,
    [Parameter(ParameterSetName='FaceJobs')][switch]$FaceJobSchedule,
    [Parameter(ParameterSetName='FaceJobs')][switch]$FaceJobPlanningSwitch,
    [Parameter(ParameterSetName='FaceJobs')][switch]$FaceJobSchedulePause,
    [Parameter(ParameterSetName='FaceJobs')][switch]$FaceJobScheduleOpening,
    [Parameter(ParameterSetName='FaceJobs')][switch]$FaceJobScheduleClosing,
    [Parameter(ParameterSetName='FaceJobs')][switch]$FaceJobNavigation,
    [Parameter(ParameterSetName='FaceJobs')][switch]$FaceJobViewerClose,
    [Parameter(Mandatory, ParameterSetName='Schedule')][switch]$ScheduleSettings,
    [Parameter(Mandatory, ParameterSetName='Cuda')][string]$CudaPython,
    [Parameter(Mandatory, ParameterSetName='ScheduledObjects')][string]$ScheduledObjectsRoot,
    [string]$Project = (Split-Path (Split-Path $PSScriptRoot)),
    [string]$FrontendDist = (Join-Path $Project 'dist'),
    [Parameter(ParameterSetName='Gallery')][string]$SemanticQualificationRoot,
    [Parameter(Mandatory, ParameterSetName='FacePair')][string]$FacePairAlbum,
    [Parameter(ParameterSetName='FaceAlbum')][switch]$GroupSelection,
    [Parameter(Mandatory, ParameterSetName='ScheduledGroups')][switch]$ScheduledGroups,
    [Parameter(Mandatory, ParameterSetName='ScheduledReview')][switch]$ScheduledReview,
    [Parameter(Mandatory, ParameterSetName='ScheduledGroups')]
    [Parameter(Mandatory, ParameterSetName='ScheduledReview')]
    [Parameter(Mandatory, ParameterSetName='FaceAlbum')][string]$FaceAlbum,
    [Parameter(Mandatory, ParameterSetName='Faces')]
    [Parameter(Mandatory, ParameterSetName='InstalledFaces')][string]$FaceFixtures,
    [Parameter(Mandatory, ParameterSetName='InstalledFaces')][string]$ReleaseTargetDirectory,
    [Parameter(ParameterSetName='Faces')][string]$ManualFacePortrait,
    [Parameter(ParameterSetName='Faces')][switch]$HideFalseFace,
    [Parameter(ParameterSetName='Faces')][string]$FaceEngineRuntime,
    [Parameter(ParameterSetName='Faces')][string]$FaceEngineAnnotations,
    [Parameter(ParameterSetName='Faces')][string]$FaceReference,
    [Parameter(ParameterSetName='Faces')][ValidateSet('Runtime','Weights')][string]$FaceOmission,
    [Parameter(ParameterSetName='Gallery')][switch]$FolderTree
)
$ErrorActionPreference = 'Stop'
if ($FaceEngineAnnotations -and !$FaceEngineRuntime) {
    throw 'La recette annotée requiert un runtime facial.'
}
if (@($FaceJobPlanningSwitch, $FaceJobRunNow, $FaceJobGpuUnavailable, $FaceJobNavigation, $FaceJobViewerClose, $FaceJobControls, $FaceJobLowUsage, $FaceJobActivity, $FaceJobCombined, $FaceJobSchedule, $FaceJobSchedulePause, $FaceJobScheduleOpening, $FaceJobScheduleClosing).Where({ $_ }).Count -gt 1) {
    throw 'Choisir une seule recette de travaux faciaux.'
}
# Build a unique native application identifier, so both launches share only this test's catalog.
$case = 'int014' + [guid]::NewGuid().ToString('N')
$identifier = "io.github.mandrakx.$case"

$profileParent = [Environment]::GetFolderPath('LocalApplicationData')

$profile = Join-Path $profileParent $identifier
if (Test-Path -LiteralPath $profile) { throw 'Profil de recette déjà présent.' }
$base = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) $case)
Write-Output "Recette $case"
if ($IndexingExecutable) {
    $exe = (Resolve-Path -LiteralPath $IndexingExecutable).Path
    $runtime = Join-Path (Split-Path $exe) 'worker-runtime'
    foreach ($file in 'strawberry/perl/bin/perl.exe','exiftool/exiftool','python.exe','yunet/model.onnx','sface/model.onnx') {
        if (!(Test-Path -LiteralPath (Join-Path $runtime $file) -PathType Leaf)) {
            throw "Fichier manquant dans le runtime adjacent : $file"
        }
    }
    Write-Output "Binaire Cargo : $exe · runtime : $runtime"
    & (Join-Path $PSScriptRoot 'support/gallery-webview.ps1') -Case $case -Project $Project -AppExecutable $exe -AdjacentIndex -MetadataRecovery:$MetadataRecovery
    return
}
$previousConfig = $env:TAURI_CONFIG
try {
    $frontend = [IO.Path]::GetRelativePath((Join-Path $Project 'src-tauri'), (Resolve-Path -LiteralPath $FrontendDist).Path)
    if ([IO.Path]::IsPathRooted($frontend)) { throw 'Le frontend et le projet doivent partager le même volume.' }
    $env:TAURI_CONFIG = @{ identifier=$identifier; build=@{ frontendDist=$frontend.Replace('\','/') } } | ConvertTo-Json -Compress
    $manifest = Join-Path $Project 'src-tauri/Cargo.toml'
    $buildOptions = @()
    if ($CudaPython -or $FaceJobGpuUnavailable -or $FaceJobControls -or $FaceJobNavigation -or $FaceJobViewerClose -or $FaceJobScheduleClosing -or $FaceJobActivity) { $buildOptions = @('--features', 'webview-face-job-qualification') }
    if ($ReleaseTargetDirectory) { $buildOptions = @('--release', '--target-dir', $ReleaseTargetDirectory) }
    $build = cargo build @buildOptions --locked --manifest-path $manifest --bin photo-finder --message-format=json-render-diagnostics
    if ($LASTEXITCODE) { throw 'Compilation de la recette impossible.' }
    $binary = $build | ConvertFrom-Json | Where-Object { $_.executable -and $_.target.name -eq 'photo-finder' } | Select-Object -ExpandProperty executable -Last 1
    if ($ReleaseTargetDirectory) {
        $pack = Join-Path $Project 'worker/distribution/build-windows-installer.ps1'
        $installer = & $pack -ReleaseDirectory (Split-Path $binary) | Select-Object -Last 1
        $destination = Join-Path $base 'Photo Finder'
        $setup = Start-Process -FilePath $installer.FullName -ArgumentList "/S /D=$destination" -Wait -PassThru -WindowStyle Hidden
        if ($setup.ExitCode) { throw "Installation de recette en échec ($($setup.ExitCode))." }
        $exe = (Get-Item -LiteralPath (Join-Path $destination 'photo-finder.exe')).FullName
        Write-Output "Visionneuse installée : $exe"
        $launch = @{ AppExecutable = $exe; FaceFixtures = $FaceFixtures }
    } elseif ($FacePairAlbum) {
        $launch = @{ AppExecutable = $binary; FacePairAlbum = $FacePairAlbum }
    } elseif ($FaceAlbum) {
        if (!(Test-Path -LiteralPath (Join-Path (Split-Path $binary) 'worker-runtime/sface/model.onnx'))) {
            throw 'Poids SFace absents du runtime adjacent.'
        }
        $launch = @{ AppExecutable = $binary; FaceAlbum = $FaceAlbum; GroupSelection = $GroupSelection; ScheduledReview = $ScheduledReview; ScheduledGroups = $ScheduledGroups }
    } elseif ($FaceFixtures) {
        $exe = $binary
        $runtime = Join-Path (Split-Path $binary) 'worker-runtime'
        if ($FaceEngineRuntime) {
            $runtime = (Resolve-Path -LiteralPath $FaceEngineRuntime).Path
            if ((Split-Path $runtime -Leaf) -ne 'worker-runtime') {
                throw 'Le runtime facial qualifié doit se nommer worker-runtime.'
            }
            # La copie du runtime perd les droits utilisés par le worker Windows.
            $exe = Join-Path (Split-Path $runtime) "photo-finder-$case.exe"
            [IO.File]::Copy($binary, $exe, $false)
        }
        if (!(Test-Path -LiteralPath (Join-Path $runtime 'python.exe') -PathType Leaf)) {
            throw "Python embarqué absent à côté du binaire Cargo : $runtime"
        }
        $launch = @{ AppExecutable = $exe; FaceFixtures = $FaceFixtures }
        if ($ManualFacePortrait) { $launch.ManualFacePortrait = (Resolve-Path -LiteralPath $ManualFacePortrait).Path }
        if ($HideFalseFace) { $launch.HideFalseFace = $true }
        if ($FaceEngineRuntime) { $launch.FaceEngineSwitch = $true }
        if ($FaceEngineAnnotations) {
            $launch.FaceEngineAnnotations = (Resolve-Path -LiteralPath $FaceEngineAnnotations).Path
        }
        if ($FaceReference) { $launch.FaceReference = $FaceReference }
        if ($FaceOmission) {
            # Run the negative case in a fresh installation. Preserve the Cargo build for normal launches.
            $exe = Join-Path $base 'photo-finder.exe'
            [IO.File]::Copy($binary, $exe, $false)
            if ($FaceOmission -eq 'Weights') {
                $model = Get-Item -LiteralPath (Join-Path $runtime 'yunet/model.onnx') -ErrorAction Stop
                $copy = Join-Path $base 'worker-runtime'
                robocopy.exe $runtime $copy /E /XF $model.FullName /NFL /NDL /NJH /NJS | Out-Null
                if ($LASTEXITCODE -ge 8 -or (Test-Path -LiteralPath (Join-Path $copy 'yunet/model.onnx')) -or
                    !(Test-Path -LiteralPath (Join-Path $copy 'python.exe') -PathType Leaf)) {
                    throw 'Installation de recette sans poids YuNet incomplète.'
                }
            }
            $launch.AppExecutable = $exe
            $launch.FaceOmission = $FaceOmission
        }
    } else {
        $exe = Join-Path $base 'photo-finder.exe'
        [IO.File]::Copy($binary, $exe, $false)
        $launch = @{ AppExecutable = $exe; RuntimeRoot = $RuntimeRoot; SemanticQualificationRoot = $SemanticQualificationRoot; FolderTree = $FolderTree }
        if ($ScheduledObjectsRoot) {
            $launch.ScheduledObjectsRoot = $ScheduledObjectsRoot
            $launch.RuntimeRoot = Join-Path $ScheduledObjectsRoot 'worker-runtime'
        }
        if ($CudaPython) { $launch.CudaPython = (Resolve-Path -LiteralPath $CudaPython).Path }
        if ($ScheduleSettings) { $launch.ScheduleSettings = $true }
        if ($FaceJobFixtures) { $launch.FaceJobFixtures = $FaceJobFixtures }
        if ($FaceJobNavigation) { $launch.FaceJobNavigation = $true }
        if ($FaceJobViewerClose) { $launch.FaceJobViewerClose = $true }
        if ($FaceJobControls) { $launch.FaceJobControls = $true }
        if ($FaceJobActivity) { $launch.FaceJobActivity = $true }
        if ($FaceJobRunNow) { $launch.FaceJobRunNow = $true }
        if ($FaceJobCombined) { $launch.FaceJobCombined = $true }
        if ($FaceJobGpuUnavailable) { $launch.FaceJobGpuUnavailable = $true }
        if ($FaceJobRunNow -or $FaceJobGpuUnavailable -or $FaceJobLowUsage -or $FaceJobActivity -or $FaceJobCombined) { $launch.FaceJobLowUsage = $true }
        if ($FaceJobScheduleClosing) { $launch.FaceJobScheduleClosing = $true }
        if ($FaceJobScheduleOpening -or $FaceJobCombined) { $launch.FaceJobScheduleOpening = $true }
        if ($FaceJobRunNow -or $FaceJobCombined -or $FaceJobSchedule -or $FaceJobSchedulePause -or $FaceJobScheduleOpening -or $FaceJobScheduleClosing) { $launch.FaceJobSchedule = $true }
        if ($FaceJobPlanningSwitch) {
            $launch.FaceJobPlanningSwitch = $true
            $launch.FaceJobSchedule = $true
        }
        if ($FaceJobSchedulePause -or $FaceJobPlanningSwitch) { $launch.FaceJobSchedulePause = $true }
    }
} finally { $env:TAURI_CONFIG = $previousConfig }

& (Join-Path $PSScriptRoot 'support/gallery-webview.ps1') -Case $case -Project $Project @launch
