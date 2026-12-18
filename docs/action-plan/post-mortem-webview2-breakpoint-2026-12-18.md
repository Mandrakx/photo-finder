# PM — Erreur de processus WebView2 (0x80000003), 18 décembre 2026

## Résumé

L’utilisateur a observé une boîte de dialogue Windows « msedgewebview2.exe - Application Error » : « The exception Breakpoint A breakpoint has been reached. (0x80000003) », à l’adresse `0x00007FF9EC24CCAF`. L’action proposée par Windows est de terminer le processus.

**État : cause racine non établie.** Cette seule boîte de dialogue ne permet pas de savoir si le breakpoint provient d’une assertion du runtime WebView2, d’un module chargé dans le processus, du pilote graphique ou d’un état local du profil WebView2. L’adresse est une adresse d’exécution, pas un identifiant de module ou de symbole. Il serait prématuré d’accuser une régression Photo Finder ou d’affirmer que réinstaller WebView2 corrigera le problème.

**Mise à jour : deuxième occurrence signalée le 18 décembre.** La lecture locale du journal Application Windows des trois derniers jours n’a renvoyé aucun événement correspondant dans l’environnement de diagnostic disponible. Le journal applicatif actuel n’existait pas encore. Le module [`diagnostics.rs`](../../src-tauri/src/diagnostics.rs) écrit désormais des jalons de lancement, premier chargement et sortie dans `%LOCALAPPDATA%\io.github.mandrakx.photofinder\logs\photo-finder.log`, journal partagé avec les erreurs d’analyse. L’outil [`Collect-WebView2Crash.ps1`](../../src-tauri/diagnostics/Collect-WebView2Crash.ps1) collecte les événements WER/Application Error pertinents et la version du runtime, dans un fichier local.

## Contexte vérifié dans le dépôt

- Photo Finder démarre une fenêtre Tauri 2 et embarque son interface locale dans WebView2. Le démarrage Windows documenté est dans [`src-tauri/README.md`](../../src-tauri/README.md).
- `src-tauri/src/main.rs` construit le `tauri::Builder` et appelle `.run(...)`. Il n’y a actuellement pas de journal applicatif du résultat/échec de démarrage avant cette boucle.
- Le dépôt exige la présence du runtime Microsoft Edge WebView2, mais ne documente pas de collecte des versions runtime/loader, d’événements Application Error/WER ou de dump en cas de crash.
- Les essais WebView2 passent sur l’environnement qualifié; cela ne reproduit pas l’incident observé sur le poste concerné.

## Analyse de la cause

`0x80000003` correspond à une exception breakpoint Windows. Dans `msedgewebview2.exe`, elle peut être déclenchée volontairement par un composant qui signale un état fatal, mais le code d’exception seul n’indique pas lequel. Le titre mentionne le processus du runtime, pas nécessairement le processus parent Photo Finder. L’adresse absolue ne peut être interprétée sans le nom/version du module chargé et une pile d’appels (ou un dump correspondant).

### Causes à départager

1. **Runtime WebView2 défectueux ou régression de version** — à confirmer par la version du runtime et la présence du même plantage dans un autre hôte WebView2.
2. **Crash déclenché par le contenu ou l’intégration de l’application** — à confirmer si l’événement suit Photo Finder et une action précise, avec un dump indiquant une pile pertinente.
3. **Profil WebView2 local endommagé** — plausible si le crash disparaît avec un profil neuf et réapparaît avec le profil existant. Ne pas supprimer le profil actuel avant d’en avoir préservé les éléments utiles au diagnostic.
4. **Chemin graphique/pilote ou module injecté** — à examiner seulement si le dump ou la comparaison avec un hôte minimal l’indique.

## Collecte minimale pour établir la cause

Sur le poste affecté, avant de réinitialiser ou réinstaller quoi que ce soit :

1. Noter l’heure locale du crash, l’action juste avant, si la fenêtre Photo Finder était ouverte, et si le message réapparaît après un simple redémarrage.
2. Dans l’Observateur d’événements → Journaux Windows → Application, exporter l’événement correspondant (Application Error / Windows Error Reporting), avec nom et version du module défaillant, code d’exception, chemin de l’application et horodatage. Écarter ou masquer les chemins et données personnels avant partage.
3. Relever les versions de Photo Finder, Windows et du runtime WebView2 (`edge://version` dans Edge ne suffit pas à lui seul si le runtime utilisé est différent; relever la version du runtime installée / du processus concerné).
4. Si l’événement ne donne pas une pile exploitable, capturer un dump local du processus au prochain crash, puis identifier le module contenant l’adresse. Le dump peut contenir des données de session : le conserver localement et ne partager qu’après vérification/expurgation.
5. Comparer, sans toucher aux originaux photo, le démarrage de Photo Finder avec un profil WebView2 neuf créé sous le profil applicatif, puis un hôte WebView2 minimal. Consigner le résultat et revenir au profil original sans le supprimer.

## Correctif proposé

**Correctif immédiat orienté diagnostic (prioritaire)** : ajouter à l’initialisation Tauri un journal local, expurgé, des versions Photo Finder / Tauri / loader et runtime WebView2 lorsque disponibles, ainsi que l’échec de démarrage et le chemin de profil applicatif utilisé. Ajouter une procédure de collecte de l’événement Windows et du dump à la documentation d’assistance. Ne pas journaliser le contenu affiché, les chemins de photos, ni les arguments sensibles.

**Correction conditionnelle après preuve** :

- si un hôte minimal échoue avec la même version/module, réparer ou mettre à jour le runtime WebView2 Evergreen par le mécanisme Microsoft pris en charge, puis rejouer le scénario;
- si seul le profil existant échoue, permettre de renommer le profil WebView2 applicatif pour diagnostic et de démarrer un profil neuf, en conservant l’ancien jusqu’à validation de la récupération;
- si la pile désigne un appel ou un module Photo Finder, corriger ce point précis et ajouter une recette de démarrage/reproduction avec profil synthétique;
- si la pile désigne le rendu graphique, qualifier le contournement WebView2 approprié sur le matériel concerné avant de l’activer.

Ne pas ajouter d’options de sécurité, de confinement ou de campagne de cas adverses. Les essais doivent employer des données synthétiques ou copies isolées; aucun essai ne doit écrire dans les dossiers sources photo.

## Critères de clôture

- [ ] Module et version à l’adresse de crash identifiés à partir de l’événement ou du dump.
- [ ] Cause reproduite ou écartée par comparaison avec un hôte WebView2 minimal et un profil neuf.
- [ ] Correctif relié à la preuve, sans suppression destructive du profil avant sauvegarde/diagnostic.
- [ ] Démarrage et scénario concerné rejoués après correctif; vérifier aussi le redémarrage.
- [ ] Confirmer que les dossiers photo sources restent strictement en lecture seule.

## Limites

Ce PM analyse uniquement le texte de la boîte de dialogue et le dépôt au 18 décembre 2026. Aucun journal d’événement, dump, rapport WER, version de runtime ni scénario de reproduction n’a été fourni; la cause reste donc une hypothèse à diagnostiquer, pas un constat.

## DIAG-004 · Capture native

Au prochain lancement du binaire instrumenté, chercher WEBVIEW_MONITOR_READY dans %LOCALAPPDATA%\io.github.mandrakx.photofinder\logs\photo-finder.log. Le PID indiqué est celui du navigateur WebView2 de cette fenêtre. WEBVIEW_PROCESS_FAILED enregistre le type de défaillance, la raison et le code de sortie fournis par WebView2. Ce PID peut différer de celui du processus enfant fautif. Corréler l’heure avec le rapport Windows local. Un échec avant la création de la WebView peut précéder l’inscription de ce gestionnaire. Les deux incidents antérieurs restent sans pile attribuable.
