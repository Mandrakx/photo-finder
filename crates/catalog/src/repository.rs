use std::num::NonZeroU16;

use rusqlite::{params, Connection, OptionalExtension, Result};

use crate::{jobs, CatalogReader, CatalogWriter, JobSpec};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceKind {
    Local,
    Unc,
}

#[derive(Debug, PartialEq)]
pub struct FileLocation {
    pub file_id: String,
    pub photo_id: String,
    pub source_id: String,
    pub content_id: String,
    pub relative_path: String,
    pub location_key: String,
    pub revision: i64,
}

#[derive(Debug, PartialEq)]
pub struct FileMetadata {
    pub file_id: String,
    pub file_revision: i64,
    pub captured_at: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub extracted_json: String,
}

#[derive(Debug, PartialEq)]
pub struct Analysis {
    pub analysis_id: String,
    pub content_id: String,
    pub kind: String,
    pub model_id: String,
    pub model_version: String,
    pub payload_json: String,
}

#[derive(Debug, serde::Serialize)]
pub struct ConfirmedPerson {
    pub person_id: String,
    pub display_name: String,
}

#[derive(Debug, serde::Serialize)]
pub struct PersonMergePreview {
    pub photos: u64,
    pub faces: u64,
}

#[derive(Debug, serde::Serialize)]
pub struct PersonOption {
    #[serde(flatten)]
    pub person: ConfirmedPerson,
    pub portrait: Option<FacePortrait>,
}

#[derive(Debug, serde::Serialize)]
pub struct FacePortrait {
    pub photo_id: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

pub struct CatalogFace {
    pub hidden: bool,
    pub face_id: String,
    pub confirmed_person: Option<ConfirmedPerson>,
    pub proposed_person: Option<ConfirmedPerson>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct FaceBounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, serde::Serialize)]
pub struct ManualFace {
    pub face_id: String,
    #[serde(flatten)]
    pub bounds: FaceBounds,
    pub confirmed_person: Option<ConfirmedPerson>,
}

#[derive(Debug, serde::Serialize)]
pub struct PriorFaceMask {
    pub face_id: String,
    pub model_id: String,
    pub model_version: String,
    pub bounds: FaceBounds,
}

#[derive(Debug, serde::Serialize)]
pub struct PriorConfirmedFace {
    pub face_id: String,
    pub model_id: String,
    pub model_version: String,
    pub bounds: FaceBounds,
    pub person: ConfirmedPerson,
}

pub struct PrimaryFaceAnalysis {
    pub prior_confirmations: Vec<PriorConfirmedFace>,
    pub prior_masks: Vec<PriorFaceMask>,
    pub file_id: String,
    pub revision: i64,
    pub analysis: Analysis,
    pub faces: Vec<CatalogFace>,
    pub manual_faces: Vec<ManualFace>,
}

#[derive(Debug, PartialEq)]
pub struct Correction {
    pub correction_id: String,
    pub photo_id: String,
    pub field: String,
    pub value_json: String,
}

#[derive(Debug, PartialEq)]
pub struct PhotoEntry {
    pub photo_id: String,
    pub annotation_revision: i64,
}

#[derive(Debug, PartialEq)]
pub struct PhotoPage {
    pub entries: Vec<PhotoEntry>,
    pub next_after: Option<String>,
}

impl PhotoPage {
    pub(crate) fn from_fetched(mut entries: Vec<PhotoEntry>, size: usize) -> Self {
        let next_after = if entries.len() > size {
            entries.pop();
            entries.last().map(|photo| photo.photo_id.clone())
        } else {
            None
        };
        Self {
            entries,
            next_after,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct PhotoDetails {
    pub photo: PhotoEntry,
    pub files: Vec<FileLocation>,
    pub metadata: Vec<FileMetadata>,
    pub analyses: Vec<Analysis>,
    pub corrections: Vec<Correction>,
}

/// Une mutation du catalogue. Les chemins enregistrés sont des données SQLite.
pub enum CatalogChange<'a> {
    AddSource {
        source_id: &'a str,
        root_path: &'a str,
        kind: SourceKind,
    },
    AddPhoto {
        photo_id: &'a str,
    },
    AddContent {
        content_id: &'a str,
        byte_size: i64,
        blake3: Option<&'a [u8; 32]>,
    },
    AddFile(&'a FileLocation),
    ReviseFile {
        file_id: &'a str,
        expected_revision: i64,
        new_revision: i64,
        content_id: &'a str,
    },
    /// Conserve la fiche et ses annotations après un déplacement externe reconnu.
    /// Vérifie que le fichier correspond toujours à l’état observé dans `from`.
    MoveFile {
        from: &'a FileLocation,
        source_id: &'a str,
        relative_path: &'a str,
        location_key: &'a str,
    },
    AddMetadata(&'a FileMetadata),
    /// Insère un résultat déjà validé, sans vérification de la révision du fichier.
    AddAnalysis(&'a Analysis),
    /// Publie un résultat d’inférence pour le fichier et la révision analysés.
    /// Une publication répétée pour la même version conserve le premier résultat.
    PublishAnalysis {
        file: &'a FileLocation,
        analysis: &'a Analysis,
    },
    /// Résultat d'un cadre, publiable avec le point de reprise de son lot.
    PublishSfaceEmbedding {
        face_id: &'a str,
        vector: &'a [f32; 128],
    },
    QueueArcface {
        file: &'a FileLocation,
        detector: &'a str,
        weights: &'a str,
    },
    PublishArcfaceEmbedding {
        face_id: &'a str,
        detector: &'a str,
        weights: &'a [u8; 32],
        vector: &'a [f32; 512],
    },
    AddCorrection(&'a Correction),
    UpdateCorrection(&'a Correction),
    RemoveCorrection {
        photo_id: &'a str,
        field: &'a str,
    },
    /// Enregistre un traitement à effectuer après validation du lot.
    EnqueueJob(&'a JobSpec),
}

impl CatalogWriter {
    /// Réunit les décisions du catalogue dans la même transaction que le retrait de la fiche.
    pub fn merge_people(&mut self, keep: &str, remove: &str) -> Result<bool> {
        self.write(|tx| {
            let ids = (keep, remove);
            let count: i64 = tx.query_row(
                "SELECT count(*) FROM people WHERE person_id IN (?1, ?2)",
                ids,
                |row| row.get(0),
            )?;
            if count != 2 {
                return Ok(false);
            }
            tx.execute(
                "UPDATE photos SET annotation_revision = annotation_revision + 1
                 WHERE photo_id IN (SELECT photo_id FROM photo_people WHERE person_id = ?1)",
                [remove],
            )?;
            tx.execute(
                "UPDATE confirmed_face_people SET person_id = ?1 WHERE person_id = ?2",
                ids,
            )?;
            for table in [
                "photo_people",
                "legacy_photo_people",
                "rejected_face_people",
            ] {
                // Une association commune existe déjà sous l'identité conservée.
                tx.execute(
                    &format!("UPDATE OR IGNORE {table} SET person_id = ?1 WHERE person_id = ?2"),
                    ids,
                )?;
                tx.execute(
                    &format!("DELETE FROM {table} WHERE person_id = ?1"),
                    [remove],
                )?;
            }
            // Une confirmation manuelle prime sur un rejet de l'autre fiche pour ce cadre.
            tx.execute(
                "DELETE FROM rejected_face_people WHERE person_id = ?1 AND face_id IN
                 (SELECT face_id FROM confirmed_face_people WHERE person_id = ?1)",
                [keep],
            )?;
            tx.execute("DELETE FROM people WHERE person_id = ?1", [remove])?;
            Ok(true)
        })
    }

    pub fn rename_person(&mut self, person_id: &str, display_name: &str) -> Result<bool> {
        self.write(|tx| {
            let count = tx.execute(
                "UPDATE main.people SET display_name = ?2 WHERE person_id = ?1",
                (person_id, display_name.trim()),
            )?;
            Ok(count != 0)
        })
    }

    pub fn add_manual_face(
        &mut self,
        photo_id: &str,
        file_id: &str,
        revision: i64,
        bounds: &FaceBounds,
    ) -> Result<String> {
        self.write(|tx| {
            let face_id = tx.query_row(
                "INSERT INTO face_regions
                 (photo_id,file_id,file_revision,content_id,model_id,model_version,detection_index,x,y,width,height,score)
                 SELECT p.photo_id,f.file_id,f.file_revision,f.content_id,'manual','1',
                   (SELECT COALESCE(MAX(detection_index)+1,0) FROM face_regions r
                    WHERE r.file_id=f.file_id AND r.file_revision=f.file_revision),
                   ?4,?5,?6,?7,0
                 FROM gallery_primary_file p JOIN files f USING(file_id)
                 WHERE p.photo_id=?1 AND f.file_id=?2 AND f.file_revision=?3
                 RETURNING face_id",
                params![photo_id,file_id,revision,bounds.x,bounds.y,bounds.width,bounds.height],
                |r| r.get(0),
            )?;
            advance_annotation_revision(tx, photo_id)?;
            Ok(face_id)
        })
    }

    pub fn hide_unconfirmed_face(&mut self, photo_id: &str, face_id: &str) -> Result<bool> {
        self.hide_face_with_prior_mask(photo_id, face_id, None)
    }

    pub fn hide_face_with_prior_mask(
        &mut self,
        photo_id: &str,
        face_id: &str,
        prior_face_id: Option<&str>,
    ) -> Result<bool> {
        self.write(|tx| {
            let inserted = tx.execute(
                concat!(
                    include_str!("statements/face_mask_lineage.sql"),
                    "INSERT INTO hidden_face_regions (face_id, prior_face_id)
                 SELECT r.face_id, ?3 FROM visible_face_regions r WHERE photo_id=?1 AND face_id=?2
                   AND NOT EXISTS (SELECT 1 FROM confirmed_face_people c WHERE c.face_id=r.face_id)
                   AND (?3 IS NULL OR (r.model_id<>'manual' AND EXISTS (
                       SELECT 1 FROM mask_lineage old WHERE old.root_id=?3 AND old.face_id=?3
                         AND NOT EXISTS (
                           SELECT 1 FROM mask_lineage chosen WHERE chosen.root_id=old.root_id
                             AND (chosen.model_id,chosen.model_version)=(r.model_id,r.model_version)
                         )
                   )))"
                ),
                (photo_id, face_id, prior_face_id),
            )?;
            if inserted == 1 {
                advance_annotation_revision(tx, photo_id)?;
            }
            Ok(inserted == 1)
        })
    }

    /// Première confirmation explicite sur un cadre du fichier principal courant.
    /// Une répétition conserve la révision. Une réattribution exige une action distincte.
    pub fn confirm_face_person(
        &mut self,
        photo_id: &str,
        face_id: &str,
        person_id: &str,
    ) -> Result<()> {
        self.confirm_selected_faces(&[(photo_id, face_id)], person_id)
    }

    pub fn confirm_selected_faces(
        &mut self,
        faces: &[(&str, &str)],
        person_id: &str,
    ) -> Result<()> {
        self.write(|tx| confirm_selected_faces(tx, faces, person_id))
    }

    /// Corrige explicitement l'identité affichée sur un cadre du fichier principal courant.
    pub fn reassign_face_person(
        &mut self,
        photo_id: &str,
        face_id: &str,
        previous_person_id: &str,
        new_person_id: &str,
    ) -> Result<()> {
        self.write(|tx| {
            reassign_face_person(tx, photo_id, face_id, previous_person_id, new_person_id)
        })
    }

    /// Scinde une fiche nommée. Un cadre périmé annule la création et tous les déplacements.
    pub fn split_person(
        &mut self,
        previous_person_id: &str,
        faces: &[(&str, &str)],
        display_name: &str,
    ) -> Result<String> {
        if faces.is_empty() {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        self.write(|tx| {
            let person_id = insert_person(tx, display_name)?;
            for &(photo_id, face_id) in faces {
                reassign_face_person(tx, photo_id, face_id, previous_person_id, &person_id)?;
            }
            Ok(person_id)
        })
    }

    /// Crée une identité distincte, même en cas d’homonymie, et la confirme sur le cadre.
    pub fn create_person_for_face(
        &mut self,
        photo_id: &str,
        face_id: &str,
        display_name: &str,
    ) -> Result<String> {
        self.create_person_for_faces(&[(photo_id, face_id)], display_name)
    }

    pub fn create_person_for_faces(
        &mut self,
        faces: &[(&str, &str)],
        display_name: &str,
    ) -> Result<String> {
        self.write(|tx| {
            let person_id = insert_person(tx, display_name)?;
            confirm_selected_faces(tx, faces, &person_id)?;
            Ok(person_id)
        })
    }

    /// Applique les changements dans l’ordre fourni. Une erreur annule tout le lot.
    pub fn apply_changes(&mut self, changes: &[CatalogChange<'_>]) -> Result<()> {
        self.write(|transaction| {
            for change in changes {
                apply(transaction, change)?;
            }
            Ok(())
        })
    }
}

fn insert_person(tx: &Connection, display_name: &str) -> Result<String> {
    tx.query_row(
        "INSERT INTO main.people (person_id, display_name)
         VALUES (lower(hex(randomblob(16))), ?1) RETURNING person_id",
        [display_name.trim()],
        |row| row.get(0),
    )
}

fn reassign_face_person(
    tx: &Connection,
    photo_id: &str,
    face_id: &str,
    previous_person_id: &str,
    new_person_id: &str,
) -> Result<()> {
    let removed = tx.execute(
        "DELETE FROM main.confirmed_face_people WHERE face_id = ?1 AND person_id = ?2",
        (face_id, previous_person_id),
    )?;
    if removed != 1 || previous_person_id == new_person_id {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    // Une réponse en vol porte l'identifiant de l'ancienne demande.
    // Son checkpoint doit échouer même si le calcul finit après la correction.
    tx.execute(
        "DELETE FROM main.background_jobs
         WHERE operation = 'face-match' AND target_id = ?1
           AND state NOT IN ('completed', 'failed')",
        [face_id],
    )?;
    // Vérifie la révision du fichier et actualise la révision des annotations.
    confirm_face_person(tx, photo_id, face_id, new_person_id)?;
    tx.execute(
        "DELETE FROM main.rejected_face_people WHERE face_id = ?1 AND person_id = ?2",
        (face_id, new_person_id),
    )?;
    tx.execute(
        "INSERT INTO main.rejected_face_people (face_id, person_id) VALUES (?1, ?2)",
        (face_id, previous_person_id),
    )?;
    tx.execute(
        "DELETE FROM main.photo_people WHERE photo_id = ?1 AND person_id = ?2
         AND NOT EXISTS (SELECT 1 FROM main.legacy_photo_people
                         WHERE photo_id = ?1 AND person_id = ?2)
         AND NOT EXISTS (SELECT 1 FROM main.confirmed_face_people c
                         JOIN main.face_regions r USING (face_id)
                         WHERE r.photo_id = ?1 AND c.person_id = ?2)",
        (photo_id, previous_person_id),
    )?;
    Ok(())
}

fn confirm_selected_faces(tx: &Connection, faces: &[(&str, &str)], person_id: &str) -> Result<()> {
    if faces.is_empty() {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    for &(photo_id, face_id) in faces {
        confirm_face_person(tx, photo_id, face_id, person_id)?;
    }
    Ok(())
}

fn confirm_face_person(
    tx: &Connection,
    photo_id: &str,
    face_id: &str,
    person_id: &str,
) -> Result<()> {
    let previous: Option<String> = tx.query_row(
        "SELECT c.person_id
         FROM main.gallery_primary_file p
         JOIN main.files f USING (file_id)
         JOIN main.face_regions r ON r.file_id = f.file_id AND r.photo_id = p.photo_id
            AND r.file_revision = f.file_revision AND r.content_id = f.content_id
         LEFT JOIN main.confirmed_face_people c ON c.face_id = r.face_id
         WHERE p.photo_id = ?1 AND r.face_id = ?2
           AND NOT EXISTS (SELECT 1 FROM hidden_face_regions h WHERE h.face_id=r.face_id)",
        (photo_id, face_id),
        |r| r.get(0),
    )?;
    if let Some(previous) = previous {
        return if previous == person_id {
            Ok(())
        } else {
            Err(rusqlite::Error::QueryReturnedNoRows)
        };
    }
    tx.execute(
        "INSERT INTO main.confirmed_face_people (face_id, person_id) VALUES (?1, ?2)",
        (face_id, person_id),
    )?;
    tx.execute(
        "INSERT INTO main.photo_people (photo_id, person_id) VALUES (?1, ?2)
         ON CONFLICT (photo_id, person_id) DO NOTHING",
        (photo_id, person_id),
    )?;
    tx.execute(
        "UPDATE main.photos SET annotation_revision = annotation_revision + 1 WHERE photo_id = ?1",
        [photo_id],
    )?;
    // La demande suit la décision, même si son empreinte reste à encoder.
    tx.execute(
        "INSERT INTO main.background_jobs
         (job_id, source_id, operation, target_id, target_revision, configuration)
         SELECT lower(hex(randomblob(16))), f.source_id, 'face-match', r.face_id,
                p.annotation_revision, ?2
         FROM main.face_regions r JOIN main.files f USING (file_id)
         JOIN main.photos p ON p.photo_id = r.photo_id
         WHERE r.face_id = ?1 AND r.model_id <> 'manual'",
        (face_id, crate::SFACE_GENERATION),
    )?;
    Ok(())
}

pub(crate) fn apply(connection: &Connection, change: &CatalogChange<'_>) -> Result<()> {
    match change {
        CatalogChange::AddSource {
            source_id,
            root_path,
            kind,
        } => {
            let kind = match kind {
                SourceKind::Local => "local",
                SourceKind::Unc => "unc",
            };
            connection.execute(
                "INSERT INTO main.sources (source_id, root_path, kind) VALUES (?1, ?2, ?3)",
                params![source_id, root_path, kind],
            )?;
        }
        CatalogChange::AddPhoto { photo_id } => {
            connection.execute("INSERT INTO main.photos (photo_id) VALUES (?1)", [photo_id])?;
        }
        CatalogChange::AddContent {
            content_id,
            byte_size,
            blake3,
        } => {
            connection.execute(
                "INSERT INTO main.contents (content_id, byte_size, blake3) VALUES (?1, ?2, ?3)",
                params![content_id, byte_size, blake3],
            )?;
        }
        CatalogChange::AddFile(file) => {
            connection.execute(
                "INSERT INTO main.files (file_id, photo_id, source_id, content_id, relative_path,
                    location_key, file_revision) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    file.file_id,
                    file.photo_id,
                    file.source_id,
                    file.content_id,
                    file.relative_path,
                    file.location_key,
                    file.revision
                ],
            )?;
            materialize_cached_face_regions(connection, &file.content_id, Some(&file.file_id))?;
        }
        CatalogChange::ReviseFile {
            file_id,
            expected_revision,
            new_revision,
            content_id,
        } => {
            connection.execute(
                "DELETE FROM main.file_metadata WHERE file_id = ?1 AND file_revision = ?2",
                params![file_id, expected_revision],
            )?;
            let updated = connection.execute(
                "UPDATE main.files SET content_id = ?3, file_revision = ?4
                 WHERE file_id = ?1 AND file_revision = ?2 AND ?4 > file_revision",
                params![file_id, expected_revision, content_id, new_revision],
            )?;
            if updated != 1 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            materialize_cached_face_regions(connection, content_id, Some(file_id))?;
        }
        CatalogChange::MoveFile {
            from,
            source_id,
            relative_path,
            location_key,
        } => {
            let updated = connection.execute(
                "UPDATE main.files SET source_id = ?8, relative_path = ?9, location_key = ?10
                 WHERE file_id = ?1 AND file_revision = ?2 AND content_id = ?3 AND photo_id = ?4
                     AND source_id = ?5 AND relative_path = ?6 AND location_key = ?7",
                params![
                    from.file_id,
                    from.revision,
                    from.content_id,
                    from.photo_id,
                    from.source_id,
                    from.relative_path,
                    from.location_key,
                    source_id,
                    relative_path,
                    location_key
                ],
            )?;
            if updated != 1 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
        }
        CatalogChange::AddMetadata(metadata) => {
            connection.execute(
                "INSERT INTO main.file_metadata (file_id, file_revision, captured_at, latitude,
                    longitude, extracted_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    metadata.file_id,
                    metadata.file_revision,
                    metadata.captured_at,
                    metadata.latitude,
                    metadata.longitude,
                    metadata.extracted_json
                ],
            )?;
        }
        CatalogChange::AddAnalysis(analysis) => {
            insert_analysis(connection, analysis, false)?;
        }
        CatalogChange::PublishAnalysis { file, analysis } => {
            if file.content_id != analysis.content_id {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            connection.query_row(
                "SELECT 1 FROM main.files
                 WHERE file_id = ?1 AND file_revision = ?2 AND content_id = ?3",
                params![file.file_id, file.revision, file.content_id],
                |_| Ok(()),
            )?;
            insert_analysis(connection, analysis, true)?;
            if analysis.kind == "faces"
                && (analysis.model_id == "scrfd"
                    || (analysis.model_id == "yunet" && analysis.model_version == "2023mar"))
            {
                materialize_cached_face_regions(connection, &file.content_id, None)?;
            }
        }
        CatalogChange::PublishSfaceEmbedding { face_id, vector } => {
            crate::face_embeddings::insert_embedding(connection, face_id, vector)?;
        }
        CatalogChange::QueueArcface {
            file,
            detector,
            weights,
        } => {
            queue_arcface(connection, &file.source_id, Some(file), detector, weights)?;
        }
        CatalogChange::PublishArcfaceEmbedding {
            face_id,
            detector,
            weights,
            vector,
        } => {
            crate::face_embeddings::store_arcface_embedding(
                connection,
                face_id,
                detector,
                weights,
                crate::ARCFACE_ALIGNMENT,
                vector,
            )?;
        }
        CatalogChange::AddCorrection(correction) => {
            connection.execute(
                "INSERT INTO main.corrections (correction_id, photo_id, field, value_json)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    correction.correction_id,
                    correction.photo_id,
                    correction.field,
                    correction.value_json
                ],
            )?;
            advance_annotation_revision(connection, &correction.photo_id)?;
        }
        CatalogChange::UpdateCorrection(correction) => {
            let updated = connection.execute(
                "UPDATE main.corrections SET value_json = ?4
                 WHERE correction_id = ?1 AND photo_id = ?2 AND field = ?3",
                params![
                    correction.correction_id,
                    correction.photo_id,
                    correction.field,
                    correction.value_json
                ],
            )?;
            if updated != 1 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            advance_annotation_revision(connection, &correction.photo_id)?;
        }
        CatalogChange::RemoveCorrection { photo_id, field } => {
            let deleted = connection.execute(
                "DELETE FROM main.corrections WHERE photo_id = ?1 AND field = ?2",
                params![photo_id, field],
            )?;
            if deleted != 1 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            advance_annotation_revision(connection, photo_id)?;
        }
        CatalogChange::EnqueueJob(job) => jobs::insert_job(connection, job)?,
    }
    Ok(())
}

/// À l'import ou au changement de révision, traiter le fichier concerné.
/// À la publication, traiter toutes les copies.
fn materialize_cached_face_regions(
    connection: &Connection,
    content_id: &str,
    file_id: Option<&str>,
) -> Result<()> {
    connection.execute(
        "INSERT INTO main.face_regions
            (photo_id, file_id, file_revision, content_id, model_id, model_version,
             detection_index, x, y, width, height, score)
         SELECT f.photo_id, f.file_id, f.file_revision, f.content_id,
                a.model_id, a.model_version, box.key, box.value ->> '$.x',
                box.value ->> '$.y', box.value ->> '$.width',
                box.value ->> '$.height', box.value ->> '$.score'
         FROM main.files f JOIN main.analyses a USING (content_id)
         JOIN json_each(a.payload_json, '$.faces') box
         WHERE f.content_id = ?1 AND (?2 IS NULL OR f.file_id = ?2)
             AND a.kind = 'faces' AND (a.model_id = 'scrfd'
                 OR (a.model_id = 'yunet' AND a.model_version = '2023mar'))
         ON CONFLICT (photo_id, file_id, file_revision, content_id, model_id,
                      model_version, detection_index) DO NOTHING",
        (content_id, file_id),
    )?;
    // Une détection mise en cache peut aussi matérialiser les cadres d'un
    // autre fichier ou d'une nouvelle révision lors de son import.
    let mut files = connection.prepare_cached(
        "SELECT f.file_id, f.photo_id, f.source_id, f.content_id, f.relative_path,
                f.location_key, f.file_revision
         FROM files f WHERE f.content_id=?1 AND (?2 IS NULL OR f.file_id=?2)
           AND EXISTS (SELECT 1 FROM face_regions r WHERE r.file_id=f.file_id
                       AND r.file_revision=f.file_revision AND r.content_id=f.content_id)",
    )?;
    for file in files.query_map((content_id, file_id), read_file)? {
        crate::face_embeddings::enqueue_pending(connection, &file?)?;
    }
    Ok(())
}

fn insert_analysis(
    connection: &Connection,
    analysis: &Analysis,
    keep_existing: bool,
) -> Result<()> {
    let insert = "INSERT INTO main.analyses (analysis_id, content_id, kind, model_id,
                    model_version, payload_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
    let sql = if keep_existing {
        format!("{insert} ON CONFLICT (content_id, kind, model_id, model_version) DO NOTHING")
    } else {
        insert.to_owned()
    };
    connection.execute(
        &sql,
        params![
            analysis.analysis_id,
            analysis.content_id,
            analysis.kind,
            analysis.model_id,
            analysis.model_version,
            analysis.payload_json
        ],
    )?;
    Ok(())
}

fn advance_annotation_revision(connection: &Connection, photo_id: &str) -> Result<()> {
    connection.execute(
        "UPDATE main.photos SET annotation_revision = annotation_revision + 1 WHERE photo_id = ?1",
        [photo_id],
    )?;
    Ok(())
}

pub(crate) fn literal_fts_query(text: &str) -> String {
    text.split(|character: char| character.is_whitespace() || character == '\0')
        .filter(|term| !term.is_empty())
        .map(|term| format!("\"{}\"", term.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(" AND ")
}

impl CatalogReader {
    pub fn person_merge_preview(
        &mut self,
        first: &str,
        second: &str,
    ) -> Result<PersonMergePreview> {
        self.snapshot(|tx| {
            tx.query_row(
                "SELECT (SELECT COUNT(DISTINCT photo_id) FROM photo_people
                         WHERE person_id IN (?1, ?2)),
                        (SELECT COUNT(*) FROM confirmed_face_people
                         WHERE person_id IN (?1, ?2))
                 WHERE (SELECT COUNT(*) FROM people WHERE person_id IN (?1, ?2)) = 2",
                (first, second),
                |row| {
                    Ok(PersonMergePreview {
                        photos: row.get(0)?,
                        faces: row.get(1)?,
                    })
                },
            )
        })
    }

    /// Liste chaque identité, avec une zone confirmée sur une photo visible si disponible.
    pub fn person_options(&mut self) -> Result<Vec<PersonOption>> {
        self.snapshot(|db| {
            let mut query = db.prepare(
                "WITH portraits AS (
                    SELECT c.person_id, r.photo_id, r.x, r.y, r.width, r.height,
                           row_number() OVER (PARTITION BY c.person_id
                               ORDER BY r.score DESC, r.face_id) AS rank
                    FROM main.confirmed_face_people c
                    JOIN main.face_regions r USING (face_id)
                    JOIN main.gallery_primary_file g USING (photo_id, file_id, file_revision)
                    JOIN main.files f USING (file_id, content_id)
                 )
                 SELECT p.person_id, p.display_name, r.photo_id, r.x, r.y, r.width, r.height
                 FROM main.people p LEFT JOIN portraits r ON r.person_id = p.person_id AND r.rank = 1
                 ORDER BY p.display_name COLLATE NOCASE, p.person_id",
            )?;
            let rows = query.query_map([], |row| {
                let portrait = match row.get(2)? {
                    Some(photo_id) => Some(FacePortrait {
                        photo_id,
                        x: row.get(3)?,
                        y: row.get(4)?,
                        width: row.get(5)?,
                        height: row.get(6)?,
                    }),
                    None => None,
                };
                Ok(PersonOption {
                    person: ConfirmedPerson {
                        person_id: row.get(0)?,
                        display_name: row.get(1)?,
                    },
                    portrait,
                })
            })?;
            rows.collect()
        })
    }

    /// Charge le résultat compatible avec la version de modèle demandée.
    /// Un résultat absent pour cette clé doit être calculé, même si d’autres versions existent.
    pub fn analysis_for_content(
        &mut self,
        content_id: &str,
        kind: &str,
        model_id: &str,
        model_version: &str,
    ) -> Result<Option<Analysis>> {
        self.snapshot(|connection| {
            connection
                .query_row(
                    "SELECT analysis_id, content_id, kind, model_id, model_version, payload_json
                     FROM main.analyses WHERE content_id = ?1 AND kind = ?2 AND model_id = ?3
                         AND model_version = ?4",
                    params![content_id, kind, model_id, model_version],
                    read_analysis,
                )
                .optional()
        })
    }

    /// Résultat du modèle pour le fichier principal actuel, dans un seul instantané.
    pub fn gallery_primary_analysis(
        &mut self,
        photo_id: &str,
        kind: &str,
        model_id: &str,
        model_version: &str,
    ) -> Result<Option<Analysis>> {
        self.snapshot(|connection| {
            connection
                .query_row(
                    "SELECT a.analysis_id, a.content_id, a.kind, a.model_id, a.model_version, a.payload_json
                     FROM main.gallery_primary_file p
                     JOIN main.files f USING (file_id)
                     JOIN main.analyses a ON a.content_id = f.content_id
                     WHERE p.photo_id = ?1 AND a.kind = ?2 AND a.model_id = ?3
                         AND a.model_version = ?4",
                    params![photo_id, kind, model_id, model_version],
                    read_analysis,
                )
                .optional()
        })
    }

    /// Lit le résultat YuNet et les identifiants propres à la révision dans le même instantané.
    pub fn gallery_primary_face_analysis(
        &mut self,
        photo_id: &str,
        model: &str,
        version: &str,
    ) -> Result<Option<PrimaryFaceAnalysis>> {
        self.snapshot(|db| {
            let Some((analysis, file_id, revision)) = db
                .query_row(
                    "SELECT a.analysis_id, a.content_id, a.kind, a.model_id, a.model_version,
                        a.payload_json, f.file_id, f.file_revision
                 FROM main.gallery_primary_file p JOIN main.files f USING (file_id)
                 JOIN main.analyses a USING (content_id)
                 WHERE p.photo_id = ?1 AND a.kind = 'faces'
                   AND a.model_id = ?2 AND a.model_version = ?3",
                    (photo_id, model, version),
                    |row| {
                        Ok((
                            read_analysis(row)?,
                            row.get::<_, String>(6)?,
                            row.get::<_, i64>(7)?,
                        ))
                    },
                )
                .optional()?
            else {
                return Ok(None);
            };
            let mut query = db.prepare(
                "SELECT r.face_id, p.person_id, p.display_name, h.face_id IS NOT NULL FROM main.face_regions r
                 LEFT JOIN main.hidden_face_regions h ON h.face_id = r.face_id
                 LEFT JOIN main.confirmed_face_people c ON c.face_id = r.face_id
                 LEFT JOIN main.people p ON p.person_id = c.person_id
                 WHERE r.photo_id = ?1 AND file_id = ?2 AND file_revision = ?3
                   AND content_id = ?4 AND model_id = ?5 AND model_version = ?6
                 ORDER BY detection_index",
            )?;
            let faces = query
                .query_map(
                    (
                        photo_id,
                        &file_id,
                        revision,
                        &analysis.content_id,
                        model,
                        version,
                    ),
                    |row| {
                        let confirmed_person = match row.get(1)? {
                            Some(person_id) => Some(ConfirmedPerson {
                                person_id,
                                display_name: row.get(2)?,
                            }),
                            None => None,
                        };
                        let face_id: String = row.get(0)?;
                        let hidden: bool = row.get(3)?;
                        let proposed_person = if !hidden && confirmed_person.is_none() {
                            crate::face_embeddings::candidate_person(db, &face_id)?
                        } else {
                            None
                        };
                        Ok(CatalogFace {
                            hidden,
                            face_id,
                            confirmed_person,
                            proposed_person,
                        })
                    },
                )?
                .collect::<Result<_>>()?;
            let mut query = db.prepare(
                "SELECT r.face_id,r.x,r.y,r.width,r.height,p.person_id,p.display_name
                 FROM visible_face_regions r LEFT JOIN confirmed_face_people USING(face_id)
                 LEFT JOIN people p USING(person_id)
                 WHERE r.photo_id=?1 AND r.model_id='manual' ORDER BY detection_index",
            )?;
            let manual_faces = query.query_map([photo_id], |r| {
                Ok(ManualFace {
                    face_id: r.get(0)?,
                    bounds: FaceBounds { x:r.get(1)?, y:r.get(2)?, width:r.get(3)?, height:r.get(4)? },
                    confirmed_person: match r.get(5)? {
                        Some(person_id) => Some(ConfirmedPerson { person_id, display_name:r.get(6)? }),
                        None => None,
                    },
                })
            })?.collect::<Result<_>>()?;
            // Le masquage reste attaché à la détection qui a été corrigée.
            let mut query = db.prepare(
                concat!(include_str!("statements/face_mask_lineage.sql"),
                "SELECT r.face_id,r.model_id,r.model_version,r.x,r.y,r.width,r.height
                 FROM mask_lineage root JOIN current_face_regions r ON r.face_id=root.root_id
                 WHERE root.face_id=root.root_id AND NOT EXISTS (
                     SELECT 1 FROM mask_lineage chosen WHERE chosen.root_id=root.root_id
                       AND chosen.model_id=?2 AND chosen.model_version=?3
                 )
                 ORDER BY r.model_id,r.model_version,r.detection_index"),
            )?;
            let prior_masks = query.query_map((photo_id, model, version), |r| {
                Ok(PriorFaceMask {
                    face_id: r.get(0)?, model_id: r.get(1)?, model_version: r.get(2)?,
                    bounds: FaceBounds { x:r.get(3)?, y:r.get(4)?, width:r.get(5)?, height:r.get(6)? },
                })
            })?.collect::<Result<_>>()?;
            let mut query = db.prepare(
                "SELECT r.face_id,r.model_id,r.model_version,r.x,r.y,r.width,r.height,
                        p.person_id,p.display_name
                 FROM visible_face_regions r JOIN confirmed_face_people USING(face_id)
                 JOIN people p USING(person_id)
                 WHERE r.photo_id=?1 AND r.model_id<>'manual'
                   AND (r.model_id<>?2 OR r.model_version<>?3)
                 ORDER BY r.model_id,r.model_version,r.detection_index",
            )?;
            let prior_confirmations = query.query_map((photo_id, model, version), |row| {
                Ok(PriorConfirmedFace {
                    face_id: row.get(0)?, model_id: row.get(1)?, model_version: row.get(2)?,
                    bounds: FaceBounds { x:row.get(3)?, y:row.get(4)?, width:row.get(5)?, height:row.get(6)? },
                    person: ConfirmedPerson { person_id:row.get(7)?, display_name:row.get(8)? },
                })
            })?.collect::<Result<_>>()?;
            Ok(Some(PrimaryFaceAnalysis {
                prior_confirmations,
                prior_masks,
                manual_faces,
                analysis,
                file_id,
                revision,
                faces,
            }))
        })
    }

    /// Recherche les titres, descriptions et mots-clés saisis dans le catalogue.
    /// Une saisie vide ne produit aucun candidat textuel.
    pub fn search_annotations(&mut self, text: &str, limit: NonZeroU16) -> Result<Vec<PhotoEntry>> {
        self.search_catalog_text(text, limit, true)
    }

    /// Recherche les annotations, métadonnées et noms liés, par pertinence et identifiant.
    /// Une saisie vide retourne la première page de la photothèque.
    pub fn search_text(&mut self, text: &str, limit: NonZeroU16) -> Result<Vec<PhotoEntry>> {
        self.search_catalog_text(text, limit, false)
    }

    fn search_catalog_text(
        &mut self,
        text: &str,
        limit: NonZeroU16,
        annotations_only: bool,
    ) -> Result<Vec<PhotoEntry>> {
        let query = literal_fts_query(text);
        if query.is_empty() {
            return if annotations_only {
                Ok(Vec::new())
            } else {
                self.photo_page(None, limit).map(|page| page.entries)
            };
        }
        let query = if annotations_only {
            format!("text_value : ({query})")
        } else {
            query
        };
        self.snapshot(|connection| {
            let mut statement = connection.prepare(
                "SELECT p.photo_id, p.annotation_revision
                 FROM main.photo_annotation_fts
                 JOIN main.photo_annotation_text AS d ON d.document_id = photo_annotation_fts.rowid
                 JOIN main.visible_photos AS p ON p.photo_id = d.photo_id
                 WHERE photo_annotation_fts MATCH ?1
                 ORDER BY photo_annotation_fts.rank, p.photo_id
                 LIMIT ?2",
            )?;
            let matches = statement
                .query_map(params![query, limit.get()], read_photo)?
                .collect::<Result<_>>()?;
            Ok(matches)
        })
    }

    /// Page dans l’ordre binaire de l’identifiant, avec une borne inférieure exclusive.
    /// Chaque appel voit l’état validé à son ouverture. Conserver `next_after` pour poursuivre.
    pub fn photo_page(&mut self, after: Option<&str>, size: NonZeroU16) -> Result<PhotoPage> {
        let size = usize::from(size.get());
        self.snapshot(|connection| {
            let mut statement = connection.prepare(
                "SELECT photo_id, annotation_revision FROM main.visible_photos
                 WHERE photo_id > ?1 ORDER BY photo_id LIMIT ?2",
            )?;
            let entries = statement
                .query_map(params![after.unwrap_or(""), size + 1], read_photo)?
                .collect::<Result<Vec<_>>>()?;
            Ok(PhotoPage::from_fetched(entries, size))
        })
    }

    /// Emplacements dont la taille et l’empreinte complète correspondent au contenu lu.
    /// Une correspondance unique permet de rattacher une nouvelle copie au même contenu.
    pub fn files_by_fingerprint(
        &mut self,
        byte_size: i64,
        blake3: &[u8; 32],
    ) -> Result<Vec<FileLocation>> {
        self.snapshot(|connection| {
            let mut query = connection.prepare(
                "SELECT f.file_id, f.photo_id, f.source_id, f.content_id, f.relative_path,
                    f.location_key, f.file_revision
                 FROM main.contents AS c JOIN main.files AS f ON f.content_id = c.content_id
                 JOIN main.visible_photos AS p ON p.photo_id = f.photo_id
                 WHERE c.blake3 = ?1 AND c.byte_size = ?2 ORDER BY f.file_id",
            )?;
            let files = query
                .query_map(params![blake3, byte_size], read_file)?
                .collect::<Result<_>>()?;
            Ok(files)
        })
    }

    /// Emplacements partageant un contenu, candidats à la reconnaissance d’un déplacement.
    /// Plusieurs résultats signifient des copies distinctes: ne rien réaffecter sans lever l’ambiguïté.
    pub fn files_by_content(&mut self, content_id: &str) -> Result<Vec<FileLocation>> {
        self.snapshot(|connection| {
            let mut files = connection.prepare(
                "SELECT file_id, photo_id, source_id, content_id, relative_path, location_key,
                    file_revision FROM main.files WHERE content_id = ?1 ORDER BY file_id",
            )?;
            let files = files
                .query_map([content_id], read_file)?
                .collect::<Result<_>>()?;
            Ok(files)
        })
    }

    /// Charge les différentes provenances depuis un même instantané SQLite.
    pub fn photo_details(&mut self, photo_id: &str) -> Result<Option<PhotoDetails>> {
        self.snapshot(|connection| {
            let photo = connection
                .query_row(
                    "SELECT photo_id, annotation_revision FROM main.visible_photos WHERE photo_id = ?1",
                    [photo_id],
                    read_photo,
                )
                .optional()?;
            let Some(photo) = photo else {
                return Ok(None);
            };

            let mut files = connection.prepare(
                "SELECT file_id, photo_id, source_id, content_id, relative_path, location_key,
                    file_revision FROM main.files WHERE photo_id = ?1 ORDER BY file_id",
            )?;
            let files = files
                .query_map([photo_id], read_file)?
                .collect::<Result<_>>()?;

            let mut metadata = connection.prepare(
                "SELECT m.file_id, m.file_revision, m.captured_at, m.latitude, m.longitude,
                    m.extracted_json FROM main.files AS f JOIN main.file_metadata AS m
                    ON m.file_id = f.file_id AND m.file_revision = f.file_revision
                 WHERE f.photo_id = ?1 ORDER BY m.file_id",
            )?;
            let metadata = metadata
                .query_map([photo_id], |row| {
                    Ok(FileMetadata {
                        file_id: row.get(0)?,
                        file_revision: row.get(1)?,
                        captured_at: row.get(2)?,
                        latitude: row.get(3)?,
                        longitude: row.get(4)?,
                        extracted_json: row.get(5)?,
                    })
                })?
                .collect::<Result<_>>()?;

            let mut analyses = connection.prepare(
                "SELECT analysis_id, content_id, kind, model_id, model_version, payload_json
                 FROM main.analyses WHERE content_id IN (
                    SELECT content_id FROM main.files WHERE photo_id = ?1
                 ) ORDER BY content_id, kind, model_id, model_version",
            )?;
            let analyses = analyses
                .query_map([photo_id], read_analysis)?
                .collect::<Result<_>>()?;

            let mut corrections = connection.prepare(
                "SELECT correction_id, photo_id, field, value_json FROM main.corrections
                 WHERE photo_id = ?1 ORDER BY field",
            )?;
            let corrections = corrections
                .query_map([photo_id], |row| {
                    Ok(Correction {
                        correction_id: row.get(0)?,
                        photo_id: row.get(1)?,
                        field: row.get(2)?,
                        value_json: row.get(3)?,
                    })
                })?
                .collect::<Result<_>>()?;

            Ok(Some(PhotoDetails {
                photo,
                files,
                metadata,
                analyses,
                corrections,
            }))
        })
    }
}

fn read_analysis(row: &rusqlite::Row<'_>) -> Result<Analysis> {
    Ok(Analysis {
        analysis_id: row.get(0)?,
        content_id: row.get(1)?,
        kind: row.get(2)?,
        model_id: row.get(3)?,
        model_version: row.get(4)?,
        payload_json: row.get(5)?,
    })
}

pub(crate) fn read_photo(row: &rusqlite::Row<'_>) -> Result<PhotoEntry> {
    Ok(PhotoEntry {
        photo_id: row.get(0)?,
        annotation_revision: row.get(1)?,
    })
}

pub(crate) fn read_file(row: &rusqlite::Row<'_>) -> Result<FileLocation> {
    Ok(FileLocation {
        file_id: row.get(0)?,
        photo_id: row.get(1)?,
        source_id: row.get(2)?,
        content_id: row.get(3)?,
        relative_path: row.get(4)?,
        location_key: row.get(5)?,
        revision: row.get(6)?,
    })
}

impl CatalogWriter {
    /// Programme les cadres SCRFD visibles et courants sans relancer la détection.
    pub fn enqueue_cached_arcface(
        &mut self,
        source: &str,
        detector: &str,
        weights: &str,
    ) -> Result<usize> {
        self.write(|tx| queue_arcface(tx, source, None, detector, weights))
    }
}

fn queue_arcface(
    connection: &Connection,
    source: &str,
    file: Option<&FileLocation>,
    detector: &str,
    weights: &str,
) -> Result<usize> {
    connection.execute(
        "INSERT INTO background_jobs
         (job_id,source_id,operation,target_id,target_revision,configuration,stage,total)
         SELECT lower(hex(randomblob(16))),?1,'arcface',r.file_id,r.file_revision,
                ?4||'/'||?5||'/'||?6||'/'||r.face_id,'analysis',1
         FROM visible_face_regions r
         JOIN main.files f ON f.file_id=r.file_id
         WHERE f.source_id=?1 AND r.model_id='scrfd' AND r.model_version=?4
           AND (?2 IS NULL OR (r.file_id=?2 AND r.file_revision=?3 AND r.content_id=?7))
           AND NOT EXISTS (SELECT 1 FROM arcface_embeddings e WHERE e.face_id=r.face_id
             AND lower(hex(e.weights_sha256))=?5 AND e.alignment_version=?6)
         ON CONFLICT(source_id,operation,target_id,target_revision,configuration) DO NOTHING",
        params![
            source,
            file.map(|file| file.file_id.as_str()),
            file.map(|file| file.revision),
            detector,
            weights,
            crate::ARCFACE_ALIGNMENT,
            file.map(|file| file.content_id.as_str()),
        ],
    )
}
