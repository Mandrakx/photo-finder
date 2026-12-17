function Assert-PersonalText($details, [string]$expected) {
    $field = Find-Control $details $elementType::AutomationIdProperty 'personal-text-input'
    $pattern = Get-Pattern $field ([Windows.Automation.ValuePattern]::Pattern)
    if ($pattern.Current.Value -cne $expected) {
        throw "Texte personnel inattendu pour balise.jpg. Valeur attendue : « $expected »."
    }
}

function Save-PersonalText($details, [string]$text) {
    $field = Find-Control $details $elementType::AutomationIdProperty 'personal-text-input'
    Set-Field $field $text
    Click-Control (Named $details 'Enregistrer le texte')
}

function Check-PersonalText([int]$pass) {
    $none = 'Aucune photo ne correspond à la recherche.'
    $one = '1 photo trouvée.'
    $initial = 'Promenade sur le sable'
    $revised = 'Balade près du phare'
    $tag = 'Retirer le tag personnel Rivière'

    Submit-Search 'ete' '' '2 photos trouvées.'
    $null = Named (Named $app 'Photos') 'grille-ete-temoin.png'
    if ($pass -eq 1) {
        Submit-Search 'ete sable' '' $none
        Submit-Search '' 'Été' $one
        $details = Get-BaliseDetails
        Assert-PersonalText $details ''
        $null = Named $details $tag
        Save-PersonalText $details $initial
        $null = Named $app 'Texte personnel enregistré.'
        Assert-Source

        # Switch counts so the UI wait cannot observe the preceding result.
        Submit-Search 'ete' '' '2 photos trouvées.'
        Submit-Search 'ete sable' '' $one
        $details = Get-BaliseDetails
        Assert-PersonalText $details $initial
        $null = Named $details $tag
        Save-PersonalText $details $revised
        # Editing the only match must empty the active search without resubmitting.
        $null = Named $app $none
        Assert-Source
    }

    Submit-Search 'ete phare' '' $one
    $details = Get-BaliseDetails
    Assert-PersonalText $details $revised
    $null = Named $details 'Appareil'
    if ($pass -eq 1) { $null = Named $details $tag }
    else { Assert-NoTagControl $details $tag }
    Submit-Search 'sable' '' $none
    Submit-Search $revised '' $one
    $null = Named (Named $app 'Photos') 'balise.jpg'
    Assert-Source
    Write-Output "Passage $pass : texte personnel modifié retrouvé sur balise.jpg, mot-clé Été conservé et ancien terme sable absent."
}
