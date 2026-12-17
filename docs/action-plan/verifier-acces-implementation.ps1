#Requires -Version 7.0
param([Parameter(Mandatory, ValueFromRemainingArguments)]
    [ValidateSet('docs/action-plan','src','src-tauri/src','crates','worker','qa','target/priorites')]
    [string[]]$Dossiers)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
foreach ($relative in $Dossiers) {
    $dir = $root
    foreach ($segment in $relative.Split('/')) {
        $dir = Join-Path $dir $segment
        $entry = Get-Item -LiteralPath $dir
        if (!$entry.PSIsContainer -or ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw "Dossier de développement indirect refusé : $dir"
        }
    }
    $probe = Join-Path $dir ('.acces-' + [guid]::NewGuid().ToString('N'))
    $file = [IO.FileStream]::new($probe,'CreateNew','Write','None',1,[IO.FileOptions]::DeleteOnClose)
    try { $file.WriteByte(1) } finally { $file.Dispose() }
}
foreach ($name in 'todo-priorites.md','implementation-plan.md','agent-coordination.md','passation.md') {
    $file = Get-Item -LiteralPath (Join-Path $PSScriptRoot $name)
    if ($file.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Fichier indirect refusé : $name" }
    [IO.File]::Open($file.FullName,'Open','Write','ReadWrite').Dispose()
}
Write-Output 'Écritures de développement vérifiées. Les opérations Git restent soumises aux autorisations Codex.'
