use super::{DisplaySize, FacePersonChoice, Library};
use crate::background_policy::{BackgroundPolicy, ComputeBackend};
use crate::worker::scheduler::{
    BackgroundDispatcher, BackgroundWake, BatchWait, DispatchStep, RestSampler,
};
use crate::{worker, PublicError};
use chrono::NaiveDateTime;
use photo_finder_catalog::{
    Analysis, CatalogChange, CatalogWriter, FileLocation, GalleryOriginal, JobCheckpoint, JobSpec,
    JobState, StoredJob,
};
use photo_finder_indexer::decode::DecodeError;
use serde::de::IgnoredAny;
use std::io;

fn internal() -> PublicError {
    PublicError::from_code("INTERNAL_ERROR")
}

impl Library {
    fn interactive_model(&self) -> Result<std::sync::MutexGuard<'_, RestSampler>, PublicError> {
        let mut model = self.image_analysis.lock().map_err(|_| internal())?;
        *model = RestSampler::default();
        Ok(model)
    }

    /// Programme le détecteur CPU configuré pour le fichier principal et la révision lus dans le catalogue.
    /// Une nouvelle demande identique conserve le travail et son état, même en pause.
    pub fn enqueue_face_detection(
        &self,
        photo_id: &str,
        wake: &BackgroundWake,
    ) -> Result<StoredJob, PublicError> {
        let engine = worker::FaceEngine::from_profile(&self.profile)?;
        let spec = engine.detector()?;
        self.enqueue_image_job(
            photo_id,
            spec.kind,
            engine.detection_configuration(spec),
            wake,
        )
    }

    pub fn request_object_detection(&self, photo_id: &str) -> Result<(), PublicError> {
        self.request_image_job(photo_id, worker::OBJECTS, worker::object_provider()?)
    }

    #[cfg(test)]
    pub fn request_image_encoding(&self, photo_id: &str) -> Result<(), PublicError> {
        self.request_image_job(photo_id, worker::IMAGE_VECTOR, "CPUExecutionProvider")
    }

    fn request_image_job(
        &self,
        photo_id: &str,
        spec: worker::AnalysisSpec<'static>,
        provider: &str,
    ) -> Result<(), PublicError> {
        let wake = self.face_import_wake.as_ref().ok_or_else(internal)?;
        let configuration = format!("{}/{}/{provider}", spec.model, spec.model_version);
        let job = self.enqueue_image_job(photo_id, spec.kind, configuration, wake)?;
        if matches!(
            job.checkpoint.state,
            JobState::Failed | JobState::WaitingSource
        ) {
            self.resume_face_job(&job.spec.job_id)
                .map_err(|_| internal())?;
        } else {
            (self.publish_job)(&job);
        }
        Ok(())
    }

    pub fn object_job_state(&self, photo_id: &str) -> Result<Option<&'static str>, PublicError> {
        let file = self.analysis_source(photo_id)?.file;
        self.reader()
            .map_err(|_| internal())?
            .object_job_state(&file)
            .map(|state| state.map(JobState::as_str))
            .map_err(|_| internal())
    }

    fn enqueue_image_job(
        &self,
        photo_id: &str,
        operation: &str,
        configuration: String,
        wake: &BackgroundWake,
    ) -> Result<StoredJob, PublicError> {
        let file = self.analysis_source(photo_id)?.file;
        self.enqueue_background_job(
            &JobSpec {
                job_id: uuid::Uuid::new_v4().to_string(),
                source_id: file.source_id,
                operation: operation.into(),
                target_id: file.file_id,
                target_revision: file.revision,
                configuration,
            },
            wake,
        )
        .map_err(|error| match error.kind() {
            io::ErrorKind::PermissionDenied => PublicError::from_code("UNSAFE_DESTINATION"),
            io::ErrorKind::StorageFull => PublicError::from_code("DISK_FULL"),
            _ => internal(),
        })
    }

    /// Relit les zones du fichier principal courant sans ouvrir la source.
    pub fn object_regions(
        &self,
        photo_id: &str,
    ) -> Result<Option<worker::ObjectRegions>, PublicError> {
        let spec = worker::OBJECTS;
        self.reader()
            .map_err(|_| internal())?
            .gallery_primary_analysis(photo_id, spec.kind, spec.model, spec.model_version)
            .map_err(|_| internal())?
            .map(worker::ObjectRegions::from_analysis)
            .transpose()
            .map_err(worker::preview_worker_error)
    }

    /// Relit la détection du contenu principal courant, y compris un résultat vide.
    pub fn face_detections(
        &self,
        photo_id: &str,
    ) -> Result<Option<worker::ViewerFaceDetections>, PublicError> {
        let engine = worker::FaceEngine::from_profile(&self.profile)?;
        self.read_faces(photo_id, None, engine.detector()?)
    }

    pub fn merge_people(&self, keep: &str, remove: &str) -> Result<(), PublicError> {
        let registry = self.registry.lock().map_err(|_| internal())?;
        let _destination = registry
            .application_root(&self.profile)
            .map_err(|_| PublicError::from_code("UNSAFE_DESTINATION"))?;
        let mut writer =
            CatalogWriter::configure(self.storage.open_writer().map_err(|_| internal())?)
                .map_err(|_| internal())?;
        if writer.merge_people(keep, remove).map_err(|_| internal())? {
            Ok(())
        } else {
            Err(PublicError::from_code("REVISION_CONFLICT"))
        }
    }

    pub fn add_manual_face(
        &self,
        photo_id: &str,
        file_id: &str,
        revision: i64,
        bounds: &photo_finder_catalog::FaceBounds,
    ) -> Result<String, PublicError> {
        let registry = self.registry.lock().map_err(|_| internal())?;
        let _destination = registry
            .application_root(&self.profile)
            .map_err(|_| PublicError::from_code("UNSAFE_DESTINATION"))?;
        let mut writer =
            CatalogWriter::configure(self.storage.open_writer().map_err(|_| internal())?)
                .map_err(|_| internal())?;
        let face = writer
            .add_manual_face(photo_id, file_id, revision, bounds)
            .map_err(|err| match err {
                rusqlite::Error::QueryReturnedNoRows => PublicError::from_code("REVISION_CONFLICT"),
                _ => internal(),
            })?;
        if let Some(wake) = &self.face_import_wake {
            wake.notify();
        }
        Ok(face)
    }

    pub fn hide_unconfirmed_face(
        &self,
        photo_id: &str,
        face_id: &str,
        prior_face_id: Option<&str>,
    ) -> Result<(), PublicError> {
        let registry = self.registry.lock().map_err(|_| internal())?;
        let _destination = registry
            .application_root(&self.profile)
            .map_err(|_| PublicError::from_code("UNSAFE_DESTINATION"))?;
        let mut writer =
            CatalogWriter::configure(self.storage.open_writer().map_err(|_| internal())?)
                .map_err(|_| internal())?;
        if writer
            .hide_face_with_prior_mask(photo_id, face_id, prior_face_id)
            .map_err(|_| internal())?
        {
            if let Some(wake) = &self.face_import_wake {
                wake.notify();
            }
            Ok(())
        } else {
            Err(PublicError::from_code("REVISION_CONFLICT"))
        }
    }

    pub fn rename_person(&self, person_id: &str, display_name: &str) -> Result<(), PublicError> {
        if display_name.trim().is_empty() {
            return Err(PublicError::from_code("INVALID_REQUEST"));
        }
        let registry = self.registry.lock().map_err(|_| internal())?;
        let _destination = registry
            .application_root(&self.profile)
            .map_err(|_| PublicError::from_code("UNSAFE_DESTINATION"))?;
        let mut writer =
            CatalogWriter::configure(self.storage.open_writer().map_err(|_| internal())?)
                .map_err(|_| internal())?;
        if writer
            .rename_person(person_id, display_name)
            .map_err(|_| internal())?
        {
            Ok(())
        } else {
            Err(PublicError::from_code("REVISION_CONFLICT"))
        }
    }

    pub fn face_person_options(
        &self,
    ) -> Result<Vec<photo_finder_catalog::PersonOption>, PublicError> {
        self.reader()
            .map_err(|_| internal())?
            .person_options()
            .map_err(|_| internal())
    }

    /// Confirme le choix explicite sur le cadre courant et renvoie l'identité enregistrée.
    pub fn assign_face_person(
        &self,
        photo_id: &str,
        face_id: &str,
        choice: FacePersonChoice,
    ) -> Result<String, PublicError> {
        self.assign_face_selection(&[(photo_id, face_id)], choice)
    }

    pub fn assign_face_selection(
        &self,
        faces: &[(&str, &str)],
        choice: FacePersonChoice,
    ) -> Result<String, PublicError> {
        let invalid_choice = match &choice {
            FacePersonChoice::Split {
                previous_person_id,
                display_name,
            } => previous_person_id.trim().is_empty() || display_name.trim().is_empty(),
            FacePersonChoice::Existing { person_id } => person_id.trim().is_empty(),
            FacePersonChoice::Create { display_name } => display_name.trim().is_empty(),
            FacePersonChoice::Reassign {
                previous_person_id,
                person_id,
            } => {
                faces.len() != 1
                    || previous_person_id.trim().is_empty()
                    || person_id.trim().is_empty()
            }
        };
        if invalid_choice
            || faces.is_empty()
            || faces.iter().any(|(photo_id, face_id)| {
                face_id.is_empty() || !crate::frontend_contract::is_photo_id(photo_id)
            })
        {
            return Err(PublicError::from_code("INVALID_REQUEST"));
        }
        let registry = self.registry.lock().map_err(|_| internal())?;
        let _destination = registry
            .application_root(&self.profile)
            .map_err(|_| PublicError::from_code("UNSAFE_DESTINATION"))?;
        let mut writer =
            CatalogWriter::configure(self.storage.open_writer().map_err(|_| internal())?)
                .map_err(|_| internal())?;
        let person = match choice {
            FacePersonChoice::Split {
                previous_person_id,
                display_name,
            } => writer.split_person(&previous_person_id, faces, &display_name),
            FacePersonChoice::Existing { person_id } => writer
                .confirm_selected_faces(faces, &person_id)
                .map(|()| person_id),
            FacePersonChoice::Reassign {
                previous_person_id,
                person_id,
            } => writer
                .reassign_face_person(faces[0].0, faces[0].1, &previous_person_id, &person_id)
                .map(|()| person_id),
            FacePersonChoice::Create { display_name } => {
                writer.create_person_for_faces(faces, &display_name)
            }
        }
        .map_err(|error| match error {
            rusqlite::Error::QueryReturnedNoRows => PublicError::from_code("REVISION_CONFLICT"),
            rusqlite::Error::SqliteFailure(code, _)
                if code.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY =>
            {
                PublicError::from_code("INVALID_REQUEST")
            }
            _ => internal(),
        })?;
        if let Some(wake) = &self.face_import_wake {
            wake.notify();
        }
        Ok(person)
    }

    fn read_faces(
        &self,
        photo_id: &str,
        expected: Option<&FileLocation>,
        spec: worker::AnalysisSpec<'_>,
    ) -> Result<Option<worker::ViewerFaceDetections>, PublicError> {
        let stored = self
            .reader()
            .map_err(|_| internal())?
            .gallery_primary_face_analysis(photo_id, spec.model, spec.model_version)
            .map_err(|_| internal())?;
        if let Some(file) = expected {
            if !stored.as_ref().is_some_and(|s| {
                s.file_id == file.file_id
                    && s.revision == file.revision
                    && s.analysis.content_id == file.content_id
            }) {
                return Err(PublicError::from_code("REVISION_CONFLICT"));
            }
        }
        stored
            .map(worker::ViewerFaceDetections::from_stored)
            .transpose()
            .map_err(worker::preview_worker_error)
    }

    /// Analyse avec le détecteur CPU configuré à la demande dans la visionneuse.
    pub fn analyze_faces(
        &self,
        photo_id: &str,
    ) -> Result<worker::ViewerFaceDetections, PublicError> {
        let _model = self.interactive_model()?;
        let location = self.analysis_source(photo_id)?;
        let file = &location.file;
        let engine = worker::FaceEngine::from_profile(&self.profile)?;
        let spec = engine.detector()?;
        let analysis = self.face_analysis_for(&location, &engine)?;
        let changes = analysis_changes(file, &analysis, engine.arcface_weights());
        self.publish_analysis_changes(&changes)?;
        if let Some(wake) = &self.face_import_wake {
            wake.notify();
        }
        self.read_faces(photo_id, Some(file), spec)?
            .ok_or_else(internal)
    }

    /// Relance le détecteur pour cette photo et vérifie les cadres avant de réutiliser leurs identifiants.
    pub fn rescan_photo_faces(&self, photo_id: &str) -> Result<(), PublicError> {
        let _model = self.interactive_model()?;
        let location = self.analysis_source(photo_id)?;
        let engine = worker::FaceEngine::from_profile(&self.profile)?;
        let spec = engine.detector()?;
        let previous = self.stored_image_analysis(&location.file, spec)?;
        let latest = engine.detect(
            photo_revision(&location.file),
            self.analysis_preview(&location)?,
        )?;
        match previous {
            Some(previous) if latest.payload_json != previous.payload_json => {
                return Err(PublicError::from_code("REVISION_CONFLICT"));
            }
            Some(_) => {}
            None => {
                let changes = analysis_changes(&location.file, &latest, engine.arcface_weights());
                self.publish_analysis_changes(&changes)?;
                if let Some(wake) = &self.face_import_wake {
                    wake.notify();
                }
            }
        }
        self.read_faces(photo_id, Some(&location.file), spec)?
            .ok_or_else(internal)?;
        Ok(())
    }

    fn face_analysis_for(
        &self,
        location: &GalleryOriginal,
        engine: &worker::FaceEngine,
    ) -> Result<Analysis, PublicError> {
        match self.stored_image_analysis(&location.file, engine.detector()?)? {
            Some(stored) => Ok(stored),
            None => engine.detect(photo_revision(&location.file), self.analysis_preview(location)?),
        }
    }

    pub(super) fn with_background_policy<T>(
        &self,
        read: impl FnOnce(&mut BackgroundPolicy) -> T,
    ) -> io::Result<T> {
        let mut active = self
            .face_policy
            .lock()
            .map_err(|_| io::Error::other("Horaires indisponibles."))?;
        if active.is_none() {
            *active = Some(BackgroundPolicy::from_profile(&self.profile)?);
        }
        Ok(read(active.as_mut().unwrap()))
    }

    pub fn analyze_new_faces(&self) -> io::Result<()> {
        self.enqueue_imported_face_jobs(self.face_action_wake()?)
    }

    pub fn rerun_face_matching(&self) -> io::Result<usize> {
        let wake = self.face_action_wake()?;
        let engine = worker::FaceEngine::from_profile(&self.profile).map_err(|error| io::Error::other(error.code()))?;
        let spec = engine.detector().map_err(|error| io::Error::other(error.code()))?;
        let queued = match engine.arcface_weights() {
            Some(weights) => {
                let configuration = photo_finder_catalog::arcface_match_configuration(spec.model_version, weights);
                self.write_background_jobs(|writer| writer.rerun_face_matching_for(&configuration))?
            }
            None if spec.model == "scrfd" => 0,
            None => self.write_background_jobs(CatalogWriter::rerun_face_matching)?,
        };
        wake.notify();
        Ok(queued)
    }

    fn face_action_wake(&self) -> io::Result<&BackgroundWake> {
        self.face_import_wake
            .as_ref()
            .ok_or_else(|| io::Error::other("Traitement des visages indisponible."))
    }

    pub fn rebuild_face_references(&self) -> io::Result<usize> {
        let wake = self.face_action_wake()?;
        let engine = worker::FaceEngine::from_profile(&self.profile).map_err(|error| io::Error::other(error.code()))?;
        let spec = engine.detector().map_err(|error| io::Error::other(error.code()))?;
        let queued = match engine.arcface_weights() {
            Some(weights) => self.write_background_jobs(|writer| {
                writer.rebuild_arcface_references(spec.model_version, weights)
            })?,
            None if spec.model == "scrfd" => 0,
            None => self.write_background_jobs(CatalogWriter::rebuild_face_references)?,
        };
        wake.notify();
        Ok(queued)
    }

    pub fn face_schedule_wait(
        &self,
        now: NaiveDateTime,
    ) -> io::Result<Option<super::FaceScheduleWait>> {
        let decision = self.with_background_policy(|policy| {
            policy.evaluate(std::time::Instant::now(), now, ComputeBackend::Cpu)
        })?;
        use super::profile_schedule::FaceWaitCondition;
        let Some(condition) = FaceWaitCondition::from_decision(decision) else {
            return Ok(None);
        };
        let job_ids: Vec<_> = self
            .reader()?
            .unfinished_face_jobs()
            .map_err(io::Error::other)?
            .into_iter()
            .filter(|job| job.checkpoint.state == JobState::Queued && !job.run_now)
            .map(|job| job.spec.job_id)
            .collect();
        Ok((!job_ids.is_empty()).then_some(super::FaceScheduleWait { condition, job_ids }))
    }

    pub fn dispatch_profile_face_jobs(
        &self,
        dispatcher: BackgroundDispatcher,
        local_now: impl FnMut() -> NaiveDateTime,
        publish: impl FnMut(&StoredJob),
    ) -> io::Result<()> {
        #[cfg(feature = "webview-face-job-qualification")]
        if self.profile.join("qualify-unavailable-gpu").is_file() {
            // Exercise GPU admission with a missing counter. Once admitted, the
            // qualification still executes the ordinary CPU face analysis.
            return self.dispatch_profile_face_jobs_with_sampler(
                dispatcher,
                local_now,
                publish,
                |_, policy, local, _| {
                    let now = std::time::Instant::now();
                    policy.observe(
                        now,
                        crate::background_policy::UsageSample {
                            idle_for: Some(std::time::Duration::from_secs(60)),
                            cpu_percent: Some(0),
                            gpu_percent: None,
                        },
                    );
                    match policy.evaluate(now, local, ComputeBackend::Gpu) {
                        crate::background_policy::BackgroundDecision::Allowed => None,
                        wait => Some(BatchWait::Policy(wait)),
                    }
                },
            );
        }
        self.dispatch_profile_face_jobs_with_sampler(
            dispatcher,
            local_now,
            publish,
            RestSampler::wait_for_backend,
        )
    }

    pub(super) fn dispatch_profile_face_jobs_with_sampler(
        &self,
        dispatcher: BackgroundDispatcher,
        local_now: impl FnMut() -> NaiveDateTime,
        publish: impl FnMut(&StoredJob),
        mut sample: impl FnMut(
            &mut RestSampler,
            &mut BackgroundPolicy,
            NaiveDateTime,
            ComputeBackend,
        ) -> Option<BatchWait>,
    ) -> io::Result<()> {
        self.dispatch_face_jobs_with_admission(
            dispatcher,
            local_now,
            publish,
            |model, now, backend| {
                self.with_background_policy(|policy| sample(model, policy, now, backend))
            },
        )
    }

    /// Réévalue l'admission avant chaque prise en charge, y compris après un réveil.
    pub fn dispatch_face_jobs(
        &self,
        dispatcher: BackgroundDispatcher,
        policy: &mut BackgroundPolicy,
        local_now: impl FnMut() -> NaiveDateTime,
        publish: impl FnMut(&StoredJob),
    ) -> io::Result<()> {
        self.dispatch_face_jobs_with_admission(
            dispatcher,
            local_now,
            publish,
            |model, now, backend| Ok(model.wait_for_backend(policy, now, backend)),
        )
    }

    fn dispatch_face_jobs_with_admission(
        &self,
        dispatcher: BackgroundDispatcher,
        local_now: impl FnMut() -> NaiveDateTime,
        mut publish: impl FnMut(&StoredJob),
        mut admission: impl FnMut(
            &mut RestSampler,
            NaiveDateTime,
            ComputeBackend,
        ) -> io::Result<Option<BatchWait>>,
    ) -> io::Result<()> {
        use super::background_jobs::BackgroundWork;
        self.dispatch_selected_jobs(
            dispatcher,
            local_now,
            |reader| {
                let mut job = self.select_job(reader, worker::FACES.kind)?;
                if job.is_none() {
                    job = reader.next_background_job(worker::OBJECTS.kind)?;
                }
                if job.is_none() {
                    job = reader.next_background_job(worker::IMAGE_VECTOR.kind)?;
                }
                if job.is_none() {
                    job = reader.next_background_job("arcface")?;
                }
                if job.is_none() && worker::has_sface_runtime() {
                    job = reader.next_background_job("sface")?;
                }
                if job.is_none() {
                    job = reader.next_encoded_face_match()?;
                }
                if let Some(job) = job {
                    return Ok(Some(BackgroundWork::Job(job)));
                }
                let active = self
                    .unknown_grouping
                    .lock()
                    .map_err(|_| rusqlite::Error::InvalidQuery)?
                    .is_some();
                Ok((active || reader.unknown_groups_pending()?)
                    .then_some(BackgroundWork::GroupUnknownFaces))
            },
            |now, work| {
                let mut model = match self.image_analysis.try_lock() {
                    Ok(model) => model,
                    Err(std::sync::TryLockError::WouldBlock) => {
                        return Ok(DispatchStep::Waiting(BatchWait::WorkerBusy));
                    }
                    Err(std::sync::TryLockError::Poisoned(_)) => {
                        return Err(io::Error::other("Moteur indisponible."));
                    }
                };
                let run_now = matches!(&work, BackgroundWork::Job(job) if job.run_now);
                if !run_now {
                    let backend = match &work {
                        BackgroundWork::Job(job)
                            if job.spec.operation == worker::OBJECTS.kind
                                && job.spec.configuration.ends_with("/DmlExecutionProvider") =>
                        {
                            ComputeBackend::Gpu
                        }
                        _ => ComputeBackend::Cpu,
                    };
                    if let Some(wait) = admission(&mut model, now, backend)? {
                        return Ok(DispatchStep::Waiting(wait));
                    }
                }
                let BackgroundWork::Job(job) = work else {
                    let mut grouping = self
                        .unknown_grouping
                        .lock()
                        .map_err(|_| io::Error::other("Regroupement indisponible."))?;
                    if grouping.is_none() {
                        *grouping = self
                            .reader()?
                            .start_unknown_face_grouping()
                            .map_err(io::Error::other)?;
                    }
                    let Some(pass) = grouping.as_mut() else {
                        return Ok(DispatchStep::Idle);
                    };
                    // Amortit l'échantillonnage de charge tout en rendant
                    // régulièrement la main à l'ordonnanceur et au travail interactif.
                    let slice = std::time::Instant::now();
                    let checkpoint = loop {
                        if pass.advance() {
                            break true;
                        }
                        if slice.elapsed() >= std::time::Duration::from_millis(40) {
                            break false;
                        }
                    };
                    let complete = if checkpoint {
                        let outcome = self.write_background_jobs(|writer| {
                            writer.checkpoint_unknown_face_grouping(pass)
                        });
                        if pass.is_complete() || outcome.is_err() {
                            *grouping = None;
                        }
                        outcome?.is_some()
                    } else {
                        false
                    };
                    *model = RestSampler::default();
                    return Ok(if complete {
                        DispatchStep::Idle
                    } else {
                        DispatchStep::NextBatch
                    });
                };
                let encoding = job.spec.operation == "sface";
                let matching = job.spec.operation == "face-match";
                let Some(running) = self.claim_face_batch(&job)? else {
                    return Ok(DispatchStep::NextBatch);
                };
                *model = RestSampler::default();
                publish(&running);
                if matching {
                    if let Some(finished) =
                        self.write_background_jobs(|w| w.advance_face_match(&running))?
                    {
                        publish(&finished);
                    }
                    return Ok(DispatchStep::NextBatch);
                }
                let finished = if encoding {
                    self.run_sface_batch(&running)?
                } else if running.spec.operation == "arcface" {
                    self.run_arcface_batch(&running)?
                } else {
                    self.run_image_batch(&running)?
                };
                publish(&finished);
                Ok(DispatchStep::NextBatch)
            },
        )
    }

    fn run_sface_batch(&self, running: &StoredJob) -> io::Result<StoredJob> {
        let mut reader = self.reader()?;
        let location = reader
            .gallery_original_by_file(&running.spec.target_id)
            .map_err(io::Error::other)?;
        let outcome: Result<_, PublicError> = (|| {
            let item = location
                .as_ref()
                .filter(|item| {
                    item.file.revision == running.spec.target_revision
                        && item.file.source_id == running.spec.source_id
                        && running.spec.configuration == photo_finder_catalog::SFACE_GENERATION
                })
                .ok_or_else(|| PublicError::from_code("REVISION_CONFLICT"))?;
            let regions = reader
                .pending_sface_regions(&item.file)
                .map_err(|_| internal())?;
            let Some(region) = regions.first() else {
                return Ok(None);
            };
            let worker::FaceEmbedding::Sface(vector) =
                worker::FaceEngine::Opencv.embed(self.analysis_preview(item)?, region)?
            else {
                return Err(internal());
            };
            Ok(Some((region.face_id.clone(), vector, regions.len())))
        })();
        let checkpoint = running.checkpoint;
        match outcome {
            Ok(Some((face_id, vector, remaining))) => {
                let total = checkpoint
                    .total
                    .ok_or_else(|| io::Error::other("Total SFace absent."))?;
                let published = self.store_job_checkpoint(
                    running,
                    JobCheckpoint {
                        state: if remaining == 1 {
                            JobState::Completed
                        } else {
                            JobState::Queued
                        },
                        completed: total - remaining as i64 + 1,
                        ..checkpoint
                    },
                    &[CatalogChange::PublishSfaceEmbedding {
                        face_id: &face_id,
                        vector: &vector,
                    }],
                );
                if published.as_ref().is_err_and(|error| {
                    matches!(
                        error
                            .get_ref()
                            .and_then(|e| e.downcast_ref::<rusqlite::Error>()),
                        Some(rusqlite::Error::QueryReturnedNoRows)
                    )
                }) {
                    // La révision peut changer pendant l'inférence. Sa transaction a été annulée.
                    return self.store_job_checkpoint(
                        running,
                        JobCheckpoint {
                            state: JobState::Failed,
                            failed: 1,
                            ..checkpoint
                        },
                        &[],
                    );
                }
                published
            }
            Ok(None) => self.store_job_checkpoint(
                running,
                JobCheckpoint {
                    state: JobState::Completed,
                    completed: checkpoint.total.unwrap_or(checkpoint.completed),
                    ..checkpoint
                },
                &[],
            ),
            Err(error) => {
                let offline = error.code() == "SOURCE_OFFLINE";
                self.store_job_checkpoint(
                    running,
                    JobCheckpoint {
                        state: if offline {
                            JobState::WaitingSource
                        } else {
                            JobState::Failed
                        },
                        failed: i64::from(!offline),
                        ..checkpoint
                    },
                    &[],
                )
            }
        }
    }

    /// Le consommateur détient le verrou du modèle pendant cette opération.
    fn run_arcface_batch(&self, running: &StoredJob) -> io::Result<StoredJob> {
        let mut reader = self.reader()?;
        let location = reader
            .gallery_original_by_file(&running.spec.target_id)
            .map_err(io::Error::other)?;
        let outcome = (|| {
            let item = location
                .as_ref()
                .filter(|item| {
                    item.file.revision == running.spec.target_revision
                        && item.file.source_id == running.spec.source_id
                })
                .ok_or_else(|| PublicError::from_code("REVISION_CONFLICT"))?;
            let mut fields = running.spec.configuration.split('/');
            let mismatch = || PublicError::from_code("VERSION_MISMATCH");
            let detector = fields.next().ok_or_else(mismatch)?;
            let weights = fields.next().ok_or_else(mismatch)?;
            if fields.next() != Some(photo_finder_catalog::ARCFACE_ALIGNMENT) {
                return Err(mismatch());
            }
            let face_id = fields.next().ok_or_else(mismatch)?;
            if fields.next().is_some() {
                return Err(mismatch());
            }
            let mut digest = [0; 32];
            hex::decode_to_slice(weights, &mut digest).map_err(|_| mismatch())?;
            let Some(region) = reader
                .arcface_region(&item.file, face_id, detector)
                .map_err(|_| internal())?
            else {
                return Ok(None);
            };
            let engine = worker::FaceEngine::Insightface {
                scrfd_sha256: detector.to_owned(),
                arcface_sha256: Some(weights.to_owned()),
            };
            let worker::FaceEmbedding::Arcface(vector) =
                engine.embed(self.analysis_preview(item)?, &region)?
            else {
                return Err(internal());
            };
            Ok(Some((face_id, detector, digest, vector)))
        })();
        let checkpoint = JobCheckpoint {
            state: JobState::Completed,
            completed: 1,
            ..running.checkpoint
        };
        match outcome {
            Ok(Some((face_id, detector, digest, vector))) => {
                let published = self.store_job_checkpoint(
                    running,
                    checkpoint,
                    &[CatalogChange::PublishArcfaceEmbedding {
                        face_id,
                        detector,
                        weights: &digest,
                        vector: &vector,
                    }],
                );
                // Un cadre peut être masqué pendant le calcul. Le catalogue refuse alors le vecteur.
                if published.as_ref().is_err_and(|e| {
                    matches!(
                        e.get_ref()
                            .and_then(|e| e.downcast_ref::<rusqlite::Error>()),
                        Some(rusqlite::Error::QueryReturnedNoRows)
                    )
                }) {
                    self.store_job_checkpoint(running, checkpoint, &[])
                } else {
                    published
                }
            }
            Ok(None) => self.store_job_checkpoint(running, checkpoint, &[]),
            Err(error) => {
                let offline = error.code() == "SOURCE_OFFLINE";
                self.store_job_checkpoint(
                    running,
                    JobCheckpoint {
                        state: if offline {
                            JobState::WaitingSource
                        } else {
                            JobState::Failed
                        },
                        failed: i64::from(!offline),
                        ..running.checkpoint
                    },
                    &[],
                )
            }
        }
    }

    fn run_image_batch(&self, running: &StoredJob) -> io::Result<StoredJob> {
        let location = self
            .reader()?
            .gallery_original_by_file(&running.spec.target_id)
            .map_err(io::Error::other)?;
        let outcome = location
            .as_ref()
            .filter(|item| {
                item.file.revision == running.spec.target_revision
                    && item.file.source_id == running.spec.source_id
            })
            .ok_or_else(|| PublicError::from_code("REVISION_CONFLICT"))
            .and_then(|item| {
                let (analysis, weights) = if running.spec.operation == worker::IMAGE_VECTOR.kind {
                    let spec = worker::IMAGE_VECTOR;
                    if running.spec.configuration
                        != format!("{}/{}/CPUExecutionProvider", spec.model, spec.model_version)
                    {
                        return Err(PublicError::from_code("VERSION_MISMATCH"));
                    }
                    (self.image_vector_for(item)?, None)
                } else if running.spec.operation == worker::OBJECTS.kind {
                    let spec = worker::OBJECTS;
                    let provider = worker::object_provider()?;
                    if running.spec.configuration
                        != format!("{}/{}/{provider}", spec.model, spec.model_version)
                    {
                        return Err(PublicError::from_code("VERSION_MISMATCH"));
                    }
                    (self.object_analysis_for(item)?, None)
                } else {
                    let engine = worker::FaceEngine::queued_detector(&running.spec.configuration)?;
                    (
                        self.face_analysis_for(item, &engine)?,
                        engine.arcface_weights().map(str::to_owned),
                    )
                };
                Ok((&item.file, analysis, weights))
            });
        let error = match outcome {
            Ok((file, analysis, weights)) => {
                let published = self.store_job_checkpoint(
                    running,
                    JobCheckpoint {
                        state: JobState::Completed,
                        completed: 1,
                        total: Some(1),
                        ..running.checkpoint
                    },
                    &analysis_changes(file, &analysis, weights.as_deref()),
                );
                if !published.as_ref().is_err_and(|error| {
                    matches!(
                        error
                            .get_ref()
                            .and_then(|cause| cause.downcast_ref::<rusqlite::Error>()),
                        Some(rusqlite::Error::QueryReturnedNoRows)
                    )
                }) {
                    return published;
                }
                PublicError::from_code("REVISION_CONFLICT")
            }
            Err(error) => error,
        };
        let offline = error.code() == "SOURCE_OFFLINE";
        self.store_job_checkpoint(
            running,
            JobCheckpoint {
                state: if offline {
                    JobState::WaitingSource
                } else {
                    JobState::Failed
                },
                failed: i64::from(!offline),
                total: Some(1),
                ..running.checkpoint
            },
            &[],
        )
    }

    /// Analyse l'aperçu du fichier principal et publie pour la révision lue.
    /// La valeur de retour est le nombre de régions publiées.
    pub fn analyze_objects(&self, photo_id: &str) -> Result<usize, PublicError> {
        let _model = self.interactive_model()?;
        let location = self.analysis_source(photo_id)?;
        let file = &location.file;
        let analysis = self.object_analysis_for(&location)?;
        self.publish_image_analysis(file, &analysis)?;
        // CAT-007 conserve un résultat déjà publié pour le même modèle et contenu.
        let stored = self
            .stored_image_analysis(file, worker::OBJECTS)?
            .ok_or_else(internal)?;
        let regions: Vec<IgnoredAny> =
            serde_json::from_str(&stored.payload_json).map_err(|_| internal())?;
        Ok(regions.len())
    }

    fn object_analysis_for(&self, location: &GalleryOriginal) -> Result<Analysis, PublicError> {
        match self.stored_image_analysis(&location.file, worker::OBJECTS)? {
            Some(stored) => Ok(stored),
            None => self
                .infer_image(location, worker::OBJECTS)?
                .into_object_analysis()
                .map_err(worker::preview_worker_error),
        }
    }

    /// Encode le fichier principal avec SigLIP 2 et conserve un vecteur par contenu et modèle.
    pub fn encode_image(&self, photo_id: &str) -> Result<(), PublicError> {
        // Un seul modèle d'image chargé à la fois pour ce profil.
        let _model = self.interactive_model()?;
        let location = self.analysis_source(photo_id)?;
        let analysis = self.image_vector_for(&location)?;
        self.publish_image_analysis(&location.file, &analysis)
    }

    fn image_vector_for(&self, location: &GalleryOriginal) -> Result<Analysis, PublicError> {
        let spec = worker::IMAGE_VECTOR;
        match self.stored_image_analysis(&location.file, spec)? {
            Some(stored) => Ok(stored),
            None => self
                .infer_image(location, spec)?
                .into_image_vector()
                .map_err(worker::preview_worker_error),
        }
    }

    fn analysis_source(&self, photo_id: &str) -> Result<GalleryOriginal, PublicError> {
        self.reader()
            .map_err(|_| internal())?
            .gallery_original(photo_id)
            .map_err(|_| internal())?
            .ok_or_else(|| PublicError::from_code("INVALID_REQUEST"))
    }

    fn infer_image<'a>(
        &self,
        location: &'a GalleryOriginal,
        spec: worker::AnalysisSpec<'a>,
    ) -> Result<worker::PhotoResult<'a>, PublicError> {
        let preview = self.analysis_preview(location)?;
        worker::infer_preview(photo_revision(&location.file), spec, preview)
    }

    fn analysis_preview(&self, location: &GalleryOriginal) -> Result<Vec<u8>, PublicError> {
        self.render_snapshot(location, DisplaySize::Preview)
            .map_err(|error| {
                PublicError::from_code(match error.kind() {
                    io::ErrorKind::PermissionDenied => "UNSAFE_DESTINATION",
                    io::ErrorKind::NotFound => "SOURCE_OFFLINE",
                    _ if error
                        .get_ref()
                        .and_then(|cause| cause.downcast_ref::<DecodeError>())
                        == Some(&DecodeError::InvalidImage) =>
                    {
                        "PREVIEW_UNREADABLE"
                    }
                    _ => "INTERNAL_ERROR",
                })
            })
    }

    fn publish_image_analysis(
        &self,
        file: &FileLocation,
        analysis: &Analysis,
    ) -> Result<(), PublicError> {
        self.publish_analysis_changes(&[CatalogChange::PublishAnalysis { file, analysis }])
    }

    fn publish_analysis_changes(&self, changes: &[CatalogChange<'_>]) -> Result<(), PublicError> {
        // Ne pas tenir le verrou d'écriture du catalogue pendant l'inférence.
        let registry = self.registry.lock().map_err(|_| internal())?;
        let _destination = registry
            .application_root(&self.profile)
            .map_err(|_| PublicError::from_code("UNSAFE_DESTINATION"))?;
        let mut writer =
            CatalogWriter::configure(self.storage.open_writer().map_err(|_| internal())?)
                .map_err(|_| internal())?;
        writer.apply_changes(changes).map_err(|error| match error {
            rusqlite::Error::QueryReturnedNoRows => PublicError::from_code("REVISION_CONFLICT"),
            _ => internal(),
        })
    }

    fn stored_image_analysis(
        &self,
        file: &FileLocation,
        spec: worker::AnalysisSpec<'_>,
    ) -> Result<Option<Analysis>, PublicError> {
        self.reader()
            .map_err(|_| internal())?
            .analysis_for_content(&file.content_id, spec.kind, spec.model, spec.model_version)
            .map_err(|_| internal())
    }
}

fn photo_revision(file: &FileLocation) -> worker::PhotoRevision<'_> {
    worker::PhotoRevision {
        file_id: &file.file_id,
        photo_id: &file.photo_id,
        file_revision: file.revision,
        content_id: &file.content_id,
    }
}

fn analysis_changes<'a>(
    file: &'a FileLocation,
    analysis: &'a Analysis,
    weights: Option<&'a str>,
) -> Vec<CatalogChange<'a>> {
    let mut changes = vec![CatalogChange::PublishAnalysis { file, analysis }];
    if let Some(weights) = weights {
        changes.push(CatalogChange::QueueArcface {
            file,
            detector: &analysis.model_version,
            weights,
        });
    }
    changes
}
