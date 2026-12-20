//! Point de reprise : le dernier lot validé survit à l’arrêt, la reprise ne le rejoue pas.
//! Écrit uniquement dans le dossier applicatif fourni, jamais dans les sources.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const FILE_NAME: &str = "indexing-resume.json";

#[derive(Serialize, Deserialize)]
struct Stored {
    job_id: String,
    /// Nombre de lots validés : les lots `0..validated` ne sont pas rejoués.
    validated: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    layout: Option<BatchLayout>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
struct BatchLayout {
    total_items: usize,
    batch_size: usize,
}

impl BatchLayout {
    fn new(total_items: usize, batch_size: usize) -> Self {
        Self {
            total_items,
            batch_size: batch_size.max(1),
        }
    }

    fn batch_count(self) -> usize {
        self.total_items.div_ceil(self.batch_size)
    }
}

#[derive(Debug)]
/// Point de reprise d’un seul travail dans le répertoire applicatif fourni.
///
/// L’identifiant est stocké dans le point de reprise, mais le nom du fichier
/// est fixe. Utiliser un sous-répertoire distinct par travail si plusieurs
/// travaux doivent rester reprenables. L’appelant sérialise les traitements
/// et écritures dans chaque répertoire. La boucle par lots conserve le total
/// et la taille de lot au premier point publié. L’appelant conserve le plan
/// ordonné des éléments entre deux ouvertures.
pub struct ResumePoint {
    path: PathBuf,
    job_id: String,
    validated: usize,
    layout: Option<BatchLayout>,
}

impl ResumePoint {
    /// Charge le point de reprise publié. Un fichier temporaire laissé par un
    /// arrêt avant le renommage ne valide aucun lot supplémentaire.
    /// Absent, illisible ou d’une autre tâche : départ à zéro.
    /// Utiliser `try_open` pour suspendre un travail si son point est illisible.
    pub fn open(app_dir: &Path, job_id: &str) -> Self {
        Self::try_open(app_dir, job_id)
            .unwrap_or_else(|_| Self::new(app_dir.join(FILE_NAME), job_id, 0, None))
    }

    /// Charge le point publié avant une reprise explicite.
    ///
    /// Un point absent ou appartenant à un autre travail donne un départ à
    /// zéro. Une erreur de lecture ou un JSON invalide bloque la reprise pour
    /// éviter de rejouer des lots déjà validés.
    pub fn try_open(app_dir: &Path, job_id: &str) -> io::Result<Self> {
        let path = app_dir.join(FILE_NAME);
        let (validated, layout) = match fs::read(&path) {
            Ok(bytes) => {
                let stored: Stored = serde_json::from_slice(&bytes)
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
                if stored.job_id == job_id {
                    if let Some(layout) = stored.layout {
                        if layout.batch_size == 0 || stored.validated > layout.batch_count() {
                            return Err(io::Error::new(
                                io::ErrorKind::InvalidData,
                                "Découpage invalide dans le point de reprise.",
                            ));
                        }
                    }
                    (stored.validated, stored.layout)
                } else {
                    (0, None)
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => (0, None),
            Err(error) => return Err(error),
        };
        Ok(Self::new(path, job_id, validated, layout))
    }

    fn new(path: PathBuf, job_id: &str, validated: usize, layout: Option<BatchLayout>) -> Self {
        Self {
            path,
            job_id: job_id.to_owned(),
            validated,
            layout,
        }
    }

    /// Index du premier lot à traiter.
    pub fn next_batch(&self) -> usize {
        self.validated
    }

    /// Nombre d'éléments couverts par le point de reprise pour le plan du travail.
    ///
    /// Utile pour reconstruire le suivi après réouverture, y compris si le
    /// dernier lot est partiel. Le résultat couvre tous les éléments des lots
    /// validés ; ce total ne représente pas le nombre de réussites. Pour
    /// reconstruire le suivi, l'appelant compte les résultats individuels des
    /// éléments du préfixe validé du plan. Le catalogue peut déjà contenir les
    /// résultats du lot suivant si l'enregistrement de son point a échoué.
    /// Le total et la taille de lot doivent provenir du même plan qu'à l'origine.
    /// Les points anciens sans découpage restent bornés par le nombre de lots.
    pub fn validated_items(&self, total_items: usize, batch_size: usize) -> io::Result<usize> {
        self.validated_offset(BatchLayout::new(total_items, batch_size))
    }

    fn validated_offset(&self, layout: BatchLayout) -> io::Result<usize> {
        if self.layout.is_some_and(|stored| stored != layout) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Le découpage du plan diffère du point de reprise.",
            ));
        }
        if self.validated > layout.batch_count() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Le point de reprise dépasse le nombre de lots.",
            ));
        }
        Ok(self
            .validated
            .saturating_mul(layout.batch_size)
            .min(layout.total_items))
    }

    /// Valide le prochain lot après publication de ses résultats.
    ///
    /// Une validation répétée laisse le point intact. Un saut est refusé pour
    /// que tous les lots précédant le point de reprise aient été validés.
    pub fn commit(&mut self, batch: usize) -> io::Result<()> {
        self.commit_with_layout(batch, self.layout)
    }

    fn commit_with_layout(&mut self, batch: usize, layout: Option<BatchLayout>) -> io::Result<()> {
        if batch < self.validated {
            return Ok(());
        }
        let validated = batch
            .checked_add(1)
            .filter(|_| {
                batch == self.validated && layout.is_none_or(|layout| batch < layout.batch_count())
            })
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Lot hors séquence."))?;
        let stored = Stored {
            job_id: self.job_id.clone(),
            validated,
            layout,
        };
        let tmp = self.path.with_extension("json.tmp");
        {
            let file = File::create(&tmp)?;
            serde_json::to_writer(&file, &stored).map_err(io::Error::other)?;
            file.sync_all()?;
        }
        fs::rename(&tmp, &self.path)?;
        self.validated = stored.validated;
        self.layout = stored.layout;
        Ok(())
    }

    /// Ne rend que les lots non validés, avec leur index.
    pub fn pending<T>(
        &self,
        batches: impl IntoIterator<Item = T>,
    ) -> impl Iterator<Item = (usize, T)> {
        batches.into_iter().enumerate().skip(self.validated)
    }

    /// Traite les lots en attente et rend le nombre validé pendant cet appel.
    ///
    /// Consulte `stop` avant chaque lot, entre deux points de reprise. Si
    /// l'état du travail ne peut pas être lu, propage l'erreur avant de lancer
    /// le lot. Un arrêt demandé en cours de traitement laisse le lot se terminer.
    /// Un lot publié dont le point n'a pas été enregistré peut être retenté :
    /// `process` doit publier ses résultats de façon idempotente.
    pub fn process_batches<T>(
        &mut self,
        items: &[T],
        batch_size: usize,
        stop: impl FnMut() -> io::Result<bool>,
        process: impl FnMut(&[T]) -> io::Result<()>,
    ) -> io::Result<usize> {
        self.process_batches_with_progress(items, batch_size, stop, process, |_| Ok(()))
    }

    /// Variante avec notification après enregistrement du point de reprise.
    ///
    /// `on_validated` reçoit le nombre total de lots validés pour ce travail,
    /// y compris ceux validés avant cet appel. Il n'est appelé ni pour les
    /// lots sautés ni pour un lot dont la validation échoue. Si la notification
    /// échoue, l'erreur stoppe la boucle mais le point déjà enregistré reste
    /// acquis. L'appelant peut relire `next_batch` ou `validated_items` pour
    /// rattraper le suivi, même si aucun lot ne reste à traiter.
    /// Le nombre renvoyé compte les lots traités pendant cet appel. Pour
    /// distinguer une pause avant le premier lot d'un travail terminé,
    /// comparer `validated_items` au total du plan. Un plan vide est déjà
    /// terminé : il ne consulte pas `stop` et ne produit aucun rappel. Une
    /// pause avant le premier lot ne crée aucun point de reprise ; l'appelant
    /// doit persister séparément l'état du travail et publier son instantané.
    pub fn process_batches_with_progress<T>(
        &mut self,
        items: &[T],
        batch_size: usize,
        mut stop: impl FnMut() -> io::Result<bool>,
        mut process: impl FnMut(&[T]) -> io::Result<()>,
        mut on_validated: impl FnMut(usize) -> io::Result<()>,
    ) -> io::Result<usize> {
        let layout = BatchLayout::new(items.len(), batch_size);
        let offset = self.validated_offset(layout)?;
        let batches = items[offset..].chunks(layout.batch_size);
        let first = self.next_batch();

        let mut processed = 0;
        for (index, batch) in (first..).zip(batches) {
            if stop()? {
                break;
            }
            process(batch)?;
            self.commit_with_layout(index, Some(layout))?;
            on_validated(self.next_batch())?;
            processed += 1;
        }
        Ok(processed)
    }
}

/// Traite `items` par lots de `batch_size`, en reprenant après le dernier lot validé.
/// `stop` est consulté avant chaque lot (arrêt/pause coopératif) ; le lot en cours va à son terme.
/// Le point de reprise est enregistré après chaque lot traité sans erreur.
/// Si la publication du lot réussit mais que son point de reprise ne peut pas
/// être enregistré, le lot reste à traiter. La publication doit donc être idempotente.
/// Il en va de même après un arrêt entre la publication et le renommage du
/// point de reprise. Ce fichier et les résultats du lot sont validés séparément.
/// Refuse un découpage modifié ou un point au-delà du nombre de lots.
/// Rend le nombre de lots traités pendant cet appel.
pub fn process_in_batches<T>(
    items: &[T],
    batch_size: usize,
    point: &mut ResumePoint,
    stop: impl Fn() -> bool,
    process: impl FnMut(&[T]) -> io::Result<()>,
) -> io::Result<usize> {
    point.process_batches(items, batch_size, || Ok(stop()), process)
}
