# Post-mortem du lancement des priorités du 16 décembre 2026

**Incident résolu pour le passage de la mission à Codex.** Sous Windows, le lanceur a transmis toute la mission multiligne comme un seul argument à Edgee. Le relais vers `codex.cmd` a rejeté cet argument avant le démarrage de la session. Le script transmet désormais le texte en UTF-8 par l’entrée standard. [Lanceur PowerShell](lancer-priorites.ps1)

## Impact et détection

L’exécution de `.\docs\action-plan\lancer-priorites.ps1` a échoué en 1,45 seconde avec le code de sortie 1. La session prévue pour 90 minutes et les trois travaux parallèles n’ont pas démarré. Aucun traitement n’a accédé aux photos originales.

Le premier message identifie la défaillance du lancement.

```text
Error: batch file arguments are invalid
```

La ligne 40 de la version initiale levait ensuite une exception PowerShell en réponse au code de sortie. L’affichage dégradé de « renvoyé » dans cette exception a compliqué la lecture. Le défaut se reproduit avec deux lignes en ASCII, ce qui écarte les accents comme déclencheur.

## Cause et lacune des contrôles initiaux

La commande initiale `& $edgee.Source @options $mission` plaçait les retours à la ligne du texte dans la liste des arguments. Sur ce poste, la chaîne de lancement Windows via Edgee et le relais batch de Codex refuse cette forme. Un seul saut de ligne suffit à reproduire le problème, même en demandant uniquement l’aide du CLI.

Les contrôles initiaux validaient séparément les options avec `--help` et le contenu de la mission avec `-Apercu`. Le mode aperçu quitte le script avant l’appel à Edgee. Aucun de ces contrôles n’avait fait franchir au texte multiligne la frontière entre PowerShell et le relais Windows.

## Correctif et preuves

Le lanceur ajoute `-` à la fin des options de `codex exec` pour lui demander de lire la mission sur l’entrée standard. PowerShell écrit le texte dans le tube avec un encodage UTF-8 sans marque d’ordre des octets.

```powershell
# Le dernier élément de $options est le tiret « - ».
$OutputEncoding = [System.Text.UTF8Encoding]::new($false)
$mission | & $edgee.Source @options
```

| Vérification | Résultat observé |
|---|---|
| Argument contenant un saut de ligne, avec `--help` | Code 1 et erreur batch reproduite |
| Même texte sur l’entrée standard, avec `--help -` | Code 0 et aide de Codex affichée |
| Appel éphémère rapporté lors du correctif, avec deux lignes accentuées | Codex 0.178.0 via Edgee, GPT-6.2 Astra en effort medium, réponse `VÉRIFIÉ` et code 0 |

L’appel éphémère confirme la transmission du texte au modèle. La durée de 90 minutes, la délégation et les accès aux worktrees restent à vérifier lors de la première [session complète](todo-priorites.md).

## Test de régression sans lancer de mission

Sous PowerShell 7 avec Edgee et le relais Windows installés, exécuter les deux variantes. La première reproduit volontairement l’incident. La seconde doit afficher l’aide.

```powershell
$texte = "ligne 1`nligne 2"
edgee launch codex exec --help $texte
$codeArgument = $LASTEXITCODE
$texte | edgee launch codex exec --help -
$codeEntree = $LASTEXITCODE
"Argument = $codeArgument, entrée standard = $codeEntree"
```

Sur le poste de diagnostic, les codes obtenus sont respectivement 1 et 0. Si une mise à jour accepte aussi la première variante, le critère à conserver est le succès de la seconde.

## Prévention

- [ ] **A0** — Après chaque changement du lanceur, vérifier que les options se terminent par `-` et qu’une mission multiligne arrive intacte sur l’entrée standard. Tester aussi le passage d’un code de sortie non nul à PowerShell.
- [ ] **A0** — Après une mise à jour d’Edgee ou de Codex, faire un essai éphémère avec un texte accentué avant de lancer une session longue. Consigner le modèle, l’effort, la réponse attendue et le code de sortie.
- [ ] **A0** — Lors de la première session complète, relever le démarrage des agents et le premier résultat enregistré dans le [registre de coordination](agent-coordination.md).
