# Private entry point for exercising an isolated executable built by qualify-gallery-webview.ps1.
param(
    [Parameter(Mandatory)][string]$Case,
    [Parameter(Mandatory)][string]$AppExecutable,
    [string]$RuntimeRoot,
    [Parameter(Mandatory)][string]$Project,
    [string]$SemanticQualificationRoot,
    [string]$FaceFixtures,
    [switch]$HideFalseFace,
    [switch]$FaceEngineSwitch,
    [string]$FaceEngineAnnotations,
    [string]$ManualFacePortrait,
    [string]$FaceAlbum,
    [string]$FacePairAlbum,
    [switch]$GroupSelection,
    [switch]$ScheduledReview,
    [switch]$ScheduledGroups,
    [string]$ScheduledObjectsRoot,
    [string]$FaceJobFixtures,
    [string]$CudaPython,
    [switch]$ScheduleSettings,
    [switch]$FaceJobControls,
    [switch]$FaceJobLowUsage,
    [switch]$FaceJobGpuUnavailable,
    [switch]$FaceJobActivity,
    [switch]$FaceJobRunNow,
    [switch]$FaceJobCombined,
    [switch]$FaceJobSchedule,
    [switch]$FaceJobPlanningSwitch,
    [switch]$FaceJobSchedulePause,
    [switch]$FaceJobScheduleOpening,
    [switch]$FaceJobScheduleClosing,
    [switch]$FaceJobNavigation,
    [switch]$FaceJobViewerClose,
    [string]$FaceReference,
    [ValidateSet('Runtime','Weights')][string]$FaceOmission,
    [switch]$AdjacentIndex,
    [switch]$MetadataRecovery,
    [switch]$FolderTree
)
$ErrorActionPreference = 'Stop'
if ($Case -cnotmatch '^int014[0-9a-f]{32}$') { throw 'Identifiant de recette invalide.' }
$base = Join-Path ([IO.Path]::GetTempPath()) $Case
$exe = $AppExecutable
$identifier = if ($AdjacentIndex) { "io.github.mandrakx.recette.$Case" } else { "io.github.mandrakx.$Case" }
$profile = Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) $identifier
if (Test-Path -LiteralPath $profile) { throw 'Le profil de recette existe déjà.' }
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class GalleryWindows {
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    private static extern Microsoft.Win32.SafeHandles.SafeFileHandle CreateFileW(
        string path, uint access, uint share, IntPtr security, uint creation, uint flags, IntPtr template);
    public static Microsoft.Win32.SafeHandles.SafeFileHandle BlockSourceReads(string folder) {
        // FILE_LIST_DIRECTORY, no sharing, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS.
        var handle = CreateFileW(folder, 1, 0, IntPtr.Zero, 3, 0x02000000, IntPtr.Zero);
        if (handle.IsInvalid) throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());
        return handle;
    }
    [StructLayout(LayoutKind.Sequential)]
    private struct LastInput { public uint Size, Tick; }
    [DllImport("user32.dll")] private static extern bool GetLastInputInfo(ref LastInput input);
    public static uint IdleSeconds() {
        var input = new LastInput { Size = (uint)Marshal.SizeOf(typeof(LastInput)) };
        if (!GetLastInputInfo(ref input)) throw new InvalidOperationException("GetLastInputInfo");
        return unchecked((uint)Environment.TickCount - input.Tick) / 1000;
    }
    // Signal mouse activity without moving the pointer or pressing a button.
    [DllImport("user32.dll")] private static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extra);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    public static void Drag(int x1,int y1,int x2,int y2) {
        SetCursorPos(x1,y1);
        mouse_event(2,0,0,0,UIntPtr.Zero);
        try {
            System.Threading.Thread.Sleep(120);
            SetCursorPos(x2,y2);
            System.Threading.Thread.Sleep(120);
        } finally { mouse_event(4,0,0,0,UIntPtr.Zero); }
    }
    public static void SignalActivity() { mouse_event(1, 0, 0, 0, UIntPtr.Zero); }
    private delegate bool Callback(IntPtr window, IntPtr param);
    [DllImport("user32.dll")] private static extern bool EnumWindows(Callback callback, IntPtr param);
    [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr window, out int pid);
    [DllImport("user32.dll")] private static extern bool EnumChildWindows(IntPtr parent, Callback callback, IntPtr param);
    [DllImport("user32.dll")] private static extern int GetDlgCtrlID(IntPtr window);
    [DllImport("user32.dll")] private static extern bool IsWindowEnabled(IntPtr window);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
    [DllImport("user32.dll")] private static extern bool PostMessage(IntPtr window, uint message, IntPtr wparam, IntPtr lparam);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] private static extern int GetClassName(IntPtr window, System.Text.StringBuilder text, int length);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] private static extern IntPtr SendMessage(IntPtr window, uint message, IntPtr wparam, string value);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] private static extern IntPtr SendMessage(IntPtr window, uint message, IntPtr wparam, System.Text.StringBuilder text);
    public static bool SetFolder(IntPtr parent, string folder) {
        bool set = false;
        EnumChildWindows(parent, (window, param) => {
            var name = new System.Text.StringBuilder(100);
            GetClassName(window, name, name.Capacity);
            if (name.ToString() == "Edit" && GetDlgCtrlID(window) == 1152) {
                SendMessage(window, 0x000C, IntPtr.Zero, folder);
                var actual = new System.Text.StringBuilder(folder.Length + 2);
                SendMessage(window, 0x000D, (IntPtr)actual.Capacity, actual);
                set = actual.ToString() == folder;
                return false;
            }
            return true;
        }, IntPtr.Zero);
        return set;
    }
    public static bool ConfirmFolder(IntPtr parent) {
        var matches = new List<IntPtr>();
        EnumChildWindows(parent, (window, param) => {
            if (GetDlgCtrlID(window) != 1 || !IsWindowEnabled(window)) return true;
            var name = new System.Text.StringBuilder(100);
            GetClassName(window, name, name.Capacity);
            if (name.ToString() != "Button") return true;
            var text = new System.Text.StringBuilder(128);
            SendMessage(window, 0x000D, (IntPtr)text.Capacity, text);
            var label = text.ToString().Replace("&", "").Trim();
            if (label == "Select Folder" || label == "Sélectionner un dossier" || label == "Sélectionner le dossier") matches.Add(window);
            return true;
        }, IntPtr.Zero);
        return matches.Count == 1 && PostMessage(matches[0], 0x00F5, IntPtr.Zero, IntPtr.Zero);
    }
    public static List<IntPtr> OwnedBy(int pid) {
        var handles = new List<IntPtr>();
        EnumWindows((window, param) => {
            int owner;
            GetWindowThreadProcessId(window, out owner);
            if (owner == pid) handles.Add(window);
            return true;
        }, IntPtr.Zero);
        return handles;
    }
}
"@
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

function Assert-DirectPath([string]$path) {
    $item = Get-Item -LiteralPath $path -Force
    while ($item) {
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Chemin indirect : $path" }
        $item = if ($item -is [IO.FileInfo]) { $item.Directory } else { $item.Parent }
    }
}

Assert-DirectPath $exe
if ($MetadataRecovery) {
    $runtimeCopy = Join-Path $base 'worker-runtime'
    $deployedRuntime = Join-Path (Split-Path $exe) 'worker-runtime'
    Copy-Item -LiteralPath $deployedRuntime -Destination $runtimeCopy -Recurse
    icacls.exe $runtimeCopy /grant '*S-1-15-2-2:(OI)(CI)(RX)' | Out-Null
    if ($LASTEXITCODE) { throw 'Droits de lecture du runtime de recette indisponibles.' }
    $exe = Join-Path $base 'photo-finder.exe'
    Copy-Item -LiteralPath $AppExecutable -Destination $exe
    $exiftoolScript = Join-Path $runtimeCopy 'exiftool/exiftool'
    $disabledScript = "$exiftoolScript.absent"
    $recoveryJournal = Join-Path $profile 'logs/photo-finder.log'
    $dependencyMessage = (Get-Content -LiteralPath (Join-Path $Project 'contracts/v1/error-codes.json') -Raw |
        ConvertFrom-Json).METADATA_WORKER_UNAVAILABLE.message
}
if (!$AdjacentIndex -and ![Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($exe)).Contains($identifier)) {
    throw 'Identifiant isolé absent du binaire.'
}
if (!$AdjacentIndex -and !$FacePairAlbum -and !$FaceAlbum -and !$FaceFixtures -and !$ScheduleSettings -and !$CudaPython) {
    Assert-DirectPath $RuntimeRoot
    if (Get-ChildItem -LiteralPath $RuntimeRoot -Recurse -Force -Attributes ReparsePoint) { throw 'Runtime indirect.' }
    $runtime = Join-Path $base 'worker-runtime'
    Copy-Item -LiteralPath $RuntimeRoot -Destination $runtime -Recurse
    icacls.exe $runtime /grant '*S-1-15-2-2:(OI)(CI)(RX)' | Out-Null
    if ($LASTEXITCODE) { throw 'Exécution confinée du runtime impossible.' }
}

$source = New-Item -ItemType Directory -Path (Join-Path $base 'photos-recette')
if ($ScheduledObjectsRoot) {
    foreach ($name in 'formation.jpg','empty-sky.jpg') {
        [IO.File]::Copy((Join-Path $ScheduledObjectsRoot "source/$name"), (Join-Path $source $name))
    }
} elseif ($FaceJobFixtures) {
    foreach ($name in 'S69-31739.jpg','iss045e019776.jpg') {
        [IO.File]::Copy((Resolve-Path -LiteralPath (Join-Path $FaceJobFixtures $name)).Path, (Join-Path $source $name), $false)
    }
    if ($FaceJobRunNow) {
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot '../fixtures/exiftool-qualification.jpg') -Destination (Join-Path $source 'pause.jpg')
    }
} elseif ($AdjacentIndex) {
    $adjacentFolder = 'JPEG de recette'
    $copies = New-Item -ItemType Directory -Path (Join-Path $source.FullName $adjacentFolder)
    foreach ($name in 'vision-horizon.jpg','vision-portrait.jpg') {
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot "../fixtures/$name") -Destination $copies.FullName
    }
    if ($MetadataRecovery) {
        foreach ($name in 'Reprise','Vide','Erreur') {
            $null = New-Item -ItemType Directory -Path (Join-Path $source.FullName $name)
        }
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot '../fixtures/exiftool-qualification.jpg') -Destination (Join-Path $source.FullName 'Reprise/reprise.jpg')
        [IO.File]::WriteAllBytes((Join-Path $source.FullName 'Erreur/illisible.jpg'), [byte[]]@())
    }
} elseif ($FolderTree) {
    foreach ($name in 'Inclus','Exclus') {
        $dst = New-Item -ItemType Directory -Path (Join-Path $source.FullName $name)
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot '../fixtures/exiftool-qualification.jpg') -Destination (Join-Path $dst.FullName "$name.jpg")
    }
} elseif ($FacePairAlbum) {
    # Two distinct portraits on P1 and a second photograph of each person on P2/P3.
    $left = [Drawing.Bitmap]::new((Resolve-Path (Join-Path $FacePairAlbum 'img1.png')).Path)
    $right = [Drawing.Bitmap]::new((Resolve-Path (Join-Path $FacePairAlbum 'img13.png')).Path)
    $pair = [Drawing.Bitmap]::new(800, 400)
    $graphics = [Drawing.Graphics]::FromImage($pair)
    try {
        $graphics.DrawImage($left, [Drawing.Rectangle]::new(0,0,400,400), 40,0,400,400, [Drawing.GraphicsUnit]::Pixel)
        $graphics.DrawImage($right, [Drawing.Rectangle]::new(400,0,400,400), 120,0,400,400, [Drawing.GraphicsUnit]::Pixel)
        $pair.Save((Join-Path $source 'P1.png'), [Drawing.Imaging.ImageFormat]::Png)
    } finally {
        $graphics.Dispose()
        $pair.Dispose()
        $right.Dispose()
        $left.Dispose()
    }
    [IO.File]::Copy((Join-Path $FacePairAlbum 'img6.png'), (Join-Path $source 'P2.png'))
    [IO.File]::Copy((Join-Path $FacePairAlbum 'img14.png'), (Join-Path $source 'P3.png'))
} elseif ($FaceAlbum) {
    foreach ($name in 'img1.png','img6.png','img13.png') {
        [IO.File]::Copy((Resolve-Path -LiteralPath (Join-Path $FaceAlbum $name)).Path, (Join-Path $source $name), $false)
    }
    if (!$ScheduledReview -and !$ScheduledGroups) {
        # Same face pixels, distinct file for an independent decision in the catalog.
        $portrait = [Drawing.Bitmap]::new((Join-Path $source 'img6.png'))
        try { $portrait.Save((Join-Path $source 'temoin.png'), [Drawing.Imaging.ImageFormat]::Png) }
        finally { $portrait.Dispose() }
        $laterAlbum = New-Item -ItemType Directory -Path (Join-Path $base 'nouvel-album')
        $portrait = [Drawing.Bitmap]::new((Join-Path $source 'img13.png'))
        try { $portrait.Save((Join-Path $laterAlbum 'nouvelle.png'), [Drawing.Imaging.ImageFormat]::Png) }
        finally { $portrait.Dispose() }
    }
} elseif ($FaceFixtures) {
    foreach ($name in 'visage-groupe.jpg','visage-vide.jpg','visage-illisible.jpg') {
        $fixture = if ($FaceEngineSwitch -and !$FaceEngineAnnotations -and $name -eq 'visage-groupe.jpg') {
            Join-Path $Project 'src-tauri/tests/fixtures/scrfd-two-cells.jpg'
        } else { Join-Path $FaceFixtures $name }
        Assert-DirectPath $fixture
        if ($ManualFacePortrait -and $name -eq 'visage-vide.jpg') {
            # Insérer un petit portrait au centre du témoin synthétique avant le manifeste.
            Add-Type -AssemblyName System.Drawing
            $portrait = [Drawing.Bitmap]::new($ManualFacePortrait)
            $canvas = [Drawing.Bitmap]::new(640, 640)
            $graphics = [Drawing.Graphics]::FromImage($canvas)
            try {
                $graphics.Clear([Drawing.Color]::Gray)
                $scale = 20 / [Math]::Max($portrait.Width, $portrait.Height)
                $w = [int]($scale * $portrait.Width)
                $h = [int]($scale * $portrait.Height)
                $graphics.DrawImage($portrait, [Drawing.Rectangle]::new((640-$w)/2, (640-$h)/2, $w, $h))
                $canvas.Save((Join-Path $source $name), [Drawing.Imaging.ImageFormat]::Jpeg)
            } finally { $graphics.Dispose(); $canvas.Dispose(); $portrait.Dispose() }
        } else {
            [IO.File]::Copy($fixture, (Join-Path $source $name), $false)
        }
    }
    if ($FaceReference) {
        [IO.File]::Copy((Resolve-Path -LiteralPath $FaceReference).Path, (Join-Path $source 'visage-reference.jpg'), $false)
    }
} elseif ($CudaPython) {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot '../fixtures/grid-orientation-6.jpg') -Destination (Join-Path $source 'pause.jpg')
} elseif (!$ScheduleSettings) {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot '../fixtures/exiftool-qualification.jpg') -Destination (Join-Path $source 'balise.jpg')
    $png = Join-Path $Project 'qa/corpus/reference-v1/sources/local/sans-gps.png'
    [IO.File]::Copy($png, (Join-Path $source 'grille-ete-temoin.png'), $false)
    $oriented = Join-Path $PSScriptRoot '../fixtures/grid-orientation-6.jpg'
    [IO.File]::Copy($oriented, (Join-Path $source 'grille-tournee.jpg'), $false)
    # Keep all metadata but omit EOI. Only the pixel decoder should reject this JPEG.
    $jpeg = [IO.File]::ReadAllBytes($oriented)
    $broken = [IO.File]::Open((Join-Path $source 'grille-illisible.jpg'), 'CreateNew', 'Write', 'None')
    try { $broken.Write($jpeg, 0, $jpeg.Length - 2) } finally { $broken.Dispose() }
    foreach ($name in 'vision-horizon.jpg','vision-portrait.jpg') {
        [IO.File]::Copy((Join-Path $PSScriptRoot "../fixtures/$name"), (Join-Path $source $name), $false)
    }
    foreach ($i in 4..58) {
        [IO.File]::Copy($png, (Join-Path $source ('temoin-{0:d2}.png' -f $i)), $false)
    }
}
function Get-SourceState {
    $roots = @($source.FullName)
    if ($laterAlbum) { $roots += $laterAlbum.FullName }
    foreach ($item in @((Get-Item -LiteralPath $roots)) + @(Get-ChildItem -LiteralPath $roots -Force -Recurse | Sort-Object FullName)) {
        $item = Get-Item -LiteralPath $item.FullName -Force
        $hash = if (!$item.PSIsContainer) { (Get-FileHash -LiteralPath $item.FullName).Hash }
        @($item.FullName, $item.CreationTimeUtc.Ticks, $item.LastWriteTimeUtc.Ticks, $item.Length, $item.Attributes,
            (Get-Acl -LiteralPath $item.FullName).Sddl, $hash) -join '|'
    }
}
$before = @(Get-SourceState)
function Assert-Source {
    $diff = @(Compare-Object $before @(Get-SourceState))
    if ($diff.Count) { throw ("Source synthétique modifiée : " + (($diff | Format-List | Out-String -Width 400).Trim())) }
}

if ($AdjacentIndex) {
    $previousCase = $env:PHOTO_FINDER_ADJACENT_INDEX_CASE
    try {
        $env:PHOTO_FINDER_ADJACENT_INDEX_CASE = $Case
        cargo test --offline --locked --manifest-path (Join-Path $Project 'src-tauri/Cargo.toml') --bin photo-finder source_selection::tests::register_adjacent_index_fixture -- --ignored --exact
        if ($LASTEXITCODE) { throw 'Enregistrement des copies de recette impossible.' }
    } finally { $env:PHOTO_FINDER_ADJACENT_INDEX_CASE = $previousCase }
    Assert-Source
}

$elementType = [Windows.Automation.AutomationElement]
$scope = [Windows.Automation.TreeScope]::Descendants
function Find-Control($parent, $property, $value, [int]$seconds = 15) {
    $condition = [Windows.Automation.PropertyCondition]::new($property, $value)
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        $found = $parent.FindFirst($scope, $condition)
        if ($found -and $found.Current.IsEnabled) { return $found }
        Start-Sleep -Milliseconds 100
    } while ($timer.Elapsed.TotalSeconds -lt $seconds)
    throw "Contrôle introuvable : $value ($($parent.Current.ClassName))"
}
function Named($parent, [string]$name, [int]$seconds = 15) {
    Find-Control $parent $elementType::NameProperty $name $seconds
}
function Get-Pattern($element, $pattern) {
    $candidate = $element
    while ($candidate) {
        $supported = $null
        if ($candidate.TryGetCurrentPattern($pattern, [ref]$supported)) { return $supported }
        $candidate = [Windows.Automation.TreeWalker]::ControlViewWalker.GetParent($candidate)
        if ($candidate -and $candidate.Current.Name -ne $element.Current.Name) { break }
    }
    foreach ($candidate in $element.FindAll($scope, [Windows.Automation.Condition]::TrueCondition)) {
        $supported = $null
        if ($candidate.TryGetCurrentPattern($pattern, [ref]$supported)) { return $supported }
    }
    $sameName = [Windows.Automation.PropertyCondition]::new($elementType::NameProperty, $element.Current.Name)
    foreach ($candidate in $app.FindAll($scope, $sameName)) {
        $supported = $null
        if ($candidate.TryGetCurrentPattern($pattern, [ref]$supported)) { return $supported }
    }
    throw "Action indisponible : $($pattern.ProgrammaticName), $($element.Current.Name), $($element.Current.AutomationId)"
}
function Click-Control($element) {
    Write-Output "Activation : $($element.Current.Name)"
    (Get-Pattern $element ([Windows.Automation.InvokePattern]::Pattern)).Invoke()
}
function Set-Field($field, [string]$value) { (Get-Pattern $field ([Windows.Automation.ValuePattern]::Pattern)).SetValue($value) }
function Submit-Search([string]$text, [string]$exact, [string]$expected) {
    Set-Field (Named $app 'Rechercher des photos') $text
    Set-Field (Named $app 'Mot-clé exact') $exact
    Click-Control (Named $app 'Rechercher')
    $null = Named $app $expected
}
. (Join-Path $PSScriptRoot 'gallery-grid.ps1')
. (Join-Path $PSScriptRoot 'gallery-viewer.ps1')
. (Join-Path $PSScriptRoot 'gallery-tags.ps1')
. (Join-Path $PSScriptRoot 'gallery-text.ps1')
if ($FacePairAlbum -or $FaceFixtures -or $FaceAlbum -or $ScheduledObjectsRoot) {
    . (Join-Path $PSScriptRoot 'gallery-faces.ps1')
    $previousCase = $env:PHOTO_FINDER_WEBVIEW_CASE
    $previousEngine = $env:PHOTO_FINDER_WEBVIEW_FACE_ENGINE
    try {
        $env:PHOTO_FINDER_WEBVIEW_CASE = $Case
        $env:PHOTO_FINDER_WEBVIEW_FACE_ENGINE = $null
        if ($FaceEngineSwitch) {
            $runtime = Join-Path (Split-Path $exe) 'worker-runtime'
            $script:scrfdVersion = (Get-FileHash -LiteralPath (Join-Path $runtime 'scrfd/model.onnx')).Hash.ToLowerInvariant()
            $script:arcfaceVersion = (Get-FileHash -LiteralPath (Join-Path $runtime 'arcface/model.onnx')).Hash.ToLowerInvariant()
            $insightface = @{
                engine='insightface'
                scrfd_sha256=$script:scrfdVersion
                arcface_sha256=$script:arcfaceVersion
            } | ConvertTo-Json -Compress
            $env:PHOTO_FINDER_WEBVIEW_FACE_ENGINE = $insightface
        }
        cargo test --locked --manifest-path (Join-Path $Project 'src-tauri/Cargo.toml') --lib library::tests::seed_face_webview_catalog -- --ignored --exact
        if ($LASTEXITCODE -or !(Test-Path -LiteralPath $profile -PathType Container)) {
            throw 'Préchargement du catalogue de recette Visages en échec.'
        }
        Assert-Source
    } finally {
        $env:PHOTO_FINDER_WEBVIEW_CASE = $previousCase
        $env:PHOTO_FINDER_WEBVIEW_FACE_ENGINE = $previousEngine
    }
}
function Check-Gallery {
    Check-FilteredViewer
    Submit-Search '' '' '60 photos trouvées.'
    Click-Control (Named $app 'Afficher la suite')
    $null = Named $app '61 photos trouvées.'
    Check-GridPixels 'gallery'
    Submit-Search 'grille' '' '3 photos trouvées.'
    Check-GridPixels 'filtered'
    Submit-Search '!!!' '' 'La photothèque est vide.'
    Submit-Search 'balise' '' '1 photo trouvée.'
    $null = Named $app 'balise.jpg'
    Submit-Search 'absentsansresultat' '' 'La photothèque est vide.'
    Submit-Search 'Appareil' '' '1 photo trouvée.'
    $null = Named $app 'balise.jpg'
    Submit-Search 'ete' '' '2 photos trouvées.'
    $tile = Named $app 'balise.jpg'
    (Get-Pattern $tile ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
    $details = Find-Control $app $elementType::AutomationIdProperty 'photo-details'
    $null = Named $details 'Appareil'
    $null = Named $details 'balise.jpg'
    Click-Control (Named $details 'Filtrer par le mot-clé exact Été')
    $null = Named $app '1 photo trouvée.'
    $null = Named $app 'balise.jpg'
    Submit-Search 'ete' 'Ét' 'La photothèque est vide.'
}

function Set-IndexFolder([string]$name, [bool]$included) {
    $selection = Get-Pattern (Named $app "Indexer $name") ([Windows.Automation.TogglePattern]::Pattern)
    if (($selection.Current.ToggleState -eq [Windows.Automation.ToggleState]::On) -ne $included) { $selection.Toggle() }
}

function Invoke-AdjacentIndex {
    Click-Control (Named $app $source.FullName)
    Set-IndexFolder $adjacentFolder $true
    Click-Control (Named $app 'Indexer la sélection')
    $null = Named $app '2 photos vérifiées' 90
    $null = Named $app 'Indexation terminée.'
}

function Assert-IndexCounts([int]$indexed, [int]$unchanged, [switch]$NoTraversal) {
    $panel = Named $app "Suivi de l’indexation"
    $elements = @($panel.FindAll($scope, [Windows.Automation.Condition]::TrueCondition))
    $counters = @(
        @{ Name='Fichiers ajoutés ou mis à jour'; Value=$indexed },
        @{ Name='Fichiers déjà à jour'; Value=$unchanged }
    )
    if ($NoTraversal) {
        $counters += @{ Name='Racines traitées'; Value='0 / 1' }, @{ Name='Fichiers examinés / découverts'; Value='0 / 0' }
    }
    foreach ($counter in $counters) {
        # Chromium expose le terme, son texte statique puis la valeur de la définition.
        $observed = $null
        for ($i = 0; $i -lt $elements.Count - 2; $i++) {
            if ($elements[$i].Current.ControlType -eq [Windows.Automation.ControlType]::ListItem -and
                $elements[$i].Current.Name -eq $counter.Name) {
                $observed = $elements[$i + 2].Current.Name
                break
            }
        }
        if ($observed -ne [string]$counter.Value) {
            throw "Compteur $($counter.Name) : attendu $($counter.Value), lu $observed."
        }
    }
}

function Test-MetadataRecovery {
    $tree = Named $app 'Arborescence des dossiers'
    Assert-Source
    Set-IndexFolder Reprise $true
    Set-IndexFolder $adjacentFolder $true
    [IO.File]::Move($exiftoolScript, $disabledScript)
    Click-Control (Named $app 'Indexer la sélection')
    $null = Named $app $dependencyMessage 60
    $message = [Windows.Automation.PropertyCondition]::new($elementType::NameProperty, $dependencyMessage)
    $panel = Named $app "Suivi de l’indexation"
    if ($panel.FindAll($scope, $message).Count -ne 1) { throw 'Le diagnostic doit apparaître une seule fois.' }
    Assert-IndexCounts 0 0 -NoTraversal
    $entries = @(Select-String -LiteralPath $recoveryJournal -SimpleMatch 'METADATA_WORKER_UNAVAILABLE')
    if ($entries.Count -ne 1 -or $entries[0].Line -notmatch 'cause=exiftool-unreadable sources_total=1 sources_finished=0 discovered=0 examined=0 issues=0') {
        throw 'Le journal doit contenir un diagnostic unique avant le parcours.'
    }
    Click-Control (Named $tree $adjacentFolder)
    $null = Named $app 'vision-horizon.jpg'
    $null = Named $app 'vision-portrait.jpg'
    Assert-Source
    Write-Output "ExifTool absent : un diagnostic à l’écran et dans le journal, zéro parcours, deux JPEG conservés."

    [IO.File]::Move($disabledScript, $exiftoolScript)
    Set-IndexFolder $adjacentFolder $false
    Click-Control (Named $app 'Indexer la sélection')
    $null = Named $app '1 photo vérifiée' 90
    Assert-IndexCounts 1 0
    Assert-Source
    Set-IndexFolder Reprise $false
    Set-IndexFolder Vide $true
    Click-Control (Named $app 'Indexer la sélection')
    $null = Named $app "Aucune photo compatible n’a été indexée dans la sélection."
    Assert-IndexCounts 0 0
    Assert-Source
    Set-IndexFolder Vide $false
    Set-IndexFolder Erreur $true
    Click-Control (Named $app 'Indexer la sélection')
    $null = Named $app "Échec de l’indexation."
    Assert-IndexCounts 0 0
    Assert-Source
    Set-IndexFolder Reprise $true
    Click-Control (Named $app 'Indexer la sélection')
    $null = Named $app 'Indexation partielle.'
    Assert-IndexCounts 0 1
    Click-Control (Named $app 'Photothèque')
    foreach ($name in 'vision-horizon.jpg','vision-portrait.jpg','reprise.jpg') {
        $null = Named $app $name
    }
    $tiles = [Windows.Automation.PropertyCondition]::new($elementType::ClassNameProperty, 'photo-grid-tile')
    if ($app.FindAll($scope, $tiles).Count -ne 3) { throw 'La photothèque doit afficher les trois JPEG.' }
    Assert-Source
    Write-Output 'ExifTool restauré : un JPEG ajouté, trois fiches, états vide, échec et résultat partiel distincts.'
}

function Check-AdjacentPhotos {
    Click-Control (Named $app 'Dossiers')
    Click-Control (Named $app $source.FullName)
    Click-Control (Named $app $adjacentFolder)
    $null = Named $app 'vision-horizon.jpg'
    $null = Named $app 'vision-portrait.jpg'
    Click-Control (Named $app 'Photothèque')
    Check-GridPixels 'adjacent'
    Assert-Source
}

function Read-JobRows([string]$python, [string]$query) {
    $catalog = @(Get-ChildItem -LiteralPath $profile -Filter 'catalog-*.sqlite3' -File)
    if ($catalog.Count -ne 1) { throw 'Catalogue de recette ambigu.' }
    $rows = @'
import json, pathlib, shutil, sqlite3, sys, tempfile
catalog = pathlib.Path(sys.argv[1])
# Query a private snapshot, including committed frames still in the WAL.
# The application VFS stores the WAL beside the database with a .wal extension.
with tempfile.TemporaryDirectory() as folder:
    snapshot = pathlib.Path(folder) / "snapshot.sqlite3"
    shutil.copyfile(catalog, snapshot)
    shutil.copyfile(catalog.with_suffix(".wal"), str(snapshot) + "-wal")
    db = sqlite3.connect(snapshot.as_uri() + "?mode=ro", uri=True)
    try:
        db.row_factory = sqlite3.Row
        rows = db.execute(sys.argv[2])
        print(json.dumps([dict(row) for row in rows]))
    finally:
        db.close()
'@ | & $python - $catalog[0].FullName $query
    if ($LASTEXITCODE) { throw 'Lecture des travaux impossible.' }
    $rows | ConvertFrom-Json
}

function Read-CudaJobs {
    $jobs = @{}
    $rows = Read-JobRows $CudaPython 'SELECT job_id, operation, state, attempts FROM background_jobs'
    foreach ($row in $rows) { $jobs.Add($row.job_id, $row) }
    $jobs
}

function Read-FaceJobs {
    $rows = Read-JobRows (Join-Path $runtime 'python.exe') @'
SELECT f.relative_path, j.job_id, j.state, j.attempts, j.sequence, a.rowid AS published
            FROM background_jobs j JOIN files f ON f.file_id = j.target_id
            AND f.file_revision = j.target_revision
            LEFT JOIN analyses a ON a.content_id = f.content_id AND a.kind = 'faces'
            WHERE j.operation = 'faces'
'@
    $jobs = @{}
    foreach ($row in $rows) { $jobs.Add($row.relative_path, $row) }
    $expected = if ($FaceJobRunNow) { 3 } else { 2 }
    if ($jobs.Count -ne $expected -or !$jobs['S69-31739.jpg'] -or !$jobs['iss045e019776.jpg']) {
        throw 'Travaux Apollo et ISS attendus.'
    }
    $jobs
}

function Assert-FinishedFaceCards([int]$expected) {
    $items = [Windows.Automation.PropertyCondition]::new(
        $elementType::ControlTypeProperty, [Windows.Automation.ControlType]::ListItem)
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        $cards = @($app.FindAll($scope, $items) | ForEach-Object { $_.Current.Name } |
            Where-Object { $_ -like 'Analyse IA*' })
        $finished = @($cards -match '^Analyse IA\s*Terminé\s*1 / 1 réussis · 0 en erreur$')
        if ($cards.Count -eq $expected -and $finished.Count -eq $expected) { break }
        Start-Sleep -Milliseconds 200
    } while ($timer.Elapsed.TotalSeconds -lt 60)
    if ($cards.Count -ne $expected -or $finished.Count -ne $expected) {
        throw "$expected carte(s) d’analyse terminée(s) à 1/1 attendues. Observées : $($cards -join ', ')."
    }
    Write-Output "PID $($process.Id) · $expected carte(s) Analyse IA terminée(s) à 1/1, zéro erreur."
}

function Assert-CombinedSettings([bool]$enabled) {
    $saved = (Get-Content -Raw (Join-Path $config 'settings.json') | ConvertFrom-Json).backgroundSchedule
    if ($saved.planningEnabled -ne $enabled -or !$saved.enabled -or $saved.windows.Count -ne 1 -or
        $saved.windows[0].day -ne $day -or $saved.windows[0].start -ne $start -or $saved.windows[0].end -ne $end) {
        throw 'Activation ou plage horaire inattendue.'
    }
    foreach ($key in $settings.lowUsage.Keys) {
        if ($saved.lowUsage.$key -ne $settings.lowUsage[$key]) { throw "Condition de faible utilisation modifiée : $key." }
    }
}

function Assert-CombinedFaceWait($queued, $label) {
    foreach ($job in $queued.Values) {
        $card = Find-Control $app $elementType::AutomationIdProperty "job-$($job.job_id)"
        $timer = [Diagnostics.Stopwatch]::StartNew()
        while (!$card.Current.Name.Contains($label)) {
            if ($timer.Elapsed.TotalSeconds -ge 10) { throw "Motif attendu ($label) sur la carte : $($card.Current.Name)" }
            Start-Sleep -Milliseconds 200
        }
    }
    $snapshot = Read-FaceJobs
    foreach ($name in $queued.Keys) {
        $job = $snapshot[$name]
        if ($job.job_id -ne $queued[$name].job_id -or $job.state -ne 'queued' -or
            $job.attempts -ne 0 -or $null -ne $job.published) {
            throw "Admission prématurée pour $name."
        }
    }
}

function Assert-FaceAdmissionInterrupted {
    $null = Named $app 'Mettre en pause'
    if ($FaceJobActivity) {
        $cards = foreach ($job in (Read-FaceJobs).Values) {
            Find-Control $app $elementType::AutomationIdProperty "job-$($job.job_id)"
        }
        $timer = [Diagnostics.Stopwatch]::StartNew()
        while (!($cards | Where-Object { $_.Current.Name -match 'En cours' })) {
            if ($timer.Elapsed.TotalSeconds -ge 60) { throw 'Premier lot non admis au repos.' }
            Start-Sleep -Milliseconds 200
        }
    }
    $jobs = Read-FaceJobs
    $running = @($jobs.Values | Where-Object state -eq 'running')
    $queued = @($jobs.Values | Where-Object state -eq 'queued')
    if ($running.Count -ne 1 -or $queued.Count -ne 1 -or $queued[0].attempts -ne 0) {
        throw 'Un lot engagé et un lot en file attendus.'
    }
    $first = Find-Control $app $elementType::AutomationIdProperty "job-$($running[0].job_id)"
    $second = Find-Control $app $elementType::AutomationIdProperty "job-$($queued[0].job_id)"
    if ($first.Current.Name -notmatch 'En cours') { throw 'Premier lot attendu en cours.' }
    if ($FaceJobActivity) {
        $before = [GalleryWindows]::IdleSeconds()
        if ($before -lt $idle) { throw "Poste au repos attendu avant le retour d’activité." }
        [GalleryWindows]::SignalActivity()
        if ([GalleryWindows]::IdleSeconds() -ge $idle) { throw 'Activité Windows non observée.' }
        Write-Output "PID $($process.Id) · activité pendant le premier lot après $before s de repos (seuil $idle s)."
    } else {
        if ((Get-Date) -ge $closing) { throw 'Premier lot attendu avant la fermeture.' }
        Write-Output "PID $($process.Id) · premier lot engagé, fermeture à $($closing.ToString('HH:mm')), réouverture à $start."
        while ((Get-Date) -lt $closing) { Start-Sleep -Milliseconds 200 }
    }
    Remove-Item -LiteralPath $gate.FullName
    do {
        if (($FaceJobActivity -and [GalleryWindows]::IdleSeconds() -ge $idle) -or
            ($FaceJobScheduleClosing -and (Get-Date) -ge $opening)) { throw 'État intermédiaire absent avant la reprise.' }
        Start-Sleep -Milliseconds 200
    } until ($first.Current.Name -match 'Terminé\s*1 / 1 réussis · 0 en erreur' -and $second.Current.Name.Contains($waitLabel))
    $between = Read-FaceJobs
    $finished = $between[$running[0].relative_path]
    $waiting = $between[$queued[0].relative_path]
    if ($finished.state -ne 'completed' -or $finished.attempts -ne 1 -or $null -eq $finished.published -or
        $waiting.state -ne 'queued' -or $waiting.attempts -ne 0 -or $null -ne $waiting.published) {
        throw 'Une publication et un travail en attente à zéro tentative attendus après fermeture.'
    }
    Write-Output "PID $($process.Id) · première publication, seconde carte à zéro tentative. $waitLabel"
    while ($true) {
        $label = $second.Current.Name
        $stillWaiting = if ($FaceJobActivity) { [GalleryWindows]::IdleSeconds() -lt $idle } else { (Get-Date) -lt $opening }
        if (!$stillWaiting) { break }
        if (!$label.Contains($waitLabel)) { throw "Motif disparu trop tôt : $label" }
        if ($FaceJobActivity -and $timer.Elapsed.TotalSeconds -gt 120) { throw 'Repos du poste non atteint.' }
        Start-Sleep -Milliseconds 200
    }
    Assert-FinishedFaceCards 2
    $done = Read-FaceJobs
    foreach ($name in $jobs.Keys) {
        if ($done[$name].job_id -ne $jobs[$name].job_id -or $done[$name].state -ne 'completed' -or
            $done[$name].attempts -ne 1 -or $null -eq $done[$name].published) {
            throw "Une tentative et une publication attendues pour $name."
        }
    }
    if ($done[$running[0].relative_path].published -ne $finished.published) { throw 'Première publication remplacée.' }
    Write-Output "PID $($process.Id) · seconde publication automatique, première publication conservée."
}

$previousDpi = [GalleryPixels]::SetThreadDpiAwarenessContext(-4)
$previousArgs = $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--force-renderer-accessibility'
$previousWebview = $env:WEBVIEW2_USER_DATA_FOLDER
$env:WEBVIEW2_USER_DATA_FOLDER = Join-Path $base 'webview'
try {
    $passes = if ($CudaPython -or $FaceOmission -or ($FaceJobFixtures -and !$FaceJobControls -and !$FaceJobPlanningSwitch)) { 1 } else { 1..2 }
    if ($MetadataRecovery) { $passes = 1 }
    if ($FaceEngineSwitch -or $ManualFacePortrait -or $HideFalseFace -or $ScheduledReview -or $ScheduledGroups) { $passes = 1..3 } elseif ($FacePairAlbum -or $FaceAlbum) { $passes = 1..4 }
    if ($FaceJobControls -or $FaceJobNavigation -or $FaceJobViewerClose) {
        $null = New-Item -ItemType Directory -Path $profile
        $gate = New-Item -ItemType File -Path (Join-Path $profile 'hold-face-jobs')
    }
    if ($FaceJobActivity) {
        $null = New-Item -ItemType Directory -Path $profile
        $gate = New-Item -ItemType File -Path (Join-Path $profile 'hold-running-face-job')
    }
    if ($FaceJobSchedule -or $FaceJobGpuUnavailable) {
        $config = New-Item -ItemType Directory -Path (Join-Path $profile 'config') -Force
        $now = Get-Date
        $opening = $now.Date.AddDays(3).AddHours(9)
        if ($FaceJobScheduleOpening) {
            $opening = $now.Date.AddHours($now.Hour).AddMinutes($now.Minute + 2)
        }
        if ($FaceJobScheduleClosing) {
            $gate = New-Item -ItemType File -Path (Join-Path $profile 'hold-running-face-job')
            $closing = $now.Date.AddHours($now.Hour).AddMinutes($now.Minute + 2)
            $opening = $closing.AddMinutes(1)
        }
        if ($FaceJobGpuUnavailable) {
            $opening = $now.AddMinutes(-2)
            $null = New-Item -ItemType File -Path (Join-Path $profile 'qualify-unavailable-gpu')
        }
        $start = $opening.ToString('HH:mm', [cultureinfo]::InvariantCulture)
        $end = $opening.AddHours(1).ToString('HH:mm', [cultureinfo]::InvariantCulture)
        $day = $opening.ToString('ddd', [cultureinfo]::InvariantCulture)
        $waitLabel = 'Hors créneau. Prochaine ouverture ' + $opening.ToString('dddd', [cultureinfo]'fr-FR') + " à $start."
        $settings = @{ enabled = !$FaceJobGpuUnavailable; windows = @(@{ day = $day; start = $start; end = $end }) }
        if ($FaceJobPlanningSwitch) {
            $settings.lowUsage = @{ enabled=$true; idleSeconds=3600; cpuResume=21; cpuSuspend=41; gpuResume=11; gpuSuspend=31 }
        }
        if ($FaceJobScheduleClosing) {
            $settings.windows += @{
                day = $now.ToString('ddd', [cultureinfo]::InvariantCulture)
                start = $now.ToString('HH:mm')
                end = $closing.ToString('HH:mm')
            }
        }
        @{ version = 1; backgroundSchedule = $settings } | ConvertTo-Json -Depth 5 |
            Set-Content -LiteralPath (Join-Path $config 'settings.json')
    }
    if ($CudaPython) {
        $previousCase = $env:PHOTO_FINDER_WEBVIEW_CASE
        try {
            $env:PHOTO_FINDER_WEBVIEW_CASE = $Case
            cargo test --offline --locked --manifest-path (Join-Path $Project 'src-tauri/Cargo.toml') --lib library::tests::seed_cuda_webview_catalog -- --ignored --exact
            if ($LASTEXITCODE -or !(Test-Path -LiteralPath $profile)) { throw 'Préparation du lot CUDA impossible.' }
        } finally { $env:PHOTO_FINDER_WEBVIEW_CASE = $previousCase }
        $config = New-Item -ItemType Directory -Force -Path (Join-Path $profile 'config')
        $usage = @{ enabled=$true; idleSeconds=1; cpuResume=90; cpuSuspend=99; gpuResume=25; gpuSuspend=75 }
        $tomorrow = (Get-Date).AddDays(1)
        $window = @{ day=$tomorrow.ToString('ddd', [cultureinfo]::InvariantCulture); start='12:34'; end='12:35' }
        $nextDay = $tomorrow.ToString('dddd', [cultureinfo]'fr-FR')
        @{ version=1; backgroundSchedule=@{ enabled=$true; windows=@($window); lowUsage=$usage } } |
            ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $config 'settings.json')
        $load = Start-Process -FilePath $CudaPython -ArgumentList @('-B', ('"' + (Join-Path $Project 'src-tauri/tests/qualify-gpu-usage.py') + '"'), '--webview-load') -WorkingDirectory $base -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $base 'load.log') -RedirectStandardError (Join-Path $base 'load-errors.log')
        $timer = [Diagnostics.Stopwatch]::StartNew()
        while (!(Test-Path -LiteralPath (Join-Path $base 'load-ready'))) {
            if ($load.HasExited -or $timer.Elapsed.TotalSeconds -gt 30) { throw "Charge CUDA absente. Voir $base/load-errors.log" }
            Start-Sleep -Milliseconds 100
        }
    }
    foreach ($pass in $passes) {
        if ($FaceEngineSwitch) {
            $config = if ($pass -eq 2) { '{"engine":"opencv"}' } else { $insightface }
            $config | Set-Content -LiteralPath (Join-Path $profile 'face-engine.json')
        }
        if (($ManualFacePortrait -or $HideFalseFace) -and $pass -eq 2) {
            $previousCase = $env:PHOTO_FINDER_WEBVIEW_CASE
            try {
                $env:PHOTO_FINDER_WEBVIEW_CASE = $Case
                $step = if ($ManualFacePortrait) { 'prepare_prior_webview_face_generation' } else { 'expire_webview_face_analysis' }
                cargo test --locked --manifest-path (Join-Path $Project 'src-tauri/Cargo.toml') --lib "library::tests::$step" -- --ignored --exact
                if ($LASTEXITCODE) { throw 'Échec de la préparation de la réanalyse.' }
            } finally { $env:PHOTO_FINDER_WEBVIEW_CASE = $previousCase }
        }
        if ((($ScheduledReview -or $ScheduledGroups) -and $pass -eq 2) -or ($ScheduledObjectsRoot -and $pass -eq 1)) {
            $now = Get-Date
            $opening = $now.Date.AddHours($now.Hour).AddMinutes($now.Minute + 2)
            $culture = [cultureinfo]::InvariantCulture
            $window = @{ day=$opening.ToString('ddd',$culture); start=$opening.ToString('HH:mm'); end=$opening.AddHours(1).ToString('HH:mm') }
            $config = New-Item -ItemType Directory -Force -Path (Join-Path $profile 'config')
            @{ version=1; backgroundSchedule=@{ enabled=$true; windows=@($window) } } | ConvertTo-Json -Depth 5 |
                Set-Content -LiteralPath (Join-Path $config 'settings.json')
        }
        if ($ScheduledGroups -and $pass -eq 2) {
            $previousCase = $env:PHOTO_FINDER_WEBVIEW_CASE
            try {
                $env:PHOTO_FINDER_WEBVIEW_CASE = $Case
                cargo test --offline --locked --manifest-path (Join-Path $Project 'src-tauri/Cargo.toml') --lib library::tests::separate_webview_group -- --ignored --exact
                if ($LASTEXITCODE) { throw 'Échec de la préparation du regroupement.' }
            } finally { $env:PHOTO_FINDER_WEBVIEW_CASE = $previousCase }
        }
        if ($FaceAlbum -and !$ScheduledReview -and !$ScheduledGroups -and $pass -in 2,3) {
            $previousCase = $env:PHOTO_FINDER_WEBVIEW_CASE
            try {
                $env:PHOTO_FINDER_WEBVIEW_CASE = $Case
                $step = if ($pass -eq 2) { 'import_later_face_webview_album' } else { 'expire_webview_album_detections' }
                cargo test --offline --locked --manifest-path (Join-Path $Project 'src-tauri/Cargo.toml') --lib "library::tests::$step" -- --ignored --exact
                if ($LASTEXITCODE) { throw "Échec de la préparation du passage $pass ($step)." }
                Assert-Source
            } finally { $env:PHOTO_FINDER_WEBVIEW_CASE = $previousCase }
        }
        if ($FaceJobControls -and $pass -eq 2) {
            $previousCase = $env:PHOTO_FINDER_WEBVIEW_CASE
            try {
                $env:PHOTO_FINDER_WEBVIEW_CASE = $Case
                cargo test --offline --locked --manifest-path (Join-Path $Project 'src-tauri/Cargo.toml') --lib library::tests::seed_indexing_webview_witness -- --ignored --exact
                if ($LASTEXITCODE) { throw 'Préparation du témoin de découverte impossible.' }
            } finally { $env:PHOTO_FINDER_WEBVIEW_CASE = $previousCase }
        }
        $launchOptions = @{}
        if ($AdjacentIndex) { $launchOptions.ArgumentList = @('--profil-recette', $Case) }
        if ($CudaPython) { $launchOptions.Environment = @{ PHOTO_FINDER_WEBVIEW_CUDA_PYTHON=$CudaPython } }
        $process = Start-Process -FilePath $exe -PassThru -WindowStyle Hidden @launchOptions
        try {
            $app = $null
            foreach ($attempt in 1..150) {
                if ($process.HasExited) { throw "Photo Finder a quitté avec le code $($process.ExitCode)." }
                foreach ($window in [GalleryWindows]::OwnedBy($process.Id)) {
                    $candidate = $elementType::FromHandle($window)
                    if ($candidate.Current.ClassName -eq 'Tauri Window' -and $candidate.Current.Name -eq "Photo Finder — $identifier") {
                        $app = $candidate
                        break
                    }
                }
                if ($app) { break }
                Start-Sleep -Milliseconds 100
            }
            if (!$app) { throw 'Fenêtre Photo Finder introuvable pour ce processus.' }
            if ($CudaPython) {
                Click-Control (Named $app 'Indexation')
                $gpu = Find-Control $app $elementType::AutomationIdProperty 'job-matrix-batch'
                $witness = Find-Control $app $elementType::AutomationIdProperty 'job-other-batch'
                $opening = "Hors créneau. Prochaine ouverture $nextDay à 12:34."
                $timer.Restart()
                while (!$gpu.Current.Name.Contains($opening)) {
                    if ($timer.Elapsed.TotalSeconds -gt 30) { throw "Ouverture CUDA absente. $($gpu.Current.Name)" }
                    Start-Sleep -Milliseconds 200
                }
                $controlLabel = $witness.Current.Name
                if (!$gpu.Current.Name.Contains('En file') -or !$controlLabel.Contains('En file') -or
                    $controlLabel.Contains('Hors créneau')) { throw "Attente horaire imprévue. $controlLabel" }
                $settingsPath = Join-Path $config 'settings.json'
                $settingsHash = (Get-FileHash -LiteralPath $settingsPath).Hash
                $snapshot = Read-CudaJobs
                $face = @($snapshot.Values | Where-Object operation -eq 'faces')[0]
                $held = Find-Control $app $elementType::AutomationIdProperty "job-$($face.job_id)"
                Click-Control (Named $held 'Mettre en pause')
                $null = Named $held 'Reprendre'
                Click-Control (Named $gpu 'Exécuter maintenant')
                $next = Find-Control $app $elementType::AutomationIdProperty 'job-matrix-next'
                $timer.Restart()
                while ($gpu.Current.Name -notmatch 'Terminé.*1 / 1 réussis · 0 en erreur' -or !$next.Current.Name.Contains($opening)) {
                    if ($timer.Elapsed.TotalSeconds -gt 60) { throw "Dérogation CUDA inachevée. $($gpu.Current.Name) · $($next.Current.Name)" }
                    Start-Sleep -Milliseconds 200
                }
                $snapshot = Read-CudaJobs
                $face = $snapshot[$face.job_id]
                if ($snapshot['matrix-batch'].attempts -ne 1 -or $snapshot['matrix-next'].attempts -ne 0 -or
                    $face.state -ne 'paused' -or $face.attempts -ne 0 -or !$next.Current.Name.Contains('En file') -or
                    $witness.Current.Name -ne $controlLabel -or (Get-FileHash -LiteralPath $settingsPath).Hash -ne $settingsHash) {
                    throw 'La dérogation a modifié un témoin ou les réglages.'
                }
                Assert-Source
                Write-Output "PID $($process.Id) · dérogation $($gpu.Current.Name) · suivant $($next.Current.Name) · pause.jpg en pause à zéro tentative · réglages identiques."

                Click-Control (Named $app 'Paramètres')
                $hours = Get-Pattern (Named $app 'Limiter les calculs aux plages horaires') ([Windows.Automation.TogglePattern]::Pattern)
                $hours.Toggle()
                Click-Control (Named $app 'Enregistrer les réglages')
                $null = Named $app 'Réglages enregistrés.'
                Click-Control (Named $app 'Indexation')
                $gpu = Find-Control $app $elementType::AutomationIdProperty 'job-matrix-next'
                $witness = Find-Control $app $elementType::AutomationIdProperty 'job-other-batch'
                $gpuWait = "En attente d’une charge GPU durablement faible."
                $timer.Restart()
                do {
                    $label = $gpu.Current.Name
                    if ($timer.Elapsed.TotalSeconds -gt 60) { throw "Motif GPU absent. $label" }
                    if (!$label.Contains($gpuWait)) { Start-Sleep -Milliseconds 200 }
                } until ($label.Contains($gpuWait))
                if ($witness.Current.Name -ne $controlLabel -or $label.Contains($opening)) { throw "Transition horaire incorrecte. $label" }
                if (!$label.Contains('En file') -or !$controlLabel.Contains('En file') -or
                    $controlLabel.Contains('En attente ') -or $controlLabel.Contains('Mesure de')) {
                    throw "Attente imprévue. GPU $label, témoin $controlLabel"
                }
                Write-Output "PID $($process.Id) · GPU $label · témoin $controlLabel"
                $null = New-Item -ItemType File -Path (Join-Path $base 'observed-wait')
                if (!$load.WaitForExit(7000) -or $load.ExitCode) { throw "Charge GPU non confirmée. Voir $base/load-errors.log" }
                Get-Content -LiteralPath (Join-Path $base 'load.log')
                $timer.Restart()
                do {
                    $label = $gpu.Current.Name
                    if ($timer.Elapsed.TotalSeconds -gt 60) { throw "Fin du lot CUDA absente. $label" }
                    if ($label -notmatch 'Terminé.*1 / 1 réussis · 0 en erreur') { Start-Sleep -Milliseconds 200 }
                } until ($label -match 'Terminé.*1 / 1 réussis · 0 en erreur')
                if ($label.Contains($gpuWait) -or $witness.Current.Name -ne $controlLabel) {
                    throw "Motif GPU résiduel ou carte témoin modifiée. $label · $($witness.Current.Name)"
                }
                Write-Output "PID $($process.Id) · GPU $label · témoin $($witness.Current.Name)"
                continue
            }
            if ($FaceJobPlanningSwitch -and $pass -eq 2) {
                Click-Control (Named $app 'Paramètres')
                $master = Get-Pattern (Named $app 'Planifier les calculs lourds') ([Windows.Automation.TogglePattern]::Pattern)
                if ($master.Current.ToggleState -ne 'Off') { throw 'Désactivation perdue au redémarrage.' }
                $master.Toggle()
                Click-Control (Named $app 'Enregistrer les réglages')
                $null = Named $app 'Réglages enregistrés.'
                Assert-CombinedSettings $true
                Click-Control (Named $app 'Indexation')
                $iss = Find-Control $app $elementType::AutomationIdProperty $issCardId
                Click-Control (Named $iss 'Reprendre')
                Assert-CombinedFaceWait @{'iss045e019776.jpg'=$held} $waitLabel
                $jobs = Read-FaceJobs
                if ($jobs['iss045e019776.jpg'].attempts -ne 0 -or $jobs['S69-31739.jpg'].published -ne $finished.published) {
                    throw 'Reprise hors créneau ou nouvelle publication inattendue.'
                }
                Write-Output "PID $($process.Id) · mode combiné restauré, ISS reste hors créneau après reprise et Apollo conserve sa publication."
                continue
            }
            if ($ScheduleSettings) {
                Click-Control (Named $app 'Paramètres')
                $master = Get-Pattern (Named $app 'Planifier les calculs lourds') ([Windows.Automation.TogglePattern]::Pattern)
                if ($pass -eq 1) {
                    if ($master.Current.ToggleState -ne 'Off') { throw 'Planification active sur profil neuf.' }
                    $master.Toggle()
                }
                $checkbox = Named $app 'Limiter les calculs aux plages horaires'
                $toggle = Get-Pattern $checkbox ([Windows.Automation.TogglePattern]::Pattern)
                $low = Get-Pattern (Named $app 'Attendre une faible utilisation du poste') ([Windows.Automation.TogglePattern]::Pattern)
                $idleLabel = "Durée d’inactivité (secondes)"
                $path = Join-Path $profile 'config/settings.json'
                if ($pass -eq 1) {
                    Click-Control (Named $app 'Ajouter une plage')
                    Click-Control (Named $app 'Retirer la plage 1')
                    if ($low.Current.ToggleState -ne 'Off') { throw 'Faible utilisation active sur profil neuf.' }
                    $low.Toggle()
                    Set-Field (Named $app $idleLabel) '17'
                    Set-Field (Named $app 'Seuil de reprise CPU (%)') '55'
                    Click-Control (Named $app 'Enregistrer les réglages')
                    $null = Named $app 'Pour chaque processeur, le seuil de reprise doit être inférieur au seuil de suspension.'
                    Set-Field (Named $app 'Seuil de suspension CPU (%)') '65'
                    Set-Field (Named $app 'Seuil de reprise GPU (%)') '23'
                    Set-Field (Named $app 'Seuil de suspension GPU (%)') '47'
                } else {
                    if ($toggle.Current.ToggleState -ne 'On') { throw 'Interrupteur non restauré.' }
                    if ($low.Current.ToggleState -ne 'On') { throw 'Faible utilisation non restaurée.' }
                    $idle = Get-Pattern (Named $app $idleLabel) ([Windows.Automation.ValuePattern]::Pattern)
                    if ($idle.Current.Value -ne '17') { throw 'Durée personnalisée non restaurée.' }
                    $null = Named $app 'Ajouter une plage'
                    $toggle.Toggle()
                }
                Click-Control (Named $app 'Enregistrer les réglages')
                $null = Named $app 'Réglages enregistrés.'
                $schedule = (Get-Content -Raw -LiteralPath $path | ConvertFrom-Json).backgroundSchedule
                if ($schedule.enabled -ne ($pass -eq 1) -or $schedule.windows.Count -ne 1 -or
                    $schedule.windows[0].day -ne 'Mon' -or $schedule.windows[0].start -ne '22:00' -or
                    $schedule.windows[0].end -ne '07:00') { throw 'Horaires enregistrés inattendus.' }
                if (!$schedule.lowUsage.enabled -or $schedule.lowUsage.idleSeconds -ne 17 -or
                    $schedule.lowUsage.cpuResume -ne 55 -or $schedule.lowUsage.cpuSuspend -ne 65 -or
                    $schedule.lowUsage.gpuResume -ne 23 -or $schedule.lowUsage.gpuSuspend -ne 47) {
                    throw 'Conditions de faible utilisation inattendues.'
                }
                Write-Output "PID $($process.Id) · passage $pass, horaires, inactivité et seuils vérifiés."
                continue
            }
            if ($ScheduledObjectsRoot) {
                $viewer = Open-FaceFixture 'formation' 'jpg' 'Objets détectés'
                $python = Join-Path $runtime 'python.exe'
                if ($pass -eq 1) {
                    $null = Named $viewer 'Photo non analysée.'
                    Click-Control (Named $viewer 'Analyser les objets')
                    $null = Named $viewer 'Analyse des objets en attente.'
                    $job = Read-JobRows $python "SELECT state, attempts FROM background_jobs WHERE operation='objects'"
                    $analyses = Read-JobRows $python "SELECT count(*) AS n FROM analyses WHERE kind='objects'"
                    if ($job.state -ne 'queued' -or $job.attempts -ne 0 -or $analyses.n -ne 0 -or (Get-Date) -ge $opening) {
                        throw 'Attente hors créneau sans inférence attendue.'
                    }
                    Write-Output "PID $($process.Id) · demande en attente à $(Get-Date -Format HH:mm:ss), ouverture à $($opening.ToString('HH:mm'))."
                }
                $zones = Named $viewer 'Zones détectées' 150
                $items = $zones.FindAll($scope, [Windows.Automation.PropertyCondition]::new(
                    $elementType::ControlTypeProperty, [Windows.Automation.ControlType]::ListItem))
                if ($items.Count -ne 2 -or (Get-Date) -lt $opening) { throw 'Deux régions attendues après ouverture.' }
                foreach ($item in $items) { $null = Named $item 'avion' }
                $job = Read-JobRows $python "SELECT state, attempts, completed FROM background_jobs WHERE operation='objects'"
                if ($job.state -ne 'completed' -or $job.attempts -ne 1 -or $job.completed -ne 1) {
                    throw 'Une publication en une tentative attendue.'
                }
                Write-Output "PID $($process.Id) · deux avions visibles à $(Get-Date -Format HH:mm:ss.fff), une tentative."
                continue
            }
            if ($ScheduledGroups) {
                Check-ScheduledGroups $pass
                continue
            }
            if ($ScheduledReview) {
                Check-ScheduledReview $pass
                continue
            }
            if ($FacePairAlbum) {
                Check-FacePairAlbum $pass
                continue
            }
            if ($FaceAlbum) {
                Check-FaceAlbum $pass
                continue
            }
            if ($FaceFixtures) {
                if ($FaceOmission) {
                    Check-FaceOmission $FaceOmission
                    continue
                }
                if ($FaceEngineSwitch) { Check-FaceEngineSwitch $pass; continue }
                if ($ManualFacePortrait) { Check-ManualFace $pass; continue }
                if ($HideFalseFace) { Check-HiddenFace $pass } else { Check-Faces $pass }
                continue
            }
            if ($FaceJobControls -and $pass -eq 2) {
                Click-Control (Named $app 'Indexation')
                $iss = Find-Control $app $elementType::AutomationIdProperty "job-$($paused['iss045e019776.jpg'].job_id)"
                $resume = Named $iss 'Reprendre'
                if ($iss.Current.Name -notmatch 'En pause\s*0 / 1 réussis · 0 en erreur') {
                    throw "Pause ISS absente après redémarrage : $($iss.Current.Name)"
                }
                $witness = Find-Control $app $elementType::AutomationIdProperty 'job-discovery-witness'
                $buttonCondition = [Windows.Automation.PropertyCondition]::new(
                    $elementType::ControlTypeProperty, [Windows.Automation.ControlType]::Button)
                if ($witness.Current.Name -notmatch 'Découverte\s*En file' -or $witness.FindFirst($scope, $buttonCondition)) {
                    throw "État ou commandes inattendus sur le témoin : $($witness.Current.Name)"
                }
                Write-Output "PID $($process.Id) · découverte du témoin en file sans commande et du travail facial en pause avec reprise."
                $restored = Read-FaceJobs
                foreach ($name in $paused.Keys) {
                    foreach ($field in 'job_id','state','attempts','sequence','published') {
                        if ($restored[$name].$field -ne $paused[$name].$field) {
                            throw "Après redémarrage, champ $field modifié pour $name."
                        }
                    }
                }
                Click-Control $resume
                Assert-FinishedFaceCards 1
                $done = Read-FaceJobs
                foreach ($name in $paused.Keys) {
                    if ($done[$name].job_id -ne $paused[$name].job_id -or
                        $done[$name].state -ne 'completed' -or $done[$name].attempts -ne 1) {
                        throw "Une tentative terminée attendue pour $name."
                    }
                }
                if ($done['S69-31739.jpg'].sequence -ne $paused['S69-31739.jpg'].sequence -or
                    $done['S69-31739.jpg'].published -ne $paused['S69-31739.jpg'].published -or
                    $null -eq $done['iss045e019776.jpg'].published) {
                    throw 'La reprise ISS a modifié le travail Apollo.'
                }
                Write-Output 'ISS en pause à 0/1 puis terminée à 1/1. Une tentative par photo, séquence Apollo conservée.'
                continue
            }
            if ($pass -eq 1) {
                if ($AdjacentIndex) {
                    Click-Control (Named $app 'Dossiers')
                    $null = Named $app 'Fichiers indexés'
                    $zero = [Windows.Automation.PropertyCondition]::new($elementType::NameProperty, '0')
                    if ($app.FindAll($scope, $zero).Count -lt 2) { throw 'Le profil de recette doit partir de zéro photo et zéro dossier indexés.' }
                    Invoke-AdjacentIndex
                    Assert-IndexCounts 2 0
                    if ($MetadataRecovery) {
                        Test-MetadataRecovery
                    } else {
                        Check-AdjacentPhotos
                        "PID $($process.Id) · deux JPEG ajoutés et deux miniatures affichées."
                    }
                    continue
                }
                if ($FaceJobFixtures) {
                    Click-Control (Named $app 'Indexation')
                    $null = Named $app 'Aucun travail suivi.'
                }
                if ($FolderTree -or $FaceJobFixtures) {
                    Click-Control (Named $app 'Dossiers')
                    Click-Control (Named $app 'Ajouter une racine')
                } else {
                    Click-Control (Named $app 'Paramètres')
                    $null = Named $app 'Sources et formats'
                    $null = Named $app 'Le moteur local répond.'
                    Click-Control (Named $app 'Ajouter un dossier')
                }
                $picker = $null
                foreach ($attempt in 1..100) {
                    $windows = [GalleryWindows]::OwnedBy($process.Id)
                    foreach ($handle in $windows) {
                        $candidate = $elementType::FromHandle($handle)
                        if ($candidate.Current.Name -eq 'Choisir un dossier de photos') { $picker = $candidate; break }
                    }
                    if ($picker) { break }
                    Start-Sleep -Milliseconds 100
                }
                if (!$picker) {
                    $windowNames = foreach ($handle in $windows) { $elementType::FromHandle($handle).Current.Name }
                    throw "Sélecteur absent des fenêtres du processus : $($windowNames -join ', ')"
                }
                $editCondition = [Windows.Automation.PropertyCondition]::new(
                    $elementType::IsValuePatternAvailableProperty, $true)
                $entered = $false
                foreach ($attempt in 1..50) {
                    $folderFields = @($picker.FindAll($scope, $editCondition) | Where-Object {
                        $_.Current.Name -in @('Folder:', 'Dossier :', 'Dossier:') -or
                            $_.Current.AutomationId -in @('1148', '1152', 'FileNameControlHost')
                    })
                    if ($folderFields.Count) {
                        $pattern = Get-Pattern $folderFields[0] ([Windows.Automation.ValuePattern]::Pattern)
                        $pattern.SetValue($source.FullName)
                        $entered = $pattern.Current.Value -eq $source.FullName
                    } else {
                        $entered = [GalleryWindows]::SetFolder($handle, $source.FullName)
                    }
                    if ($entered) { break }
                    Start-Sleep -Milliseconds 100
                }
                if (!$entered) { throw 'Chemin synthétique non confirmé dans le sélecteur.' }
                $confirmed = $false
                foreach ($attempt in 1..50) {
                    if ([GalleryWindows]::ConfirmFolder($handle)) { $confirmed = $true; break }
                    Start-Sleep -Milliseconds 100
                }
                if (!$confirmed) { throw 'Bouton natif de confirmation du sélecteur introuvable.' }
                if ($FaceJobFixtures) {
                    $null = Named $app "Développer $($source.FullName)"
                    Click-Control (Named $app 'Paramètres')
                    if ($FaceJobLowUsage) {
                        $master = Get-Pattern (Named $app 'Planifier les calculs lourds') ([Windows.Automation.TogglePattern]::Pattern)
                        if ($master.Current.ToggleState -eq 'Off') {
                            $master.Toggle()
                            $hours = Get-Pattern (Named $app 'Limiter les calculs aux plages horaires') ([Windows.Automation.TogglePattern]::Pattern)
                            $hours.Toggle()
                        }
                        $low = Get-Pattern (Named $app 'Attendre une faible utilisation du poste') ([Windows.Automation.TogglePattern]::Pattern)
                        $low.Toggle()
                        Set-Field (Named $app 'Seuil de suspension CPU (%)') '100'
                        Set-Field (Named $app 'Seuil de reprise CPU (%)') '95'
                        # Calibrer après la fermeture du sélecteur natif, qui peut réinitialiser l’inactivité.
                        $idle = if ($FaceJobGpuUnavailable) { 10 } elseif ($FaceJobActivity -or $FaceJobCombined) { 22 } else { [GalleryWindows]::IdleSeconds() + 22 }
                        Set-Field (Named $app "Durée d’inactivité (secondes)") ([string]$idle)
                        Click-Control (Named $app 'Enregistrer les réglages')
                        $null = Named $app 'Réglages enregistrés.'
                        $idleLabel = "En attente de la durée d’inactivité réglée dans Performances."
                        if ($FaceJobGpuUnavailable) {
                            $waitLabel = 'Mesure de charge GPU indisponible. Vous pouvez choisir les plages horaires dans Performances.'
                        } elseif (!$FaceJobCombined -and !$FaceJobRunNow) { $waitLabel = $idleLabel }
                    }
                    Click-Control (Named $app 'Importer le dossier photos-recette')
                    Click-Control (Named $app 'Indexation')
                    if ($FaceJobScheduleClosing -or $FaceJobActivity) {
                        Assert-FaceAdmissionInterrupted
                        continue
                    }
                    if ($FaceJobSchedule -or $FaceJobLowUsage) {
                        $null = Named $app 'Mettre en pause'
                        $queued = Read-FaceJobs
                        foreach ($job in $queued.Values) {
                            if ($job.state -ne 'queued' -or $job.attempts -ne 0 -or $null -ne $job.published) {
                                throw "Travail déjà engagé avant admission pour $($job.relative_path)."
                            }
                        }
                        if ($FaceJobGpuUnavailable) {
                            # With no open photo, the dispatcher selects the lowest queued ID.
                            $order = @($queued.Values | Sort-Object job_id -CaseSensitive)
                            if ($order.Count -ne 2) { throw 'Deux travaux en file attendus.' }
                            $selected = Find-Control $app $elementType::AutomationIdProperty "job-$($order[0].job_id)"
                            $witness = Find-Control $app $elementType::AutomationIdProperty "job-$($order[1].job_id)"
                            $timer = [Diagnostics.Stopwatch]::StartNew()
                            while (!$selected.Current.Name.Contains($waitLabel)) {
                                if ($timer.Elapsed.TotalSeconds -ge 20) { throw "Motif GPU attendu sur le lot sélectionné : $($selected.Current.Name)" }
                                Start-Sleep -Milliseconds 200
                            }
                            if ($witness.Current.Name.Contains($waitLabel) -or $witness.Current.Name -notmatch "En file d’attente") {
                                throw "Motif GPU hors du lot sélectionné ou témoin absent : $($witness.Current.Name)"
                            }
                            Write-Output "PID $($process.Id) · motif GPU natif sur $($order[0].job_id), témoin en file $($order[1].job_id)."
                        } elseif ($FaceJobSchedulePause -or $FaceJobScheduleOpening -or $FaceJobLowUsage) {
                            foreach ($job in $queued.Values) {
                                $card = Find-Control $app $elementType::AutomationIdProperty "job-$($job.job_id)"
                                $timer = [Diagnostics.Stopwatch]::StartNew()
                                while (!$card.Current.Name.Contains($waitLabel)) {
                                    if ($timer.Elapsed.TotalSeconds -ge 15) { throw "Condition de reprise attendue ($waitLabel) sur la carte : $($card.Current.Name)" }
                                    Start-Sleep -Milliseconds 200
                                }
                            }
                        }
                        if ($FaceJobRunNow) {
                            Assert-CombinedFaceWait $queued $waitLabel
                            $settingsPath = Join-Path $config 'settings.json'
                            $settingsBefore = Get-Content -Raw -LiteralPath $settingsPath
                            $schedule = ($settingsBefore | ConvertFrom-Json).backgroundSchedule
                            if (!$schedule.enabled -or !$schedule.lowUsage.enabled) { throw 'Mode combiné attendu.' }
                            $held = Find-Control $app $elementType::AutomationIdProperty "job-$($queued['pause.jpg'].job_id)"
                            Click-Control (Named $held 'Mettre en pause')
                            $null = Named $held 'Reprendre'
                            # Choose the last queued ID to exercise priority over the default candidate.
                            $order = @($queued.Values | Where-Object relative_path -ne 'pause.jpg' | Sort-Object job_id -CaseSensitive)
                            $selected = Find-Control $app $elementType::AutomationIdProperty "job-$($order[1].job_id)"
                            Click-Control (Named $selected 'Exécuter maintenant')
                            $timer = [Diagnostics.Stopwatch]::StartNew()
                            while ($selected.Current.Name -notmatch 'Terminé\s*1 / 1 réussis · 0 en erreur') {
                                if ($timer.Elapsed.TotalSeconds -ge 60) { throw "Détection demandée inachevée : $($selected.Current.Name)" }
                                Start-Sleep -Milliseconds 200
                            }
                            Assert-CombinedFaceWait @{$order[0].relative_path = $order[0]} $waitLabel
                            $snapshot = Read-FaceJobs
                            $done = $snapshot[$order[1].relative_path]
                            $paused = $snapshot['pause.jpg']
                            if ($done.state -ne 'completed' -or $done.attempts -ne 1 -or $null -eq $done.published -or
                                $paused.state -ne 'paused' -or $paused.attempts -ne 0 -or $null -ne $paused.published -or
                                (Get-Content -Raw -LiteralPath $settingsPath) -cne $settingsBefore) {
                                throw 'Publication isolée, pause ou conservation des réglages en échec.'
                            }
                            Write-Output "PID $($process.Id) · $($order[1].relative_path) à 1/1 en une tentative, $($order[0].relative_path) en attente et pause.jpg en pause à zéro tentative, réglages combinés identiques."
                            continue
                        }
                        if ($FaceJobSchedulePause) {
                            $issCardId = "job-$($queued['iss045e019776.jpg'].job_id)"
                            $iss = Find-Control $app $elementType::AutomationIdProperty $issCardId
                            Click-Control (Named $iss 'Mettre en pause')
                            $null = Named $iss 'Reprendre'
                            if ($iss.Current.Name -notmatch 'En pause' -or $iss.Current.Name -match 'Hors créneau') {
                                throw "Motif de pause ISS inattendu : $($iss.Current.Name)"
                            }
                        }
                        if ($FaceJobGpuUnavailable) {
                            Click-Control (Named $app 'Paramètres')
                            $null = Named $app 'Performances'
                            $hours = Get-Pattern (Named $app 'Limiter les calculs aux plages horaires') ([Windows.Automation.TogglePattern]::Pattern)
                            $low = Get-Pattern (Named $app 'Attendre une faible utilisation du poste') ([Windows.Automation.TogglePattern]::Pattern)
                            $hours.Toggle()
                            $low.Toggle()
                            Click-Control (Named $app 'Enregistrer les réglages')
                            $null = Named $app 'Réglages enregistrés.'
                            $saved = (Get-Content -Raw (Join-Path $config 'settings.json') | ConvertFrom-Json).backgroundSchedule
                            if (!$saved.enabled -or $saved.lowUsage.enabled -or $saved.windows.Count -ne 1 -or
                                $saved.windows[0].day -ne $day -or $saved.windows[0].start -ne $start -or $saved.windows[0].end -ne $end) {
                                throw 'Le profil doit retenir uniquement les horaires avec le créneau ouvert prévu.'
                            }
                            Click-Control (Named $app 'Indexation')
                        } elseif ($FaceJobCombined) {
                            while ([GalleryWindows]::IdleSeconds() -lt $idle) {
                                if ((Get-Date) -ge $opening) { throw "Repos hors créneau non observé." }
                                Start-Sleep -Milliseconds 200
                            }
                            Assert-CombinedFaceWait $queued $waitLabel
                            if ((Get-Date) -ge $opening -or [GalleryWindows]::IdleSeconds() -lt $idle) { throw "Repos hors créneau attendu." }
                            Write-Output "PID $($process.Id) · hors plage au repos, deux cartes en attente et zéro tentative."
                            while ((Get-Date) -lt $opening.AddSeconds(-5)) { Start-Sleep -Milliseconds 200 }
                            if ((Get-Date) -ge $opening) { throw "Activité attendue avant ouverture." }
                            [GalleryWindows]::SignalActivity()
                            while ((Get-Date) -lt $opening) { Start-Sleep -Milliseconds 200 }
                            Assert-CombinedFaceWait $queued $idleLabel
                            if ([GalleryWindows]::IdleSeconds() -ge $idle) { throw "Activité attendue dans le créneau." }
                            Write-Output "PID $($process.Id) · plage ouverte à $start, inactivité sous $idle s, deux cartes en attente et zéro tentative."
                        } elseif ($FaceJobScheduleOpening) {
                            if ((Get-Date) -ge $opening) { throw "Les cartes doivent être observées avant l’ouverture." }
                            Write-Output "PID $($process.Id) · deux travaux en attente, ouverture prévue à $start."
                            while ((Get-Date) -lt $opening) {
                                foreach ($job in $queued.Values) {
                                    $card = Find-Control $app $elementType::AutomationIdProperty "job-$($job.job_id)"
                                    $label = $card.Current.Name
                                    if ((Get-Date) -lt $opening -and !$label.Contains($waitLabel)) {
                                        throw "Motif disparu avant l’ouverture : $label"
                                    }
                                }
                                Start-Sleep -Milliseconds 200
                            }
                        } elseif ($FaceJobLowUsage) {
                            Write-Output "PID $($process.Id) · deux cartes à zéro tentative. $waitLabel Seuil de repos : $idle s."
                        } else {
                            Click-Control (Named $app 'Paramètres')
                            $checkbox = Named $app 'Planifier les calculs lourds'
                            $toggle = Get-Pattern $checkbox ([Windows.Automation.TogglePattern]::Pattern)
                            if ($toggle.Current.ToggleState -ne 'On') { throw 'Restriction horaire attendue.' }
                            $toggle.Toggle()
                            Click-Control (Named $app 'Enregistrer les réglages')
                            $null = Named $app 'Réglages enregistrés.'
                            Click-Control (Named $app 'Indexation')
                        }
                        if ($FaceJobSchedulePause) {
                            $apollo = Find-Control $app $elementType::AutomationIdProperty "job-$($queued['S69-31739.jpg'].job_id)"
                            $timer = [Diagnostics.Stopwatch]::StartNew()
                            while ($apollo.Current.Name -notmatch 'Terminé\s*1 / 1 réussis · 0 en erreur') {
                                if ($timer.Elapsed.TotalSeconds -ge 60) { throw "État Apollo inattendu : $($apollo.Current.Name)" }
                                Start-Sleep -Milliseconds 200
                            }
                            $iss = Find-Control $app $elementType::AutomationIdProperty $issCardId
                            $resume = Named $iss 'Reprendre'
                            if ($apollo.Current.Name -match 'Hors créneau' -or $iss.Current.Name -match 'Hors créneau') {
                                throw 'Motif horaire encore affiché après admission ou en pause.'
                            }
                            $paused = Read-FaceJobs
                            $held = $paused['iss045e019776.jpg']
                            $finished = $paused['S69-31739.jpg']
                            if ($held.state -ne 'paused' -or $held.attempts -ne 0 -or $null -ne $held.published -or
                                $finished.state -ne 'completed' -or $finished.attempts -ne 1 -or $null -eq $finished.published) {
                                throw 'Après ouverture du créneau, Apollo doit être publiée et ISS rester en pause à zéro tentative.'
                            }
                            if ($FaceJobPlanningSwitch) {
                                Assert-CombinedSettings $false
                                Write-Output "PID $($process.Id) · ancien profil combiné désactivé, Apollo publiée une fois, ISS en pause à zéro tentative."
                                continue
                            }
                            Click-Control $resume
                        }
                        Assert-FinishedFaceCards 2
                        $done = Read-FaceJobs
                        foreach ($name in $queued.Keys) {
                            if ($done[$name].job_id -ne $queued[$name].job_id -or $done[$name].state -ne 'completed' -or
                                $done[$name].attempts -ne 1 -or $null -eq $done[$name].published) {
                                throw "Une tentative et une publication attendues pour $name."
                            }
                        }
                        if ($FaceJobSchedulePause) {
                            if ($done['S69-31739.jpg'].published -ne $finished.published) { throw 'Publication Apollo remplacée.' }
                            Write-Output "PID $($process.Id) · Apollo publiée, ISS à zéro tentative en pause puis publiée sur reprise manuelle."
                        } elseif ($FaceJobGpuUnavailable) {
                            Write-Output "PID $($process.Id) · mode horaire enregistré, une tentative et une publication par photo."
                        } elseif ($FaceJobLowUsage) {
                            Write-Output "PID $($process.Id) · deux publications automatiques après inactivité, une tentative par photo."
                        } elseif ($FaceJobScheduleOpening) {
                            Write-Output "PID $($process.Id) · Apollo et ISS publiées une fois à l’ouverture du créneau, Indexation toujours affichée."
                        } else {
                            Write-Output "PID $($process.Id) · Apollo et ISS, de zéro à une tentative après enregistrement."
                        }
                        continue
                    }
                    if ($FaceJobNavigation -or $FaceJobViewerClose) {
                        $null = Named $app 'Mettre en pause'
                        $jobs = Read-FaceJobs
                        $order = @($jobs.Values | Sort-Object job_id -CaseSensitive)
                        foreach ($job in $order) {
                            if ($job.state -ne 'queued' -or $job.attempts -ne 0 -or $null -ne $job.published) {
                                throw "Travail déjà engagé pour $($job.relative_path)."
                            }
                        }
                        $first = $order[0].relative_path
                        $second = $order[1].relative_path
                        Click-Control (Named $app 'Photothèque')
                        $grid = Named $app 'Photos'
                        $tile = Named $grid $first
                        $selection = Get-Pattern $tile ([Windows.Automation.TogglePattern]::Pattern)
                        if ($selection.Current.ToggleState -ne [Windows.Automation.ToggleState]::On) { $selection.Toggle() }
                        Click-Control (Named $app 'Ouvrir la visionneuse')
                        $viewer = Find-Control $app $elementType::ClassNameProperty 'photo-viewer'
                        $null = Named $viewer $first
                        $direction = if ($viewer.FindFirst($scope, [Windows.Automation.PropertyCondition]::new(
                            $elementType::NameProperty, 'Suivante')).Current.IsEnabled) { 'Suivante' } else { 'Précédente' }
                        Click-Control (Named $viewer $direction)
                        $null = Named $viewer $second
                        if ($FaceJobViewerClose) {
                            Click-Control (Named $viewer 'Fermer')
                            $null = Named $app 'Ouvrir la visionneuse'
                        }
                        Remove-Item -LiteralPath $gate.FullName
                        $timer = [Diagnostics.Stopwatch]::StartNew()
                        do {
                            Start-Sleep -Milliseconds 500
                            $done = Read-FaceJobs
                        } until (($done[$first].state -eq 'completed' -and $done[$second].state -eq 'completed') -or
                            $timer.Elapsed.TotalSeconds -ge 60)
                        foreach ($name in @($first, $second)) {
                            if ($done[$name].state -ne 'completed' -or $done[$name].attempts -ne 1 -or
                                $null -eq $done[$name].published) { throw "Analyse non terminée pour $name." }
                        }
                        # A single consumer inserts each new result before claiming the next job.
                        if ($FaceJobViewerClose) {
                            if ($done[$first].published -ge $done[$second].published) { throw "Ordre ordinaire non rétabli après fermeture sur $second." }
                            Write-Output "Après fermeture sur $second, ordre ordinaire confirmé : $first puis $second."
                        } else {
                            if ($done[$second].published -ge $done[$first].published) { throw "Priorité absente pour $second." }
                            Write-Output "File ordinaire : $first puis $second. Après navigation : $second puis $first."
                            Click-Control (Named $viewer 'Fermer')
                        }
                        Click-Control (Named $app 'Indexation')
                    }
                    if ($FaceJobControls) {
                        $null = Named $app 'Mettre en pause'
                        $jobs = Read-FaceJobs
                        $iss = Find-Control $app $elementType::AutomationIdProperty "job-$($jobs['iss045e019776.jpg'].job_id)"
                        Click-Control (Named $iss 'Mettre en pause')
                        $null = Named $iss 'Reprendre'
                        Click-Control (Named $app 'Photothèque')
                        $tile = Named (Named $app 'Photos') 'iss045e019776.jpg'
                        $selection = Get-Pattern $tile ([Windows.Automation.TogglePattern]::Pattern)
                        if ($selection.Current.ToggleState -ne [Windows.Automation.ToggleState]::On) { $selection.Toggle() }
                        Click-Control (Named $app 'Ouvrir la visionneuse')
                        $viewer = Find-Control $app $elementType::ClassNameProperty 'photo-viewer'
                        $null = Named $viewer 'iss045e019776.jpg'
                        Remove-Item -LiteralPath $gate.FullName
                        $timer = [Diagnostics.Stopwatch]::StartNew()
                        do {
                            Start-Sleep -Milliseconds 500
                            $paused = Read-FaceJobs
                        } until ($paused['S69-31739.jpg'].state -eq 'completed' -or $timer.Elapsed.TotalSeconds -ge 60)
                        if ($null -eq $paused['S69-31739.jpg'].published -or $null -ne $paused['iss045e019776.jpg'].published) {
                            throw 'Seule la publication du résultat Apollo était attendue pendant la pause ISS.'
                        }
                        $null = Named $viewer 'iss045e019776.jpg'
                        Click-Control (Named $viewer 'Fermer')
                        Click-Control (Named $app 'Indexation')
                        $apollo = Find-Control $app $elementType::AutomationIdProperty "job-$($jobs['S69-31739.jpg'].job_id)"
                        $iss = Find-Control $app $elementType::AutomationIdProperty "job-$($jobs['iss045e019776.jpg'].job_id)"
                        if ($apollo.Current.Name -notmatch 'Terminé\s*1 / 1 réussis · 0 en erreur') {
                            throw "Apollo : $($apollo.Current.Name)"
                        }
                        if ($iss.Current.Name -notmatch 'En pause\s*0 / 1 réussis · 0 en erreur') {
                            throw "Pause ISS à 0/1 attendue : $($iss.Current.Name)"
                        }
                        if ($paused['iss045e019776.jpg'].state -ne 'paused' -or
                            $paused['iss045e019776.jpg'].attempts -ne 0 -or
                            $paused['S69-31739.jpg'].attempts -ne 1) { throw 'Tentatives inattendues avant reprise.' }
                        Write-Output "PID $($process.Id) · Apollo publiée, ISS en pause à zéro tentative avant fermeture."
                        continue
                    }
                    Assert-FinishedFaceCards 2
                    continue
                }
                if ($FolderTree) {
                    (Get-Pattern (Named $app "Développer $($source.FullName)") ([Windows.Automation.ExpandCollapsePattern]::Pattern)).Expand()
                    $rootToggle = Get-Pattern (Named $app "Indexer $($source.FullName)") ([Windows.Automation.TogglePattern]::Pattern)
                    $rootToggle.Toggle()
                    $exclude = Get-Pattern (Named $app 'Indexer Exclus') ([Windows.Automation.TogglePattern]::Pattern)
                    for ($attempt=0; $attempt -lt 30 -and $exclude.Current.ToggleState -ne [Windows.Automation.ToggleState]::On; $attempt++) {
                        Start-Sleep -Milliseconds 100
                    }
                    if ($exclude.Current.ToggleState -ne [Windows.Automation.ToggleState]::On) { throw 'La sélection de la racine ne se propage pas.' }
                    $exclude.Toggle()
                    for ($attempt=0; $attempt -lt 30 -and $rootToggle.Current.ToggleState -ne [Windows.Automation.ToggleState]::Indeterminate; $attempt++) {
                        Start-Sleep -Milliseconds 100
                    }
                    if ($rootToggle.Current.ToggleState -ne [Windows.Automation.ToggleState]::Indeterminate) { throw 'État partiel absent sur la racine.' }
                    Click-Control (Named $app 'Indexer la sélection')
                    $null = Named $app "Suivi de l’indexation" 15
                    $null = Named $app '1 photo vérifiée' 90
                    $null = Named $app 'Indexation terminée.'
                    $null = Named $app 'Débit moyen depuis le départ'
                    $null = Named $app 'Taille cumulée des fichiers indexés'
                    $null = Named $app "Taille de l’index SQLite"
                    Click-Control (Named $app 'Inclus')
                    $null = Named $app 'Inclus.jpg'
                    Click-Control (Named $app 'Exclus')
                    $null = Named $app 'Aucune photo indexée directement dans ce dossier.'
                    Assert-Source
                    'Arbre natif : état partiel, branche exclue et photo indexée vérifiés.'
                    continue
                }
                Click-Control (Named $app 'Photothèque')
                $null = Named $app '32 photos trouvées.' 120
                # The final batch may publish while the native search button is being invoked.
                Click-Control (Named $app 'Rechercher')
                Click-Control (Named $app 'Dossiers')
                $null = Named $app 'Import terminé pour photos-recette.' 180
                Click-Control (Named $app 'Ouvrir la photothèque')
                $null = Named $app '60 photos trouvées.' 45
                Assert-Source
            } else {
                if ($AdjacentIndex) {
                    Check-AdjacentPhotos
                    Click-Control (Named $app 'Dossiers')
                    Invoke-AdjacentIndex
                    Assert-IndexCounts 0 2
                    Check-AdjacentPhotos
                    "PID $($process.Id) · deux JPEG retrouvés, deux déjà à jour au rejeu, aucun doublon."
                    continue
                }
                if ($FolderTree) {
                    $null = Named $app '1 photo trouvée.' 45
                    Click-Control (Named $app 'Dossiers')
                    (Get-Pattern (Named $app "Développer $($source.FullName)") ([Windows.Automation.ExpandCollapsePattern]::Pattern)).Expand()
                    Click-Control (Named $app 'Inclus')
                    $null = Named $app 'Inclus.jpg'
                    $labels = $app.FindAll($scope,[Windows.Automation.Condition]::TrueCondition) |
                        ForEach-Object {$_.Current.Name}
                    if (!($labels -match '(?<!\d)1 photo indexée')) { throw 'Statut indexé absent après redémarrage.' }
                    $catalog = $app.FindFirst($scope, [Windows.Automation.PropertyCondition]::new(
                        $elementType::NameProperty, 'Présence dans le catalogue · Inclus'))
                    if (!$catalog) { throw 'Case du catalogue absente.' }
                    $toggle = Get-Pattern $catalog ([Windows.Automation.TogglePattern]::Pattern)
                    for ($attempt=0; $attempt -lt 100 -and $toggle.Current.ToggleState -ne [Windows.Automation.ToggleState]::On; $attempt++) { Start-Sleep -Milliseconds 100 }
                    if ($toggle.Current.ToggleState -ne [Windows.Automation.ToggleState]::On) {
                        throw 'Le dossier déjà indexé doit avoir une case du catalogue cochée.'
                    }
                    $rootCatalog = $app.FindFirst($scope, [Windows.Automation.PropertyCondition]::new(
                        $elementType::NameProperty, "Présence dans le catalogue · $($source.FullName)"))
                    $rootCoverage = Get-Pattern $rootCatalog ([Windows.Automation.TogglePattern]::Pattern)
                    if ($rootCoverage.Current.ToggleState -ne [Windows.Automation.ToggleState]::Indeterminate) {
                        throw 'La racine doit rester partielle puisque la branche Exclus manque.'
                    }


                    Assert-Source
                    'Arbre natif : racine et photo conservées après redémarrage.'
                    continue
                }
                # The controls can appear while the initial catalog query is still loading.
                $null = Named $app '60 photos trouvées.' 45
            }
            Check-Gallery
            Check-PersonalTags $pass
            Check-PersonalText $pass
            if ($pass -eq 1) {
                # The fresh catalog is open and the import has released its temporary directory pins.
                $sourceLock = [GalleryWindows]::BlockSourceReads($source.FullName)
                try {
                    Submit-Search 'grille' '' '3 photos trouvées.'
                    Check-GridPixels 'offline'
                } finally { $sourceLock.Dispose() }
                Submit-Search 'absentsansresultat' '' 'La photothèque est vide.'
                Submit-Search 'grille' '' '3 photos trouvées.'
                Check-GridPixels 'filtered'
                Assert-Source
            }
            if ($pass -eq 2 -and $SemanticQualificationRoot) {
                $memory = Get-CimInstance Win32_PerfRawData_PerfOS_Memory
                $available = [long]$memory.AvailableBytes
                $commitRoom = [long]$memory.CommitLimit - [long]$memory.CommittedBytes
                if ($available -le 0 -or $commitRoom -le 0) { throw 'Compteurs mémoire indisponibles.' }
                $measure = Join-Path $Project 'worker/semantic/measure-windows-memory.ps1'
                $worker = & $measure -QualificationRoot $SemanticQualificationRoot -Onnx -DisableGraphOptimizations | ConvertFrom-Json
                Check-Gallery
                [ordered]@{
                    available_physical_before_bytes = $available
                    commit_limit_before_bytes = [long]$memory.CommitLimit
                    committed_before_bytes = [long]$memory.CommittedBytes
                    available_commit_before_bytes = $commitRoom
                    worker = $worker
                } | ConvertTo-Json -Depth 3
            }
            Write-Output "Passage $pass : nom, appareil, ete, filtre exact, fiche, ponctuation et pagination vérifiés."
        } catch {
            Write-Warning $_.Exception.Message
            throw
        } finally {
            if (!$process.HasExited) {
                $null = $process.CloseMainWindow()
                if (!$process.WaitForExit(5000)) { $process.Kill(); if ($?) { Write-Warning 'Fenêtre de recette forcée à la fermeture.' } }
            }
            Assert-Source
        }
    }
} finally {
    if ($MetadataRecovery -and (Test-Path -LiteralPath $disabledScript)) {
        [IO.File]::Move($disabledScript, $exiftoolScript)
    }
    if ($CudaPython -and $load -and !$load.HasExited) { $load.Kill(); $load.WaitForExit() }
    $env:WEBVIEW2_USER_DATA_FOLDER = $previousWebview
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = $previousArgs
    if ($previousDpi -ne [IntPtr]::Zero) { [void][GalleryPixels]::SetThreadDpiAwarenessContext($previousDpi) }
}
