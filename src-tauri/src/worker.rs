use crate::PublicError;

#[cfg(windows)]
mod windows;

mod batches;
mod protocol;
pub mod scheduler;
mod transport;

pub use batches::{
    photo_batches, AnalysisSpec, PhotoBatch, PhotoInput, PhotoResult, PhotoRevision,
    MAX_PHOTOS_PER_BATCH,
};
pub use protocol::{
    Capabilities, InferenceBatch, InferenceInput, InferenceItem, InferenceResults, Model,
    RemoteError, WorkerError,
};
use std::time::Duration;
pub use transport::WorkerRequest;

pub struct WorkerSession {
    #[cfg(windows)]
    _child: windows::Child,
    transport: transport::Transport,
    capabilities: Capabilities,
}

impl WorkerSession {
    pub fn capabilities(&self) -> &Capabilities {
        &self.capabilities
    }

    /// The caller supplies the model manifest's expected dimension for vector outputs.
    pub fn infer(
        &self,
        batch: &InferenceBatch<'_>,
        dimension: Option<usize>,
        timeout: Duration,
    ) -> Result<WorkerRequest, WorkerError> {
        if !self
            .capabilities
            .models
            .iter()
            .any(|m| m.model == batch.model && m.model_version == batch.model_version)
        {
            return Err(WorkerError::InvalidRequest);
        }
        self.transport.infer(batch, dimension, timeout)
    }

    /// Revoke the request, including results already in flight in the worker.
    pub fn cancel(&self, id: &str) {
        self.transport.cancel(id);
    }
}

/// Only the runtime installed next to this executable is eligible.
pub fn start_worker() -> Result<WorkerSession, PublicError> {
    #[cfg(windows)]
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|p| p.join("worker-runtime")))
    {
        return windows::start(&dir);
    }
    Err(PublicError::from_code("UNSAFE_DESTINATION"))
}

pub mod recovery;
#[cfg(windows)]
pub use windows::exiftool::extract_metadata;
