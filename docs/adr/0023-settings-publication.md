# ADR-0023 — Publication des réglages locaux

**Statut** Accepté dans UI-010, en attente de revue d'intégration.

[ARCH-010](../architecture/local-storage.md) place les réglages versionnés dans le dossier applicatif `config`. Le contrat SEC interdit de remplacer une entrée quand son identité peut changer entre le contrôle et le renommage.

Le premier document publié est `settings.json`. Chaque mise à jour publie un document complet sous un nom de révision croissante. Rust écrit et synchronise un temporaire créé exclusivement, puis le renomme sous le handle du dossier validé, sans écrasement. Une collision échoue et préserve le document déjà publié. Le lecteur retient la révision la plus élevée. Si celle-ci est illisible ou inconnue, il signale un refus et préserve les fichiers. Les temporaires ne sont jamais interprétés comme des réglages.

Le catalogue reste propriétaire des sources inscrites. Les chemins enregistrés ici désignent uniquement les dossiers candidats de l'interface et restent privés au moteur Rust. La présence d'un catalogue bloque l'écriture jusqu'au raccordement de son registre de sources. Les révisions contiennent encore les chemins retirés dans les versions précédentes. La rétention et une éventuelle purge par handle restent à définir avant distribution.

[Contrat fichiers](../requirements/12-interfaces/filesystem-access-contract.md) · [Microsoft, renommage relatif](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntifs/ns-ntifs-_file_rename_information)
