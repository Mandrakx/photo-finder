use super::{DisplaySize, Library};
use crate::{worker, PublicError};
use photo_finder_catalog::{CatalogChange, CatalogWriter};
use serde::de::IgnoredAny;
use std::io;

fn internal() -> PublicError {
    PublicError::from_code("INTERNAL_ERROR")
}

impl Library {
    /// Analyse l'aperçu du fichier principal et publie pour la révision lue.
    /// La valeur de retour est le nombre de régions publiées.
    pub fn analyze_objects(&self, photo_id: &str) -> Result<usize, PublicError> {
        // Un seul modèle RT-DETR chargé à la fois pour ce profil.
        let _detector = self.object_detector.lock().map_err(|_| internal())?;
        let location = self
            .reader()
            .map_err(|_| internal())?
            .gallery_original(photo_id)
            .map_err(|_| internal())?
            .ok_or_else(|| PublicError::from_code("INVALID_REQUEST"))?;
        let preview = self
            .render_snapshot(&location, DisplaySize::Preview)
            .map_err(|error| {
                PublicError::from_code(match error.kind() {
                    io::ErrorKind::PermissionDenied => "UNSAFE_DESTINATION",
                    io::ErrorKind::NotFound => "SOURCE_OFFLINE",
                    _ => "INTERNAL_ERROR",
                })
            })?;
        let file = &location.file;
        let analysis = worker::infer_objects(
            worker::PhotoRevision {
                file_id: &file.file_id,
                photo_id: &file.photo_id,
                file_revision: file.revision,
                content_id: &file.content_id,
            },
            preview,
        )?;
        // Ne pas tenir le verrou d'écriture du catalogue pendant l'inférence.
        let registry = self.registry.lock().map_err(|_| internal())?;
        let _destination = registry
            .application_root(&self.profile)
            .map_err(|_| PublicError::from_code("UNSAFE_DESTINATION"))?;
        let mut writer =
            CatalogWriter::configure(self.storage.open_writer().map_err(|_| internal())?)
                .map_err(|_| internal())?;
        writer
            .apply_changes(&[CatalogChange::PublishAnalysis {
                file,
                analysis: &analysis,
            }])
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => PublicError::from_code("REVISION_CONFLICT"),
                _ => internal(),
            })?;
        // CAT-007 conserve un résultat déjà publié pour le même modèle et contenu.
        let stored = self
            .reader()
            .map_err(|_| internal())?
            .analysis_for_content(
                &file.content_id,
                worker::OBJECTS.kind,
                worker::OBJECTS.model,
                worker::OBJECTS.model_version,
            )
            .map_err(|_| internal())?
            .ok_or_else(internal)?;
        let regions: Vec<IgnoredAny> =
            serde_json::from_str(&stored.payload_json).map_err(|_| internal())?;
        Ok(regions.len())
    }
}
