//! Reprise bornée d'un lot après saturation GPU. Une étape soumet au plus un lot.
use super::scheduler::{BatchOutcome, ScheduledBatch, WorkerScheduler};
use super::{photo_batches, AnalysisSpec, PhotoBatch, PhotoInput, PhotoResult, WorkerError};
use std::num::NonZeroUsize;
use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecoveryState {
    Ready,
    PausedGpuMemory,
    Complete,
}

/// Le consommateur enregistre résultats et avancement dans la même transaction.
/// Un échec du callback doit signifier que cette transaction n’a pas été validée.
pub struct RecoveryCheckpoint<'a> {
    pub finished: Vec<PhotoResult<'a>>,
    pub remaining: Vec<PhotoInput<'a>>,
    pub state: RecoveryState,
    pub next_limit: NonZeroUsize,
}

#[derive(Debug)]
pub enum RecoveryError<E> {
    Worker(WorkerError),
    Checkpoint(E),
}

pub struct BatchRecovery<'a> {
    analysis: AnalysisSpec<'a>,
    pending: Vec<PhotoInput<'a>>,
    limit: NonZeroUsize,
    state: RecoveryState,
    staged: Option<RecoveryCheckpoint<'a>>,
}

impl<'a> BatchRecovery<'a> {
    /// Le lot initial a déjà passé les contrôles de taille et de configuration.
    pub fn new(batch: PhotoBatch<'a>) -> Self {
        Self {
            analysis: batch.analysis(),
            pending: batch.photos().to_vec(),
            limit: NonZeroUsize::new(batch.photos().len()).expect("non-empty scheduling unit"),
            state: RecoveryState::Ready,
            staged: None,
        }
    }

    pub fn state(&self) -> RecoveryState {
        self.state
    }

    /// Une action explicite seule peut relancer une image suspendue. La limite reste à un.
    pub fn resume(&mut self) {
        if self.state == RecoveryState::PausedGpuMemory {
            self.state = RecoveryState::Ready;
        }
    }

    /// Présente au catalogue les sorties terminales une seule fois après acquittement.
    /// Après un échec d’écriture, la même transaction est représentée sans réinférence.
    pub fn process_next<E>(
        &mut self,
        worker: &WorkerScheduler,
        timeout: Duration,
        checkpoint: impl FnOnce(&RecoveryCheckpoint<'a>) -> Result<(), E>,
    ) -> Result<RecoveryState, RecoveryError<E>> {
        self.advance(|batch| worker.infer_photo_batch(batch, timeout), checkpoint)
    }

    /// Reevaluate admission before the next inference, including after a manual resume.
    /// Results already awaiting a checkpoint can be committed during a pause.
    pub fn process_scheduled<E>(
        &mut self,
        worker: &WorkerScheduler,
        request: ScheduledBatch<'_>,
        timeout: Duration,
        checkpoint: impl FnOnce(&RecoveryCheckpoint<'a>) -> Result<(), E>,
    ) -> Result<BatchOutcome<RecoveryState>, RecoveryError<E>> {
        self.advance_with(
            |batch| worker.try_infer_scheduled(batch, request, timeout),
            checkpoint,
        )
    }

    fn advance<E>(
        &mut self,
        submit: impl for<'b> FnOnce(PhotoBatch<'b>) -> Result<Vec<PhotoResult<'b>>, WorkerError>,
        checkpoint: impl FnOnce(&RecoveryCheckpoint<'a>) -> Result<(), E>,
    ) -> Result<RecoveryState, RecoveryError<E>> {
        self.advance_with(
            |batch| submit(batch).map(BatchOutcome::Finished),
            checkpoint,
        )
        .map(|outcome| match outcome {
            BatchOutcome::Finished(state) => state,
            BatchOutcome::Waiting(_) => unreachable!("immediate submission"),
        })
    }

    fn advance_with<E>(
        &mut self,
        submit: impl for<'b> FnOnce(
            PhotoBatch<'b>,
        ) -> Result<BatchOutcome<Vec<PhotoResult<'b>>>, WorkerError>,
        checkpoint: impl FnOnce(&RecoveryCheckpoint<'a>) -> Result<(), E>,
    ) -> Result<BatchOutcome<RecoveryState>, RecoveryError<E>> {
        if self.state != RecoveryState::Ready {
            return Ok(BatchOutcome::Finished(self.state));
        }
        if self.staged.is_none() {
            let batch = photo_batches(&self.pending, self.analysis, self.limit)
                .map_err(RecoveryError::Worker)?
                .next()
                .expect("ready recovery has pending items");
            let count = batch.photos().len();
            let results = match submit(batch).map_err(RecoveryError::Worker)? {
                BatchOutcome::Finished(results) => results,
                BatchOutcome::Waiting(reason) => return Ok(BatchOutcome::Waiting(reason)),
            };
            if results.len() != count {
                return Err(RecoveryError::Worker(WorkerError::InvalidReply));
            }
            let mut remaining = Vec::new();
            let mut finished = Vec::new();
            for (photo, result) in self.pending[..count].iter().zip(results) {
                if result.revision != photo.revision || result.analysis != self.analysis {
                    return Err(RecoveryError::Worker(WorkerError::InvalidReply));
                }
                if matches!(&result.output, Err(WorkerError::Remote(error)) if error.code == "GPU_MEMORY")
                {
                    remaining.push(*photo);
                } else {
                    finished.push(PhotoResult {
                        revision: photo.revision,
                        analysis: self.analysis,
                        output: result.output,
                    });
                }
            }
            let saturated = !remaining.is_empty();
            remaining.extend_from_slice(&self.pending[count..]);
            let state = if saturated && count == 1 {
                RecoveryState::PausedGpuMemory
            } else if remaining.is_empty() {
                RecoveryState::Complete
            } else {
                RecoveryState::Ready
            };
            let next_limit = if saturated {
                NonZeroUsize::new((count / 2).max(1)).unwrap()
            } else {
                self.limit
            };
            self.staged = Some(RecoveryCheckpoint {
                finished,
                remaining,
                next_limit,
                state,
            });
        }
        let stage = self.staged.as_ref().unwrap();
        checkpoint(stage).map_err(RecoveryError::Checkpoint)?;
        let stage = self.staged.take().unwrap();
        self.pending = stage.remaining;
        self.limit = stage.next_limit;
        self.state = stage.state;
        Ok(BatchOutcome::Finished(self.state))
    }
}

#[cfg(test)]
mod tests;
