# Native inputs are restricted to the foreground window of the isolated application.
Add-Type -AssemblyName System.Windows.Forms
$viewerFixtures = @{
    'vision-horizon.jpg' = @{ Camera='Azur 17'; Word='Prairie'; Pixels='landscape' }
    'vision-portrait.jpg' = @{ Camera='Prisme 42'; Word='Vitrail'; Pixels='portrait' }
}

function Send-ViewerKey([string]$key) {
    if ([GalleryWindows]::GetForegroundWindow() -ne $app.Current.NativeWindowHandle) {
        throw 'Clavier hors de la fenêtre de recette.'
    }
    [Windows.Forms.SendKeys]::SendWait($key)
}

function Check-ViewerPixels($image, [string]$kind, [double]$tileHeight, [bool]$checkFineDetail) {
    $frame = Get-GalleryFrame
    $rect = $image.Current.BoundingRectangle
    if ($rect.IsEmpty -or $rect.Height -le $tileHeight -or
        $rect.Left -lt $frame.Bounds.Left -or $rect.Top -lt $frame.Bounds.Top -or
        $rect.Right -gt $frame.Bounds.Right -or $rect.Bottom -gt $frame.Bounds.Bottom) {
        throw "Aperçu non agrandi ou hors fenêtre (image $($rect.Width) × $($rect.Height), tuile $tileHeight px)."
    }
    $x = [int]($rect.Left - $frame.Bounds.Left)
    $y = [int]($rect.Top - $frame.Bounds.Top)
    $errorMessage = [GalleryPixels]::Check($frame.Pixels, $frame.Stride, $x, $y,
        [int]$rect.Width, [int]$rect.Height, $kind)
    if ($errorMessage) { throw "Aperçu $kind : $errorMessage." }
    if ($checkFineDetail -and $kind -eq 'landscape') {
        # The central band of vision-horizon.jpg has alternating single-pixel columns.
        # A 320 px thumbnail averages each pair to gray even when zoomed on display.
        $scan = $y + [int]($rect.Height * 0.30)
        $offset = $scan * $frame.Stride + $x * 4
        $values = for ($column = [int]($rect.Width * 0.30); $column -lt $rect.Width * 0.70; $column++) {
            $frame.Pixels[$offset + $column * 4]
        }
        $contrast = $values | Measure-Object -Minimum -Maximum
        if ($contrast.Maximum - $contrast.Minimum -lt 90) {
            throw "Mire fine non résolue (niveaux $($contrast.Minimum) à $($contrast.Maximum))."
        }
    }
}

function Check-ViewerPhoto([string]$name, [double]$tileHeight, [switch]$FineDetail) {
    try {
        $dialog = Find-Control $app $elementType::ClassNameProperty 'photo-viewer' 5
    } catch {
        $controls = $app.FindAll($scope, [Windows.Automation.Condition]::TrueCondition) |
            Where-Object { !$_.Current.IsOffscreen } | ForEach-Object { "$($_.Current.Name) [$($_.Current.ClassName)]" }
        throw "Visionneuse introuvable. Contrôles visibles : $($controls -join ', ')."
    }
    $fixture = $viewerFixtures[$name]
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        try {
            $title = Find-Control $dialog $elementType::AutomationIdProperty 'viewer-title' 1
            $image = Find-Control $dialog $elementType::ControlTypeProperty ([Windows.Automation.ControlType]::Image) 1
            if ($title.Current.Name -cne $name -or $image.Current.Name -cne $name) {
                throw "Titre ou image en attente pour $name."
            }
            Check-ViewerPixels $image $fixture.Pixels $tileHeight $FineDetail.IsPresent
            return
        } catch {
            if ($timer.Elapsed.TotalSeconds -ge 10) { throw }
            Start-Sleep -Milliseconds 100
        }
    } while ($true)
}

function Check-ViewerMetadata([string]$name) {
    $panel = Find-Control $app $elementType::AutomationIdProperty 'viewer-metadata'
    $fixture = $viewerFixtures[$name]
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        $values = @($panel.FindAll($scope, [Windows.Automation.Condition]::TrueCondition) |
            ForEach-Object { $_.Current.Name.Trim() })
        if (($fixture.Camera -cin $values -or "$($fixture.Camera) (Extraite)" -cin $values) -and
            ($fixture.Word -cin $values -or "$($fixture.Word) (Extraite)" -cin $values)) { return }
        Start-Sleep -Milliseconds 100
    } while ($timer.Elapsed.TotalSeconds -lt 10)
    throw "Métadonnées inattendues pour $name ($($values -join ', '))."
}

function Check-SelectedDetails([string]$name) {
    $details = Find-Control $app $elementType::AutomationIdProperty 'photo-details'
    $null = Named $details $name
    $null = Named $details $viewerFixtures[$name].Camera
    $null = Named $details "Filtrer par le mot-clé exact $($viewerFixtures[$name].Word)"
}

function Check-ResultFocus([string]$name) {
    $null = Named $app '2 photos trouvées.'
    # UIA reports OS focus only while this process owns the foreground. React must
    # restore the tile itself; never focus a grid control from this assertion.
    [void][GalleryWindows]::SetForegroundWindow($app.Current.NativeWindowHandle)
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        $focused = $elementType::FocusedElement
        if ($focused.Current.Name -ceq $name -and
            $focused.Current.ControlType -eq [Windows.Automation.ControlType]::Button) {
            $ancestor = $focused
            while ($ancestor) {
                if ($ancestor.Current.ClassName -eq 'photo-grid' -and $ancestor.Current.Name -ceq 'Photos') { return }
                $ancestor = [Windows.Automation.TreeWalker]::RawViewWalker.GetParent($ancestor)
            }
        }
        Start-Sleep -Milliseconds 50
    } while ($timer.Elapsed.TotalSeconds -lt 3)
    throw "Focus attendu sur la tuile $name, observé sur $($focused.Current.Name) [$($focused.Current.ClassName), $($focused.Current.ControlType.ProgrammaticName)]."
}

function Check-FilteredViewer {
    Submit-Search 'vision' '' '2 photos trouvées.'
    $grid = Named $app 'Photos'
    $buttons = [Windows.Automation.PropertyCondition]::new($elementType::ControlTypeProperty, [Windows.Automation.ControlType]::Button)
    foreach ($name in $viewerFixtures.Keys) { $null = Named $grid $name }
    $tiles = @($grid.FindAll($scope, $buttons))
    $names = @($tiles | ForEach-Object { $_.Current.Name })
    if ($tiles.Count -ne 2 -or (Compare-Object @($viewerFixtures.Keys) $names)) {
        throw "Résultats de la recette vision inattendus ($($names -join ', '))."
    }
    $tileHeight = $tiles[0].Current.BoundingRectangle.Height
    (Get-Pattern $tiles[0] ([Windows.Automation.TogglePattern]::Pattern)).Toggle()
    Check-SelectedDetails $names[0]
    $open = Named $app 'Ouvrir la visionneuse'
    $open.SetFocus()
    [void][GalleryWindows]::SetForegroundWindow($app.Current.NativeWindowHandle)
    Click-Control $open

    Check-ViewerPhoto $names[0] $tileHeight -FineDetail
    $metadataButton = Named $app 'Métadonnées'
    $expand = $null
    if ($metadataButton.TryGetCurrentPattern([Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$expand)) {
        $expand.Expand()
    } else {
        $metadataButton.SetFocus()
        Send-ViewerKey '{ENTER}'
    }
    Check-ViewerMetadata $names[0]
    Click-Control (Named $app 'Suivante')
    Check-ViewerPhoto $names[1] $tileHeight
    Check-ViewerMetadata $names[1]
    Click-Control (Named $app 'Précédente')
    Check-ViewerPhoto $names[0] $tileHeight
    Check-ViewerMetadata $names[0]
    Send-ViewerKey '{ESC}'
    Check-ResultFocus $names[0]
    Check-SelectedDetails $names[0]
    Send-ViewerKey 'o'
    Check-ViewerPhoto $names[0] $tileHeight
    Send-ViewerKey '{RIGHT}'
    Check-ViewerPhoto $names[1] $tileHeight -FineDetail
    Click-Control (Named $app 'Fermer')
    Check-ResultFocus $names[1]
    Check-SelectedDetails $names[1]
    Assert-Source
    Write-Output 'Visionneuse native : aperçu agrandi, mire fine, métadonnées des deux photos, clic, clavier, navigation, focus et intégrité vérifiés.'
}
