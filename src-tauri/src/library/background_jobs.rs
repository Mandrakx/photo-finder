use super::{denied, profile_schedule::FaceWaitCondition, FaceScheduleWait, Library};
use crate::background_policy::BackgroundDecision;
use crate::worker::scheduler::BatchWait;
use crate::worker::scheduler::{BackgroundDispatcher, BackgroundWake, DispatchStep};
use chrono::NaiveDateTime;
use photo_finder_catalog::{
    CatalogChange, CatalogWriter, JobCheckpoint, JobSpec, JobState, StoredJob,
};
use std::{io, num::NonZeroU16};

pub(super) enum BackgroundWork {
    Job(StoredJob),
    GroupUnknownFaces,
}

#[derive(Clone)]
pub(super) struct DispatchedWait {
    checkpoint: Option<(String, i64)>,
    decision: BackgroundDecision,
}

impl Library {
    pub fn dispatched_job_wait(&self) -> io::Result<Option<FaceScheduleWait>> {
        let Some(wait) = self.dispatched_wait.lock().unwrap().clone() else {
            return Ok(None);
        };
        let Some((job_id, sequence)) = wait.checkpoint else {
            return Ok(None);
        };
        let job = self.reader()?.job(&job_id).map_err(io::Error::other)?;
        Ok(job
            .filter(|job| job.sequence == sequence && job.checkpoint.state == JobState::Queued)
            .and_then(|_| FaceWaitCondition::from_decision(wait.decision))
            .map(|condition| FaceScheduleWait {
                condition,
                job_ids: vec![job_id],
            }))
    }

    pub fn unknown_group_wait(&self) -> Option<FaceWaitCondition> {
        let wait = self.dispatched_wait.lock().unwrap();
        let group = wait.as_ref().filter(|wait| wait.checkpoint.is_none())?;
        FaceWaitCondition::from_decision(group.decision)
    }

    pub fn set_open_photo(&self, photo_id: Option<String>) {
        *self.open_photo.lock().unwrap() = photo_id;
        if let Some(wake) = &self.face_import_wake {
            wake.notify();
        }
    }

    pub(super) fn recover_background_jobs(&self) -> io::Result<()> {
        let mut reader = self.reader()?;
        if !reader
            .jobs_by_state(JobState::Running, None, NonZeroU16::MIN)
            .map_err(io::Error::other)?
            .is_empty()
        {
            self.write_background_jobs(CatalogWriter::recover_interrupted_jobs)?;
        }
        Ok(())
    }

    /// Notify the consumer only after the new request is visible in SQLite.
    pub fn enqueue_background_job(
        &self,
        job: &JobSpec,
        wake: &BackgroundWake,
    ) -> io::Result<StoredJob> {
        let stored = self.write_background_jobs(|writer| writer.enqueue_job(job))?;
        wake.notify();
        Ok(stored)
    }

    pub fn pause_face_job(&self, job_id: &str) -> io::Result<Option<StoredJob>> {
        self.write_background_jobs(|writer| {
            Ok(writer.pause_face_job(job_id)?.map(|(job, changed)| {
                if changed {
                    (self.publish_job)(&job);
                    if let Some(wake) = &self.face_import_wake {
                        wake.notify();
                    }
                }
                job
            }))
        })
    }

    pub(super) fn claim_face_batch(&self, job: &StoredJob) -> io::Result<Option<StoredJob>> {
        use rusqlite::OptionalExtension;
        self.write_background_jobs(|writer| {
            // A pause after selection invalidates this sequence. Select again.
            writer
                .checkpoint_job(
                    &job.spec.job_id,
                    job.sequence,
                    JobCheckpoint {
                        state: JobState::Running,
                        ..job.checkpoint
                    },
                    &[],
                )
                .optional()
        })
    }

    pub fn run_scheduled_job_now(&self, job_id: &str) -> io::Result<Option<StoredJob>> {
        let sequence = self
            .dispatched_wait
            .lock()
            .unwrap()
            .as_ref()
            .and_then(|wait| wait.checkpoint.as_ref())
            .filter(|(id, _)| id == job_id)
            .map(|(_, sequence)| *sequence);
        self.grant_scheduled_job(job_id, sequence)
    }

    fn grant_scheduled_job(
        &self,
        job_id: &str,
        sequence: Option<i64>,
    ) -> io::Result<Option<StoredJob>> {
        let job =
            self.write_background_jobs(|writer| writer.grant_scheduled_job(job_id, sequence))?;
        if job.is_some() {
            if let Some(wake) = &self.face_import_wake {
                wake.notify();
            }
        }
        Ok(job)
    }

    pub fn resume_face_job(&self, job_id: &str) -> io::Result<Option<StoredJob>> {
        let resumed = self.write_background_jobs(|writer| {
            let resumed = writer.resume_face_job(job_id)?;
            if let Some(job) = &resumed {
                (self.publish_job)(job);
            }
            Ok(resumed)
        })?;
        if resumed.is_some() {
            if let Some(wake) = &self.face_import_wake {
                wake.notify();
            }
        }
        Ok(resumed)
    }

    pub fn enqueue_imported_face_jobs(&self, wake: &BackgroundWake) -> io::Result<()> {
        let sources = self
            .reader()?
            .registered_local_source_ids()
            .map_err(io::Error::other)?;
        for source in sources {
            if wake.is_stopped() {
                break;
            }
            self.enqueue_source_face_jobs(&source, wake)?;
        }
        Ok(())
    }

    pub(super) fn enqueue_source_face_jobs(
        &self,
        source: &str,
        wake: &BackgroundWake,
    ) -> io::Result<()> {
        if wake.is_stopped() {
            return Ok(());
        }
        let config_error = |error: crate::PublicError| io::Error::other(error.code());
        let engine = crate::worker::FaceEngine::from_profile(&self.profile).map_err(config_error)?;
        let spec = engine.detector().map_err(config_error)?;
        if let Some(weights) = engine.arcface_weights() {
            let queued = self.write_background_jobs(|writer| {
                writer.enqueue_cached_arcface(source, spec.model_version, weights)
            })?;
            if queued > 0 {
                wake.notify();
            }
        }
        let size = NonZeroU16::new(64).unwrap();
        let mut after = None;
        while !wake.is_stopped() {
            after = self.enqueue_missing_face_page(source, after.as_deref(), size, wake)?;
            if after.is_none() {
                break;
            }
        }
        Ok(())
    }

    pub fn enqueue_missing_face_page(
        &self,
        source: &str,
        after: Option<&str>,
        size: NonZeroU16,
        wake: &BackgroundWake,
    ) -> io::Result<Option<String>> {
        let config_error = |error: crate::PublicError| io::Error::other(error.code());
        let engine = crate::worker::FaceEngine::from_profile(&self.profile).map_err(config_error)?;
        let spec = engine.detector().map_err(config_error)?;
        let last = self.write_background_jobs(|writer| {
            let (last, queued) = writer.enqueue_missing_face_page(
                source,
                spec.model,
                spec.model_version,
                &engine.detection_configuration(spec),
                after,
                size,
            )?;
            // The page is committed. Publish before another writer can claim a job.
            for job in &queued {
                (self.publish_job)(job);
            }
            Ok(last)
        })?;
        if last.is_some() {
            wake.notify();
        }
        Ok(last)
    }

    /// The sequence binds a publication to the state observed by this consumer.
    pub fn checkpoint_background_job(
        &self,
        job: &StoredJob,
        checkpoint: JobCheckpoint,
        changes: &[CatalogChange<'_>],
    ) -> io::Result<StoredJob> {
        let stored = self.store_job_checkpoint(job, checkpoint, changes)?;
        (self.publish_job)(&stored);
        Ok(stored)
    }

    pub(super) fn store_job_checkpoint(
        &self,
        job: &StoredJob,
        checkpoint: JobCheckpoint,
        changes: &[CatalogChange<'_>],
    ) -> io::Result<StoredJob> {
        self.write_background_jobs(|writer| {
            writer.checkpoint_job(&job.spec.job_id, job.sequence, checkpoint, changes)
        })
    }

    /// Run the library's single consumer for the supplied operation. Each callback
    /// admits and processes at most one batch, then checkpoints it before returning
    /// NextBatch. SQLite snapshots and the writer lock are released during work.
    pub fn dispatch_background_jobs(
        &self,
        dispatcher: BackgroundDispatcher,
        operation: &str,
        local_now: impl FnMut() -> NaiveDateTime,
        mut batch: impl FnMut(NaiveDateTime, StoredJob) -> io::Result<DispatchStep>,
    ) -> io::Result<()> {
        self.dispatch_selected_jobs(
            dispatcher,
            local_now,
            |reader| Ok(self.select_job(reader, operation)?.map(BackgroundWork::Job)),
            |now, work| match work {
                BackgroundWork::Job(job) => batch(now, job),
                BackgroundWork::GroupUnknownFaces => unreachable!(),
            },
        )
    }

    pub(super) fn select_job(
        &self,
        reader: &mut photo_finder_catalog::CatalogReader,
        operation: &str,
    ) -> rusqlite::Result<Option<StoredJob>> {
        if operation == crate::worker::FACES.kind {
            if let Some(id) = self.open_photo.lock().unwrap().clone() {
                return reader.next_face_job_for_open_photo(&id);
            }
        }
        reader.next_background_job(operation)
    }

    pub(super) fn dispatch_selected_jobs(
        &self,
        dispatcher: BackgroundDispatcher,
        local_now: impl FnMut() -> NaiveDateTime,
        mut select: impl FnMut(
            &mut photo_finder_catalog::CatalogReader,
        ) -> rusqlite::Result<Option<BackgroundWork>>,
        mut batch: impl FnMut(NaiveDateTime, BackgroundWork) -> io::Result<DispatchStep>,
    ) -> io::Result<()> {
        let _consumer = self
            .background_consumer
            .try_lock()
            .map_err(|error| match error {
                std::sync::TryLockError::WouldBlock => io::ErrorKind::WouldBlock.into(),
                std::sync::TryLockError::Poisoned(_) => {
                    io::Error::other("Répartiteur indisponible.")
                }
            })?;
        let mut reader = self.reader()?;
        let result = dispatcher.run(local_now, |now| {
            let Some(job) = select(&mut reader).map_err(io::Error::other)? else {
                *self.dispatched_wait.lock().unwrap() = None;
                return Ok(DispatchStep::Idle);
            };
            let checkpoint = match &job {
                BackgroundWork::Job(job) => Some((job.spec.job_id.clone(), job.sequence)),
                BackgroundWork::GroupUnknownFaces => None,
            };
            let step = batch(now, job)?;
            *self.dispatched_wait.lock().unwrap() = match step {
                DispatchStep::Waiting(BatchWait::Policy(decision)) => Some(DispatchedWait {
                    checkpoint,
                    decision,
                }),
                _ => None,
            };
            Ok(step)
        });
        *self.dispatched_wait.lock().unwrap() = None;
        result
    }

    #[cfg(all(windows, any(test, feature = "webview-face-job-qualification")))]
    pub fn dispatch_qualification_cuda_jobs(
        &self,
        dispatcher: BackgroundDispatcher,
        python: &std::path::Path,
    ) -> io::Result<()> {
        self.dispatch_qualification_cuda_jobs_at(dispatcher, python, || {
            chrono::Local::now().naive_local()
        })
    }

    #[cfg(all(windows, any(test, feature = "webview-face-job-qualification")))]
    fn dispatch_qualification_cuda_jobs_at(
        &self,
        dispatcher: BackgroundDispatcher,
        python: &std::path::Path,
        local_now: impl FnMut() -> NaiveDateTime,
    ) -> io::Result<()> {
        use crate::background_policy::ComputeBackend;
        use crate::worker::scheduler::RestSampler;

        const CUDA_CHECK: &str = r#"
import torch
matrix = torch.ones((1024, 1024), device="cuda:0")
begin = torch.cuda.Event(enable_timing=True)
end = torch.cuda.Event(enable_timing=True)
begin.record()
product = matrix @ matrix
end.record()
end.synchronize()
print(f"cuda_matmul_ms={begin.elapsed_time(end):.3f}", flush=True)
assert product.is_cuda and (product == 1024).all().item()
"#;

        let mut sampler = RestSampler::default();
        self.dispatch_background_jobs(dispatcher, "synthetic-cuda", local_now, |now, job| {
            if !job.run_now {
                let wait = self.with_background_policy(|policy| {
                    sampler.wait_for_backend(policy, now, ComputeBackend::Gpu)
                })?;
                if let Some(wait) = wait {
                    return Ok(DispatchStep::Waiting(wait));
                }
            }
            let running = self.checkpoint_background_job(
                &job,
                JobCheckpoint {
                    state: JobState::Running,
                    ..job.checkpoint
                },
                &[],
            )?;
            let result = std::process::Command::new(python)
                .args(["-B", "-c", CUDA_CHECK])
                .status()
                .and_then(|status| {
                    if status.success() {
                        Ok(())
                    } else {
                        Err(io::Error::other("CUDA qualification failed."))
                    }
                });
            let succeeded = result.is_ok();
            self.checkpoint_background_job(
                &running,
                JobCheckpoint {
                    state: if succeeded {
                        JobState::Completed
                    } else {
                        JobState::Failed
                    },
                    completed: i64::from(succeeded),
                    failed: i64::from(!succeeded),
                    total: Some(1),
                    ..running.checkpoint
                },
                &[],
            )?;
            result?;
            sampler = RestSampler::default();
            Ok(DispatchStep::NextBatch)
        })
    }

    pub(super) fn write_background_jobs<T>(
        &self,
        write: impl FnOnce(&mut CatalogWriter) -> rusqlite::Result<T>,
    ) -> io::Result<T> {
        let registry = self
            .registry
            .lock()
            .map_err(|_| io::Error::other("Catalogue indisponible."))?;
        let _destination = registry.application_root(&self.profile).map_err(denied)?;
        let mut writer =
            CatalogWriter::configure(self.storage.open_writer().map_err(io::Error::other)?)
                .map_err(io::Error::other)?;
        write(&mut writer).map_err(io::Error::other)
    }
}

#[cfg(test)]
#[path = "background_jobs/tests.rs"]
mod tests;
