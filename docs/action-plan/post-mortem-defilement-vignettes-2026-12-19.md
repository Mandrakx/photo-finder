# Post-mortem PM-VIGNETTES — Les photos disparaissent au défilement

19 décembre 2026 · Base `06aced6` · Diagnostic partiellement reproduit · Correctif à réaliser

[Suivre le plan de correction et ses tests de sortie](plan-action-defilement-vignettes.md)

## Ce que voit l’utilisateur

En parcourant la grille, des vignettes disparaissent puis reviennent. Cela gêne le repérage visuel, surtout quand on revient chercher une photo. La fréquence, la durée et les conditions du signalement ne sont pas connues.

**Le JPEG est conservé sur disque. La grille oublie son URL dès que la tuile est démontée.** Sur un retour au premier écran, notre simulation redemande 36 images déjà chargées sur 36. La priorité est de pouvoir réafficher immédiatement les images récentes. Augmenter le quota disque seul laisserait ces 36 demandes intactes.

Cette explication concerne les lignes qui sortent de la fenêtre de rendu puis y reviennent. Si une photo reste à l’écran et clignote, il faut rechercher un remontage de la grille ou une invalidation pendant le défilement. Nous n’avons pas enregistré la session de l’utilisateur.

## Parcours d’une vignette du catalogue

1. **Préparation.** Après import, [gallery.rs](../../src-tauri/src/gallery.rs) déclenche `warm_thumbnails`. Le [cache Rust](../../src-tauri/src/library/thumbnail_cache.rs) parcourt le dossier par lots de 32, saute les entrées présentes et attend 40 ms avant chaque génération manquante. Il peut s’arrêter sur erreur de cache ou si la marge de 1 Mio manque. La fin de l’import ne garantit donc pas que chaque vignette est prête.
2. **Persistance.** SQLite conserve les JPEG orientés dans `thumbnails-v1` sous le profil. La clé dépend de l’empreinte BLAKE3, du nombre d’octets, de la taille cible et de la version de rendu. Le quota initial est de 1 024 Mio de JPEG. Les moins récemment utilisés sont évincés en premier. Le [plan](implementation-plan.md#idx-009) rapporte 394 miniatures sur 394 après redémarrage lors d’une recette antérieure.
3. **Lecture.** [Library::render_snapshot](../../src-tauri/src/library.rs) renvoie un JPEG valide avant toute ouverture de l’original, même hors ligne. En cas d’absence ou de corruption, le moteur prend le verrou du décodeur puis revérifie le cache. Si nécessaire, il lit l’original disponible et produit le JPEG. Une éviction, une nouvelle clé ou un échec de stockage peuvent donc entraîner une nouvelle génération.
4. **Défilement.** La [fenêtre virtuelle](../../src/gallery-layout.ts) garde deux lignes de marge de chaque côté. La [grille](../../src/components/VirtualPhotoGrid.tsx) conserve aussi la ligne ayant le focus. Les autres lignes sortantes sont démontées. Le [chargeur](../../src/photo-image-loader.ts) révoque alors l’URL Blob, retire les demandes en attente et ignore les réponses tardives. Les lectures déjà lancées continuent à occuper un des trois créneaux jusqu’à leur terme.
5. **Retour.** Au remontage, `Thumbnail` commence avec `loaded === undefined` et rend un emplacement de chargement. Son effet relance [photo_thumbnail via Tauri](../../src/main.tsx). Même avec un JPEG en cache, il reste la consultation du catalogue, la lecture SQLite sous verrou, la vérification du JPEG, la mise à jour de son ancienneté, le transfert et la présentation de l’image dans WebView2. La durée de chaque étape reste à mesurer.

La file traite les demandes par ordre d’arrivée, sans priorité aux tuiles visibles ni partage des requêtes identiques. Une inversion rapide du sens peut donc faire attendre les nouvelles tuiles derrière des travaux devenus inutiles. Une modification de `importRevision` change aussi la clé React de toutes les vignettes montées. Ces deux facteurs sont plausibles, leur contribution au signalement reste inconnue.

## Expérience reproductible

Node 24.13.0, 1 000 identifiants synthétiques, grille de 960 × 768 px, six colonnes, aucune sélection au clavier. Chaque étape attend la fin des réponses. Le test utilise le vrai calcul de fenêtre et le vrai chargeur avec un Blob immédiat. Il simule le montage et le démontage, sans React, Tauri, disque ni décodage.

| Position verticale | Lignes montées, depuis zéro | Appels supplémentaires | Appels cumulés | Identifiants distincts |
|---:|---:|---:|---:|---:|
| 0 px | 0 à 5 | 36 | 36 | 36 |
| 192 px | 0 à 6 | 6 | 42 | 42 |
| 1 920 px | 8 à 15 | 48 | 90 | 90 |
| Retour à 0 px | 0 à 5 | 36 | 126 | 90 |

Un petit déplacement conserve les lignes communes. Au retour, aucune des 36 nouvelles demandes ne fournit d’URL synchrone. Ces chiffres comptent les appels à `read`. Ils ne mesurent ni les régénérations ni le nombre d’images effectivement peintes en retard.

<details>
<summary>Rejouer depuis la racine du dépôt sous PowerShell</summary>

```powershell
@'
import {galleryLayout,galleryWindow} from './src/gallery-layout.ts';
import {createPhotoImageLoader} from './src/photo-image-loader.ts';
import {setImmediate as tick} from 'node:timers/promises';
const layout=galleryLayout(1000,960), mounted=new Map(), seen=new Set();
let reads=0;
const load=createPhotoImageLoader(async id=>{reads++;seen.add(id);return new Blob(['x'])});
for(const top of [0,192,1920,0]){
  const {firstRow:a,pastLastRow:b}=galleryWindow(layout,top,768);
  for(const [id,leave] of mounted) if(id<a*6||id>=b*6){leave();mounted.delete(id)}
  let ready=0;
  for(let id=a*6;id<b*6;id++) if(!mounted.has(id))
    mounted.set(id,load(String(id),()=>ready++));
  const sync=ready;
  await tick();
  console.log(top,a,b,ready,sync,reads,seen.size);
}
for(const leave of mounted.values()) leave();
'@ | node --input-type=module
```

</details>

**Pourquoi les tests passaient.** Les quatre tests de `node --test tests/grid-thumbnails.test.mjs tests/gallery-layout.test.mjs` passent sur cette base. Le [test du chargeur](../../tests/grid-thumbnails.test.mjs) exige même que les URL soient révoquées au départ. Il vérifie l’abandon des réponses obsolètes, sans tester le retour sur une ligne déjà vue. La recette après redémarrage vérifie la disponibilité finale, sans mesurer le temps passé avec une case vide.

## Correctifs proposés par ordre de priorité

1. **Réutiliser les vignettes récentes dès le premier rendu.** Ajouter un cache mémoire partagé, réservé aux miniatures. Démarrer avec une limite expérimentale de 128 entrées et 32 Mio de Blobs, puis ajuster d’après la mémoire réelle de WebView2, pixels décodés compris. Exposer une lecture synchrone au rendu React. Un rappel dans un effet peut encore laisser passer une image vide. Conserver les URL utilisées, évincer les entrées inactives les plus anciennes et révoquer à l’éviction ou à la fermeture. Adapter le test de révocation et vérifier plusieurs consommateurs simultanés.
2. **Éviter les images périmées.** Associer l’entrée à la révision du contenu et du rendu. Dans [FolderTree](../../src/components/FolderTree.tsx), `thumbnailRef` vaut l’identifiant photo. Il ne suffit pas à prouver que le contenu est inchangé. À défaut de révision fine, invalider à la réindexation et ignorer les réponses de l’ancienne génération. Coordonner toute évolution du contrat avec A0.
3. **Donner la priorité à l’écran courant.** Partager une lecture en cours par clé, servir d’abord les lignes visibles puis anticiper dans le sens du mouvement. Réordonner la file au changement de direction. Conserver initialement les trois créneaux et la virtualisation. Mesurer avant d’augmenter la marge ou la concurrence.
4. **Traiter les coûts résiduels mesurés.** Si SQLite domine encore à chaud, mesurer séparément l’attente du verrou et les écritures `touched` avant d’envisager leur regroupement. Si les tuiles restent montées, tracer les changements de clé, les rafraîchissements de liste et les temps de rendu React avant de modifier le cache.

## Recette de sortie proposée

Sur le même poste Windows, en version de production, rejouer dix fois le trajet ci-dessus puis des inversions rapides dans Dossiers et Recherche. Séparer profil de test vide, cache disque rempli après redémarrage et session chaude. Répéter pendant un import et avec une source synthétique devenue indisponible après préchauffage.

- Compter montages, succès mémoire, appels Tauri, succès SQLite, ouvertures d’originaux et générations. Sur le retour chaud sans invalidation ni éviction, viser **0 appel Tauri supplémentaire et 0 case de chargement visible**. Sur disque chaud valide, exiger 0 ouverture d’original pour les miniatures.
- Filmer la grille et corréler l’entrée à l’écran, la disponibilité du JPEG et la première présentation des pixels. Comparer les 95ᵉ percentiles avant et après. À 60 Hz, viser une présentation en une trame pour une entrée mémoire et suivre les trames dépassant 16,7 ms.
- Vérifier que la mémoire se stabilise sur les allers-retours, que les URL évincées sont libérées, que le focus reste stable et qu’aucune ancienne image ne remplace la bonne après réindexation. Distinguer une source hors ligne sans miniature d’un retard d’affichage.

Ces objectifs restent à valider dans WebView2. Aucun changement applicatif ni accès à une photothèque réelle pendant l’analyse. Pour la recette, employer uniquement des données synthétiques ou copies isolées en lecture seule et un profil de test distinct.

Références — [REQ-IDX-008](../requirements/01-indexing/thumbnail-generation.md) · [ADR-0013](../adr/0013-thumbnail-cache.md) · [Immutabilité des originaux](../requirements/11-non-functional/original-files-immutability.md).
