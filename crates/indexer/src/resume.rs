//! Point de reprise : le dernier lot validé survit à l’arrêt, la reprise ne le rejoue pas.
//! Écrit uniquement dans le dossier applicatif fourni, jamais dans les sources.

use std::fs;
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
pub struct ResumePoint {
    path: PathBuf,
    job_id: String,
    validated: usize,
}

impl ResumePoint {
    /// Charge le point de reprise. Absent, illisible ou d’une autre tâche : départ à zéro.
    pub fn open(app_dir: &Path, job_id: &str) -> Self {
        let path = app_dir.join(FILE_NAME);
        let validated = fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Stored>(&bytes).ok())
            .filter(|stored| stored.job_id == job_id)
            .map_or(0, |stored| stored.validated);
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

    /// Valide le lot `batch` (écriture atomique : fichier temporaire puis renommage).
    pub fn commit(&mut self, batch: usize) -> io::Result<()> {
        let stored = Stored {
            job_id: self.job_id.clone(),
            validated: batch + 1,
        };
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_vec(&stored).map_err(io::Error::other)?)?;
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
}
