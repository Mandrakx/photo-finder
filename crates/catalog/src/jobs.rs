use std::num::NonZeroU16;

use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};
use rusqlite::{params, Connection, OptionalExtension, Result, Row};

use crate::{repository, CatalogChange, CatalogReader, CatalogWriter};

macro_rules! sqlite_enum {
    ($name:ident { $($variant:ident => $stored:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum $name { $($variant),+ }

        impl $name {
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $stored),+ }
            }
        }

        impl FromSql for $name {
            fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
                match value.as_str()? {
                    $($stored => Ok(Self::$variant),)+
                    _ => Err(FromSqlError::InvalidType),
                }
            }
        }
    };
}

sqlite_enum!(JobState {
    Queued => "queued",
    Running => "running",
    Paused => "paused",
    WaitingSource => "waiting_source",
    Completed => "completed",
    Failed => "failed",
});

sqlite_enum!(JobStage {
    Discovery => "discovery",
    Reading => "reading",
    Thumbnails => "thumbnails",
    Analysis => "analysis",
});

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JobSpec {
    pub job_id: String,
    pub source_id: String,
    pub operation: String,
    pub target_id: String,
    pub target_revision: i64,
    /// Identifiant stable de la configuration de lâ€™opÃ©ration, fourni par le moteur.
    pub configuration: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct JobCheckpoint {
    pub state: JobState,
    pub stage: JobStage,
    pub completed: i64,
    pub failed: i64,
    pub total: Option<i64>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct StoredJob {
    pub spec: JobSpec,
    pub sequence: i64,
    pub attempts: i64,
    pub run_now: bool,
    pub checkpoint: JobCheckpoint,
}

const PAUSABLE_OPERATIONS: [&str; 5] = ["faces", "sface", "arcface", "objects", "image_vector"];

const JOB_SELECT: &str = "SELECT job_id, source_id, operation, target_id, target_revision,
    configuration, sequence, attempts, state, stage, completed, failed, total,
    run_now_sequence IS sequence FROM main.background_jobs";

/// Configuration figée à la mise en file, indépendante du profil rouvert.
pub fn arcface_match_configuration(detector: &str, weights: &str) -> String {
    format!(
        "scrfd/{detector}/arcface/{weights}/{}",
        crate::ARCFACE_ALIGNMENT
    )
}

impl CatalogWriter {
    /// Recalcule les scores des rÃ©fÃ©rences SFace existantes, Ã  partir du catalogue.
    pub fn rerun_face_matching(&mut self) -> Result<usize> {
        self.rerun_face_matching_for(crate::SFACE_GENERATION)
    }

    pub fn rerun_face_matching_for(&mut self, configuration: &str) -> Result<usize> {
        self.write(|tx| {
            tx.execute(
                "DELETE FROM main.face_match_scores WHERE job_id IN
                 (SELECT job_id FROM main.background_jobs WHERE operation='face-match' AND configuration=?1)",
                [configuration],
            )?;
            tx.execute(
                "UPDATE main.background_jobs SET state='queued', sequence=sequence+1,
                 completed=0, failed=0, total=NULL
                 WHERE operation='face-match' AND configuration=?1",
                [configuration],
            )
        })
    }

    /// Reconstruit les travaux SFace depuis les seules confirmations visibles.
    pub fn rebuild_face_references(&mut self) -> Result<usize> {
        self.write(|tx| {
            tx.execute(
                "DELETE FROM main.background_jobs WHERE operation='face-match' AND configuration=?1",
                [crate::SFACE_GENERATION],
            )?;
            tx.execute(
                "INSERT INTO main.background_jobs
                 (job_id, source_id, operation, target_id, target_revision, configuration)
                 SELECT lower(hex(randomblob(16))), f.source_id, 'face-match', r.face_id,
                        p.annotation_revision, ?1
                 FROM visible_face_regions r
                 JOIN confirmed_face_people USING(face_id)
                 JOIN main.files f ON f.file_id=r.file_id
                 JOIN main.photos p ON p.photo_id=r.photo_id
                 WHERE r.model_id='yunet'",
                [crate::SFACE_GENERATION],
            )
        })
    }
    /// Reconstruit les références ArcFace déjà encodées pour cette génération.
    pub fn rebuild_arcface_references(&mut self, detector: &str, weights: &str) -> Result<usize> {
        let configuration = arcface_match_configuration(detector, weights);
        self.write(|tx| {
            tx.execute(
                "DELETE FROM main.background_jobs WHERE operation='face-match' AND configuration=?1",
                [&configuration],
            )?;
            tx.execute(
                "INSERT INTO main.background_jobs
                 (job_id, source_id, operation, target_id, target_revision, configuration)
                 SELECT lower(hex(randomblob(16))), f.source_id, 'face-match', r.face_id,
                        p.annotation_revision, ?1
                 FROM visible_face_regions r
                 JOIN confirmed_face_people USING(face_id)
                 JOIN main.files f ON f.file_id=r.file_id
                 JOIN main.photos p ON p.photo_id=r.photo_id
                 JOIN arcface_embeddings e ON e.face_id=r.face_id
                   AND lower(hex(e.weights_sha256))=?3 AND e.alignment_version=?4
                 WHERE r.model_id='scrfd' AND r.model_version=?2",
                (&configuration, detector, weights, crate::ARCFACE_ALIGNMENT),
            )
        })
    }

    /// Calcule au plus 128 scores et valide le point de reprise dans la mÃªme transaction.
    pub fn advance_face_match(&mut self, running: &StoredJob) -> Result<Option<StoredJob>> {
        self.write(|tx| {
            let id = &running.spec.job_id;
            let Some(job) = load_job(tx, id).optional()? else {
                return Ok(None); // La rÃ©fÃ©rence a Ã©tÃ© rÃ©attribuÃ©e aprÃ¨s admission.
            };
            if job.sequence != running.sequence || job.checkpoint.state != JobState::Running
                || job.spec.operation != "face-match"
            {
                return Ok(None);
            }
            let configuration = job.spec.configuration.as_str();
            let arcface = configuration.strip_prefix("scrfd/").and_then(|generation| {
                let (detector, generation) = generation.split_once("/arcface/")?;
                let (weights, alignment) = generation.split_once('/')?;
                (alignment == crate::ARCFACE_ALIGNMENT).then_some((detector, weights, alignment))
            });
            let read_reference = |r: &Row<'_>| Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?));
            let reference = match arcface {
                Some((detector, weights, alignment)) => tx.query_row(
                    "SELECT r.photo_id,e.vector FROM visible_face_regions r
                     JOIN confirmed_face_people USING(face_id)
                     JOIN arcface_embeddings e USING(face_id)
                     WHERE r.face_id=?1 AND r.model_id='scrfd' AND r.model_version=?2
                       AND lower(hex(e.weights_sha256))=?3 AND e.alignment_version=?4",
                    (&job.spec.target_id, detector, weights, alignment),
                    read_reference,
                ),
                None => tx.query_row(
                    "SELECT r.photo_id,e.vector FROM visible_face_regions r
                     JOIN confirmed_face_people USING(face_id)
                     JOIN face_embeddings e USING(face_id)
                     WHERE r.face_id=?1 AND e.generation=?2 AND e.generation=?3",
                    (&job.spec.target_id, configuration, crate::SFACE_GENERATION),
                    read_reference,
                ),
            }.optional()?;
            if let Some((photo, vector)) = reference {
                let added = match arcface {
                    Some((detector, weights, alignment)) => tx.execute(
                        "INSERT INTO face_match_scores(job_id,face_id,score)
                         SELECT ?1,r.face_id,sface_cosine(?2,e.vector)
                         FROM visible_face_regions r JOIN arcface_embeddings e USING(face_id)
                         WHERE r.model_id='scrfd' AND r.model_version=?3
                           AND lower(hex(e.weights_sha256))=?4 AND e.alignment_version=?5
                           AND r.photo_id<>?6
                           AND NOT EXISTS (SELECT 1 FROM confirmed_face_people c WHERE c.face_id=r.face_id)
                           AND NOT EXISTS (SELECT 1 FROM face_match_scores s WHERE s.job_id=?1 AND s.face_id=r.face_id)
                         ORDER BY e.face_id LIMIT 128",
                        (id, vector, detector, weights, alignment, photo),
                    ),
                    None => tx.execute(
                        "INSERT INTO face_match_scores(job_id,face_id,score)
                         SELECT ?1,r.face_id,sface_cosine(?2,e.vector)
                         FROM visible_face_regions r JOIN face_embeddings e USING(face_id)
                         WHERE e.generation=?3 AND r.photo_id<>?4
                           AND NOT EXISTS (SELECT 1 FROM confirmed_face_people c WHERE c.face_id=r.face_id)
                           AND NOT EXISTS (SELECT 1 FROM face_match_scores s WHERE s.job_id=?1 AND s.face_id=r.face_id)
                         ORDER BY e.face_id LIMIT 128",
                        (id, vector, crate::SFACE_GENERATION, photo),
                    ),
                }?;
                tx.execute(
                    "UPDATE background_jobs SET sequence=sequence+1, completed=completed+?2,
                     state=CASE WHEN ?2=128 THEN 'queued' ELSE 'completed' END,
                     total=CASE WHEN ?2<128 THEN completed+?2 END WHERE job_id=?1",
                    (id, added),
                )?;
            } else {
                tx.execute("UPDATE background_jobs SET state='failed', failed=1, sequence=sequence+1
                            WHERE job_id=?1", [id])?;
            }
            load_job(tx, id).map(Some)
        })
    }

    /// Inscrit une opÃ©ration ou renvoie celle qui possÃ¨de dÃ©jÃ  la mÃªme clÃ©.
    pub fn enqueue_job(&mut self, job: &JobSpec) -> Result<StoredJob> {
        self.write(|transaction| {
            insert_job(transaction, job)?;
            transaction.query_row(
                &format!(
                    "{JOB_SELECT} WHERE source_id = ?1 AND operation = ?2 AND target_id = ?3
                     AND target_revision = ?4 AND configuration = ?5"
                ),
                params![
                    job.source_id,
                    job.operation,
                    job.target_id,
                    job.target_revision,
                    job.configuration
                ],
                read_job,
            )
        })
    }

    /// Renvoie le curseur exclusif et les instantanÃ©s initiaux aprÃ¨s validation de la page.
    pub fn enqueue_missing_face_page(
        &mut self,
        source: &str,
        model: &str,
        version: &str,
        configuration: &str,
        after: Option<&str>,
        size: NonZeroU16,
    ) -> Result<(Option<String>, Vec<StoredJob>)> {
        self.write(|tx| {
            let mut query = tx.prepare_cached(
                "SELECT p.photo_id, p.file_id, p.file_revision, lower(hex(randomblob(16)))
                 FROM main.gallery_primary_file p
                 JOIN main.sources s USING(source_id)
                 JOIN main.local_source_identities i USING(source_id)
                 JOIN main.files f USING(file_id)
                 JOIN main.contents c USING(content_id)
                 WHERE p.source_id=?1 AND p.photo_id>?2 AND s.kind='local' AND c.blake3 IS NOT NULL
                   AND NOT EXISTS (
                     SELECT 1 FROM main.background_jobs j WHERE j.source_id=p.source_id
                       AND j.operation='faces' AND j.target_id=p.file_id
                       AND j.target_revision=p.file_revision AND j.configuration=?3)
                   AND NOT EXISTS (
                     SELECT 1 FROM main.analyses a WHERE a.content_id=f.content_id
                       AND a.kind='faces' AND a.model_id=?4 AND a.model_version=?5
                       AND json_array_length(a.payload_json,'$.faces')=(
                         SELECT count(*) FROM main.face_regions r WHERE r.photo_id=p.photo_id
                           AND r.file_id=p.file_id AND r.file_revision=p.file_revision
                           AND r.content_id=f.content_id AND r.model_id=?4 AND r.model_version=?5))
                 ORDER BY p.photo_id LIMIT ?6",
            )?;
            let candidates = query
                .query_map(
                    params![
                        source,
                        after.unwrap_or(""),
                        configuration,
                        model,
                        version,
                        size.get()
                    ],
                    |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            JobSpec {
                                job_id: row.get(3)?,
                                source_id: source.into(),
                                operation: "faces".into(),
                                target_id: row.get(1)?,
                                target_revision: row.get(2)?,
                                configuration: configuration.into(),
                            },
                        ))
                    },
                )?
                .collect::<Result<Vec<_>>>()?;
            let mut last_photo = None;
            let mut queued = Vec::with_capacity(candidates.len());
            for (photo, job) in candidates {
                insert_job(tx, &job)?;
                queued.push(load_job(tx, &job.job_id)?);
                last_photo = Some(photo);
            }
            Ok((last_photo, queued))
        })
    }

    /// Enregistre lâ€™avancement et les rÃ©sultats du lot dans une mÃªme transaction.
    /// Toute rÃ©ponse portant une sÃ©quence ancienne est refusÃ©e avant publication.
    pub fn checkpoint_job(
        &mut self,
        job_id: &str,
        sequence: i64,
        checkpoint: JobCheckpoint,
        changes: &[CatalogChange<'_>],
    ) -> Result<StoredJob> {
        self.write(|transaction| {
            let current = load_job(transaction, job_id)?;
            if current.sequence != sequence
                || !valid_transition(&current, checkpoint)
                || (!changes.is_empty() && current.checkpoint.state != JobState::Running)
            {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }

            transaction.execute(
                "UPDATE main.background_jobs SET state = ?2, stage = ?3, completed = ?4,
                     failed = ?5, total = ?6, sequence = sequence + 1,
                     attempts = attempts + (?2 = 'running' AND state = 'queued')
                 WHERE job_id = ?1",
                params![
                    job_id,
                    checkpoint.state.as_str(),
                    checkpoint.stage.as_str(),
                    checkpoint.completed,
                    checkpoint.failed,
                    checkpoint.total
                ],
            )?;
            for change in changes {
                repository::apply(transaction, change)?;
            }
            load_job(transaction, job_id)
        })
    }

    pub fn run_face_job_now(&mut self, job_id: &str) -> Result<Option<StoredJob>> {
        self.grant_scheduled_job(job_id, None)
    }

    /// A dispatched wait identifies one queued sequence. Face detection can
    /// also be requested from any queued card, before the dispatcher selects it.
    pub fn grant_scheduled_job(
        &mut self,
        job_id: &str,
        waiting_sequence: Option<i64>,
    ) -> Result<Option<StoredJob>> {
        self.write(|tx| {
            let changed = tx.execute(
                "UPDATE main.background_jobs SET run_now_sequence=sequence
                 WHERE job_id=?1 AND state='queued' AND (operation='faces' OR sequence=?2)",
                params![job_id, waiting_sequence],
            )?;
            if changed == 0 {
                return Ok(None);
            }
            load_job(tx, job_id).map(Some)
        })
    }

    /// La dÃ©tection d'un fichier forme un lot indivisible. Si le consommateur
    /// l'a dÃ©jÃ  engagÃ©, sa sÃ©quence reste valide jusqu'Ã  la publication.
    pub fn pause_face_job(&mut self, job_id: &str) -> Result<Option<(StoredJob, bool)>> {
        self.write(|tx| {
            let changed = tx.execute(
                "UPDATE main.background_jobs SET state='paused', sequence=sequence+1
                 WHERE job_id=?1 AND operation IN (?2,?3,?4,?5,?6) AND state IN ('queued','waiting_source')",
                rusqlite::params_from_iter(std::iter::once(job_id).chain(PAUSABLE_OPERATIONS)),
            )?;
            Ok(load_job(tx, job_id)
                .optional()?
                .filter(|job| PAUSABLE_OPERATIONS.contains(&job.spec.operation.as_str()))
                .map(|job| (job, changed == 1)))
        })
    }

    /// Une analyse faciale porte sur un seul fichier. Une nouvelle tentative
    /// aprÃ¨s Ã©chec remet ce fichier en attente sans compter l'erreur prÃ©cÃ©dente.
    pub fn resume_face_job(&mut self, job_id: &str) -> Result<Option<StoredJob>> {
        self.write(|tx| {
            let changed = tx.execute(
                "UPDATE main.background_jobs SET state='queued', sequence=sequence+1,
                     failed=CASE WHEN state='failed' THEN 0 ELSE failed END
                 WHERE job_id=?1 AND operation IN (?2,?3,?4,?5,?6)
                   AND (state IN ('paused','failed') OR (operation IN ('objects','image_vector','arcface') AND state='waiting_source'))",
                rusqlite::params_from_iter(std::iter::once(job_id).chain(PAUSABLE_OPERATIONS)),
            )?;
            if changed == 0 {
                return Ok(None);
            }
            load_job(tx, job_id).map(Some)
        })
    }

    /// Ã€ appeler au dÃ©marrage avant de reprendre les travaux. Invalide les anciennes sÃ©quences.
    pub fn recover_interrupted_jobs(&mut self) -> Result<usize> {
        self.write(|transaction| {
            transaction.execute(
                "UPDATE main.background_jobs SET state = 'queued', sequence = sequence + 1
                 WHERE state = 'running'",
                [],
            )
        })
    }
}

impl CatalogReader {
    pub fn object_job_state(&mut self, file: &crate::FileLocation) -> Result<Option<JobState>> {
        self.snapshot(|db| {
            db.query_row(
                "SELECT state FROM background_jobs WHERE source_id=?1 AND operation='objects'
                 AND target_id=?2 AND target_revision=?3 ORDER BY rowid DESC LIMIT 1",
                params![file.source_id, file.file_id, file.revision],
                |row| row.get(0),
            )
            .optional()
        })
    }

    pub fn unfinished_face_jobs(&mut self) -> Result<Vec<StoredJob>> {
        self.unfinished_jobs(Some("faces"))
    }

    pub fn next_encoded_face_match(&mut self) -> Result<Option<StoredJob>> {
        self.snapshot(|db| {
            db.query_row(&format!(
                "{JOB_SELECT} WHERE operation='face-match' AND state='queued'
                 AND ((configuration=?1 AND EXISTS (
                      SELECT 1 FROM face_embeddings e WHERE e.face_id=target_id AND e.generation=?1))
                      OR configuration LIKE 'scrfd/%/arcface/%')
                 ORDER BY (run_now_sequence IS sequence) DESC, job_id LIMIT 1"
            ), [crate::SFACE_GENERATION], read_job).optional()
        })
    }

    pub fn unfinished_jobs(&mut self, operation: Option<&str>) -> Result<Vec<StoredJob>> {
        self.snapshot(|connection| {
            let mut query = connection.prepare(&format!(
                "{JOB_SELECT} WHERE state<>'completed' AND (?1 IS NULL OR operation=?1) ORDER BY job_id"
            ))?;
            let rows = query.query_map([operation], read_job)?;
            rows.collect()
        })
    }

    pub fn job(&mut self, job_id: &str) -> Result<Option<StoredJob>> {
        self.snapshot(|connection| load_job(connection, job_id).optional())
    }

    /// Termine d'abord le travail engagÃ©, puis sÃ©lectionne une demande en attente
    /// pour l'opÃ©ration du consommateur. Les pauses ne sont reprises que sur action.
    pub fn next_background_job(&mut self, operation: &str) -> Result<Option<StoredJob>> {
        self.select_background_job(operation, None)
    }

    /// Favorise le fichier principal courant de la photo ouverte entre deux lots faciaux.
    pub fn next_face_job_for_open_photo(&mut self, photo_id: &str) -> Result<Option<StoredJob>> {
        self.select_background_job("faces", Some(photo_id))
    }

    fn select_background_job(
        &mut self,
        operation: &str,
        open_photo: Option<&str>,
    ) -> Result<Option<StoredJob>> {
        self.snapshot(|connection| {
            let mut query = connection.prepare(&format!(
                "{JOB_SELECT} WHERE state = ?1 AND operation = ?2 ORDER BY job_id LIMIT 1"
            ))?;
            let mut first = |state: JobState| {
                query
                    .query_row(params![state.as_str(), operation], read_job)
                    .optional()
            };
            if let Some(running) = first(JobState::Running)? {
                return Ok(Some(running));
            }
            let mut granted = connection.prepare_cached(&format!(
                "{JOB_SELECT} WHERE operation=?1 AND state='queued'
                 AND run_now_sequence=sequence ORDER BY job_id LIMIT 1"
            ))?;
            if let Some(job) = granted.query_row([operation], read_job).optional()? {
                return Ok(Some(job));
            }
            if let Some(photo_id) = open_photo {
                let mut preferred = connection.prepare_cached(&format!(
                    "{JOB_SELECT} WHERE state='queued' AND operation=?1
                     AND (source_id,target_id,target_revision) = (
                         SELECT source_id,file_id,file_revision FROM main.gallery_primary_file
                         WHERE photo_id=?2)
                     ORDER BY job_id LIMIT 1"
                ))?;
                if let Some(job) = preferred
                    .query_row(params![operation, photo_id], read_job)
                    .optional()?
                {
                    return Ok(Some(job));
                }
            }
            first(JobState::Queued)
        })
    }

    /// Parcourt les travaux dâ€™un Ã©tat par identifiant, aprÃ¨s une borne exclusive.
    pub fn jobs_by_state(
        &mut self,
        state: JobState,
        after: Option<&str>,
        limit: NonZeroU16,
    ) -> Result<Vec<StoredJob>> {
        self.snapshot(|connection| {
            let mut query = connection.prepare(&format!(
                "{JOB_SELECT} WHERE state = ?1 AND job_id > ?2 ORDER BY job_id LIMIT ?3"
            ))?;
            let jobs = query
                .query_map(
                    params![state.as_str(), after.unwrap_or(""), limit.get()],
                    read_job,
                )?
                .collect::<Result<_>>()?;
            Ok(jobs)
        })
    }
}

pub(crate) fn insert_job(connection: &Connection, job: &JobSpec) -> Result<()> {
    let (stage, total) = if matches!(job.operation.as_str(), "faces" | "objects" | "image_vector") {
        (JobStage::Analysis, Some(1))
    } else {
        (JobStage::Discovery, None)
    };
    connection.execute(
        "INSERT INTO main.background_jobs
         (source_id, operation, target_id, target_revision, configuration, job_id, stage, total)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT (source_id, operation, target_id, target_revision, configuration)
         DO NOTHING",
        params![
            job.source_id,
            job.operation,
            job.target_id,
            job.target_revision,
            job.configuration,
            job.job_id,
            stage.as_str(),
            total
        ],
    )?;
    Ok(())
}

fn valid_transition(job: &StoredJob, to: JobCheckpoint) -> bool {
    let from = job.checkpoint;
    use JobState::*;

    // Entre deux cadres SFace, la file rend la main Ã  la politique et Ã  la pause.
    let next_region = job.spec.operation == "sface"
        && from.state == Running
        && to.state == Queued
        && from.stage == to.stage
        && from.total == to.total
        && from.failed == to.failed
        && to.completed > from.completed
        && to.total.is_some_and(|total| to.completed < total);
    let allowed = next_region
        || matches!(
            (from.state, to.state),
            (Queued, Running | Paused | WaitingSource | Failed)
                | (
                    Running,
                    Running | Paused | WaitingSource | Completed | Failed
                )
                | (Paused, Queued)
                | (WaitingSource, Queued | Paused | Failed)
        );
    if !allowed {
        return false;
    }
    if from.stage == to.stage {
        return if from.state == Running {
            to.completed >= from.completed && to.failed >= from.failed
        } else {
            to.completed == from.completed && to.failed == from.failed && to.total == from.total
        };
    }
    from.state == Running
        && to.state == Running
        && to.completed == 0
        && to.failed == 0
        && matches!(
            (from.stage, to.stage),
            (JobStage::Discovery, JobStage::Reading)
                | (JobStage::Reading, JobStage::Thumbnails)
                | (JobStage::Thumbnails, JobStage::Analysis)
        )
}

fn load_job(connection: &Connection, job_id: &str) -> Result<StoredJob> {
    connection.query_row(
        &format!("{JOB_SELECT} WHERE job_id = ?1"),
        [job_id],
        read_job,
    )
}

fn read_job(row: &Row<'_>) -> Result<StoredJob> {
    Ok(StoredJob {
        spec: JobSpec {
            job_id: row.get(0)?,
            source_id: row.get(1)?,
            operation: row.get(2)?,
            target_id: row.get(3)?,
            target_revision: row.get(4)?,
            configuration: row.get(5)?,
        },
        sequence: row.get(6)?,
        attempts: row.get(7)?,
        run_now: row.get(13)?,
        checkpoint: JobCheckpoint {
            state: row.get(8)?,
            stage: row.get(9)?,
            completed: row.get(10)?,
            failed: row.get(11)?,
            total: row.get(12)?,
        },
    })
}
