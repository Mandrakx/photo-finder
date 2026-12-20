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
}

#[derive(Debug)]
/// Point de reprise d’un seul travail dans le répertoire applicatif fourni.
///
/// L’identifiant est stocké dans le point de reprise, mais le nom du fichier
/// est fixe. Utiliser un sous-répertoire distinct par travail si plusieurs
/// travaux doivent rester reprenables. L’appelant sérialise les traitements
/// et écritures dans chaque répertoire. Pour un même travail, l’ordre des
/// éléments et la taille des lots doivent rester stables entre deux ouvertures.
pub struct ResumePoint {
    path: PathBuf,
    job_id: String,
    validated: usize,
}

impl ResumePoint {
    /// Charge le point de reprise publié. Un fichier temporaire laissé par un
    /// arrêt avant le renommage ne valide aucun lot supplémentaire.
    /// Absent, illisible ou d’une autre tâche : départ à zéro.
    /// Utiliser `try_open` pour suspendre un travail si son point est illisible.
    pub fn open(app_dir: &Path, job_id: &str) -> Self {
        Self::try_open(app_dir, job_id)
            .unwrap_or_else(|_| Self::new(app_dir.join(FILE_NAME), job_id, 0))
    }

    /// Charge le point publié avant une reprise explicite.
    ///
    /// Un point absent ou appartenant à un autre travail donne un départ à
    /// zéro. Une erreur de lecture ou un JSON invalide bloque la reprise pour
    /// éviter de rejouer des lots déjà validés.
    pub fn try_open(app_dir: &Path, job_id: &str) -> io::Result<Self> {
        let path = app_dir.join(FILE_NAME);
        let validated = match fs::read(&path) {
            Ok(bytes) => {
                let stored: Stored = serde_json::from_slice(&bytes)
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
                if stored.job_id == job_id {
                    stored.validated
                } else {
                    0
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => 0,
            Err(error) => return Err(error),
        };
        Ok(Self::new(path, job_id, validated))
    }

    fn new(path: PathBuf, job_id: &str, validated: usize) -> Self {
        Self {
            path,
            job_id: job_id.to_owned(),
            validated,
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
    pub fn validated_items(&self, total_items: usize, batch_size: usize) -> io::Result<usize> {
        let batch_size = batch_size.max(1);
        if self.validated > total_items.div_ceil(batch_size) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Le point de reprise dépasse le nombre de lots.",
            ));
        }
        Ok(self.validated.saturating_mul(batch_size).min(total_items))
    }

    /// Valide le prochain lot après publication de ses résultats.
    ///
    /// Une validation répétée laisse le point intact. Un saut est refusé pour
    /// que tous les lots précédant le point de reprise aient été validés.
    pub fn commit(&mut self, batch: usize) -> io::Result<()> {
        if batch < self.validated {
            return Ok(());
        }
        let validated = batch
            .checked_add(1)
            .filter(|_| batch == self.validated)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Lot hors séquence."))?;
        let stored = Stored {
            job_id: self.job_id.clone(),
            validated,
        };
        let tmp = self.path.with_extension("json.tmp");
        {
            let file = File::create(&tmp)?;
            serde_json::to_writer(&file, &stored).map_err(io::Error::other)?;
            file.sync_all()?;
        }
        fs::rename(&tmp, &self.path)?;
        self.validated = stored.validated;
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
    pub fn process_batches_with_progress<T>(
        &mut self,
        items: &[T],
        batch_size: usize,
        mut stop: impl FnMut() -> io::Result<bool>,
        mut process: impl FnMut(&[T]) -> io::Result<()>,
        mut on_validated: impl FnMut(usize) -> io::Result<()>,
    ) -> io::Result<usize> {
        let offset = self.validated_items(items.len(), batch_size)?;
        let batches = items[offset..].chunks(batch_size.max(1));
        let first = self.next_batch();

        let mut processed = 0;
        for (index, batch) in (first..).zip(batches) {
            if stop()? {
                break;
            }
            process(batch)?;
            self.commit(index)?;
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
/// Refuse un point au-delà du nombre de lots, qui signalerait un plan raccourci.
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
