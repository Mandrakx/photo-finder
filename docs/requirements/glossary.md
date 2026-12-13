# Glossaire

| Terme | Sens dans Photo Finder |
|---|---|
| Source | Dossier local ou partage réseau en lecture seule, y compris ses sous-dossiers. |
| Original | Fichier photographique dans une source, quelle que soit sa présence au catalogue. |
| Emplacement | Chemin d’une occurrence physique. Deux emplacements peuvent désigner le même contenu. |
| Catalogue | Base SQLite locale qui conserve références, métadonnées, corrections et état des travaux. |
| Empreinte de contenu | Résultat BLAKE3 des octets utilisé pour détecter les doublons exacts. |
| Vecteur ou embedding | Représentation numérique produite par une version de modèle pour comparer des textes, images ou visages. |
| HNSW | Graphe de recherche approximative des plus proches voisins dans un index vectoriel. |
| FTS5 | Extension SQLite de recherche plein texte. |
| WAL | Journal SQLite qui permet la lecture pendant une écriture. |
| NAS, SMB, UNC | Stockage réseau, protocole de partage et notation Windows d’un chemin réseau. |
| EXIF, IPTC, XMP | Formats de métadonnées lus dans les photos. Un export XMP se fait hors des sources. |
| Géocodage inversé | Passage de coordonnées à des informations de lieu. Une localité proche ne prouve pas l’appartenance à une commune. |
| Suggestion | Résultat automatique identifiable, distinct d’une correction humaine prioritaire. |
| ADR | Document qui conserve une décision d’architecture, son contexte et ses conséquences. |

[Retour aux exigences](README.md)
