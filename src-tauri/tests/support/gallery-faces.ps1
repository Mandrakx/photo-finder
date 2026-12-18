function Enter-FaceFixtureFolder($picker, [string]$folder, [int]$processId) {
    # Navigate the dialog itself before confirming, even if Windows restored a prior selection.
    $dialog = [IntPtr]$picker.Current.NativeWindowHandle
    [void][GalleryWindows]::SetForegroundWindow($dialog)
    if ([GalleryWindows]::GetForegroundWindow() -ne $dialog) { throw 'Sélecteur hors du premier plan.' }
    [Windows.Forms.SendKeys]::SendWait('%d')
    $address = $elementType::FocusedElement
    if ($address.Current.ProcessId -ne $processId -or $address.Current.ControlType -ne [Windows.Automation.ControlType]::Edit) {
        throw "Barre d’adresse du sélecteur indisponible."
    }
    $value = $address.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern)
    $value.SetValue($folder)
    if ($value.Current.Value -ne $folder -or [GalleryWindows]::GetForegroundWindow() -ne $dialog) {
        throw 'Adresse du dossier de recette non confirmée.'
    }
    [Windows.Forms.SendKeys]::SendWait('{ENTER}')
    $toolbars = [Windows.Automation.PropertyCondition]::new(
        $elementType::ControlTypeProperty, [Windows.Automation.ControlType]::ToolBar)
    $entered = $false
    foreach ($attempt in 1..50) {
        $entered = @($picker.FindAll($scope, $toolbars) | Where-Object {
            $_.Current.Name -match ('^(Address|Adresse)\s*:\s*' + [regex]::Escape($folder) + '$')
        }).Count -eq 1
        if ($entered) { break }
        Start-Sleep -Milliseconds 100
    }
    if (!$entered) { throw 'Dossier actif du sélecteur différent des copies de recette.' }
}

# The group is stored in portrait orientation with EXIF 6; its upright image is 2:1.
function Open-FaceFixture([string]$stem) {
    Submit-Search $stem '' '1 photo trouvée.' | Out-Host
    $label = if ($stem -eq 'visage-illisible') { "Miniature indisponible $stem.jpg" } else { "$stem.jpg" }
    $tile = Named (Named $app 'Photos') $label
    (Get-Pattern $tile ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
    Click-Control (Named $app 'Ouvrir la visionneuse') | Out-Host
    [void][GalleryWindows]::SetForegroundWindow($app.Current.NativeWindowHandle)
    $viewer = Find-Control $app $elementType::ClassNameProperty 'photo-viewer'
    $button = Named $viewer 'Visages'
    $expand = $null
    if ($button.TryGetCurrentPattern([Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$expand)) {
        $expand.Expand()
    } else {
        $button.SetFocus()
        Send-ViewerKey '{ENTER}'
    }
    $viewer
}

function Get-FaceBounds($viewer, [double]$aspect) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        try {
            $image = Find-Control $viewer $elementType::ControlTypeProperty ([Windows.Automation.ControlType]::Image)
            $imageBounds = $image.Current.BoundingRectangle
            if ($imageBounds.IsEmpty -or [Math]::Abs($imageBounds.Width / $imageBounds.Height - $aspect) -gt 0.06) {
                throw "Orientation inattendue : $($imageBounds.Width) × $($imageBounds.Height)."
            }
            $bounds = @(1..2 | ForEach-Object { (Named $viewer "Visage $_").Current.BoundingRectangle } |
                Sort-Object Left)
            foreach ($index in 0..1) {
                $box = $bounds[$index]
                $x = ($box.Left - $imageBounds.Left) / $imageBounds.Width
                $y = ($box.Top - $imageBounds.Top) / $imageBounds.Height
                $expectedX = @(0.18, 0.73)[$index]
                if ($box.IsEmpty -or [Math]::Abs($x - $expectedX) -gt 0.08 -or $y -lt 0.08 -or $y -gt 0.25) {
                    throw "Cadre $index mal placé : ($x, $y)."
                }
            }
            return $bounds
        } catch {
            if ($timer.Elapsed.TotalSeconds -ge 5) { throw }
            Start-Sleep -Milliseconds 100
        }
    } while ($true)
}

function Check-Faces([int]$pass) {
    $null = Named $app '3 photos trouvées.' 45
    $viewer = Open-FaceFixture 'visage-groupe'
    if ($pass -eq 1) {
        $null = Named $viewer 'Visages non analysés.'
        Click-Control (Named $viewer 'Analyser les visages')
    }
    $null = Named $viewer '2 visages détectés.' 60
    $bounds = Get-FaceBounds $viewer 2
    $first = Named $viewer 'Visage 1'
    $first.SetFocus()
    Send-ViewerKey '{ENTER}'
    $null = Find-Control $viewer $elementType::AutomationIdProperty 'viewer-face-selection'
    Click-Control (Named $viewer 'Agrandir le zoom')
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        $larger = @(1..2 | ForEach-Object { (Named $viewer "Visage $_").Current.BoundingRectangle } |
            Sort-Object Left)
        $scale = @(0..1 | ForEach-Object { $larger[$_].Width / $bounds[$_].Width })
        if ([Math]::Abs($scale[0] - 1.5) -le 0.08 -and [Math]::Abs($scale[1] - 1.5) -le 0.08) { break }
        Start-Sleep -Milliseconds 100
    } while ($timer.Elapsed.TotalSeconds -lt 5)
    if ([Math]::Abs($scale[0] - 1.5) -gt 0.08 -or [Math]::Abs($scale[1] - 1.5) -gt 0.08) {
        throw "Échelle des cadres après zoom : $($scale -join ', ')."
    }
    $distance = $bounds[1].Left - $bounds[0].Left
    if ([Math]::Abs(($larger[1].Left - $larger[0].Left) / $distance - 1.5) -gt 0.08) {
        throw 'Position relative des cadres incorrecte au zoom.'
    }
    Click-Control (Named $viewer 'Fermer')

    $viewer = Open-FaceFixture 'visage-vide'
    if ($pass -eq 1) {
        $null = Named $viewer 'Visages non analysés.'
        Click-Control (Named $viewer 'Analyser les visages')
    }
    $null = Named $viewer 'Aucun visage détecté.' 60
    Click-Control (Named $viewer 'Fermer')

    $viewer = Open-FaceFixture 'visage-illisible'
    $null = Named $viewer 'Aperçu indisponible.'
    $null = Named $viewer 'Visages non analysés.'
    Click-Control (Named $viewer 'Analyser les visages')
    $null = Named $viewer "L’aperçu de cette photo est illisible." 60
    $diagnostic = $viewer.FindAll($scope, [Windows.Automation.Condition]::TrueCondition) |
        ForEach-Object { $_.Current.Name } |
        Select-String -Pattern 'Code PREVIEW_UNREADABLE · diagnostic ([0-9a-f-]{36})' |
        Select-Object -First 1
    if (!$diagnostic) { throw 'Diagnostic de décodage absent de la visionneuse.' }
    $correlation = $diagnostic.Matches[0].Groups[1].Value
    $line = "pid=$($process.Id) ANALYSIS_ERROR feature=faces.analyze code=PREVIEW_UNREADABLE correlation=$correlation"
    $journal = Join-Path $env:LOCALAPPDATA 'io.github.mandrakx.photofinder/logs/photo-finder.log'
    if (!(Select-String -LiteralPath $journal -SimpleMatch $line -Quiet)) {
        throw 'Diagnostic de décodage absent du journal pour cette analyse.'
    }
    Click-Control (Named $viewer 'Fermer')
    Assert-Source
    "Passage $pass : orientation EXIF, deux cadres sélectionnables et alignés au zoom, absence et échec distincts, copies intactes."
}
