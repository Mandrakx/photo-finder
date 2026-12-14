# Sélection des photos

`select_photos` consomme l’inventaire d’une source inscrite. Il ignore les extensions hors périmètre, les noms de fichiers temporaires et les chemins exclus par le moteur. Il lit au plus 4 Kio sur un handle d’original ouvert en lecture seule et vérifié par rapport à l’entrée inventoriée. Une erreur de lecture ou un en-tête incompatible produit un diagnostic par fichier, puis le parcours continue.

Les extensions JPEG, PNG, WebP, TIFF, HEIC et les familles RAW CR2, CR3, NEF, ARW, RAF et DNG sont reconnues quelle que soit leur casse. Les conteneurs TIFF des NEF, ARW et DNG requièrent encore la confirmation du décodeur. Le sondage d’en-tête sélectionne des candidats au décodage. [Formats et décodage](../../docs/requirements/01-indexing/supported-formats.md)

`fingerprint_original` calcule le BLAKE3 complet de la révision inventoriée sur un handle en lecture seule. La taille et la date de modification sont contrôlées avant et après lecture. La taille et l’empreinte permettent de retrouver les emplacements du même contenu dans le catalogue avec `files_by_fingerprint`. Chaque copie garde sa fiche et son chemin. [Doublons exacts](../../docs/requirements/01-indexing/duplicate-detection.md)
