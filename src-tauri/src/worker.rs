use crate::PublicError;

#[cfg(windows)]
mod windows;

mod batches;
mod objects;
mod protocol;
pub mod scheduler;
mod transport;

pub use batches::{
    photo_batches, AnalysisSpec, PhotoBatch, PhotoInput, PhotoResult, PhotoRevision,
    MAX_PHOTOS_PER_BATCH,
};
pub use objects::OBJECTS;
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
    if let Some(dir) = installed_runtime() {
        return windows::start(&dir);
    }
    Err(PublicError::from_code("UNSAFE_DESTINATION"))
}

#[cfg(windows)]
fn installed_runtime() -> Option<std::path::PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|p| p.join("worker-runtime")))
}

/// Start RT-DETR for one or two UUIDs of JPEG previews already staged by the host.
/// The worker receives only these tokens and accepts them for this session.
#[cfg(windows)]
pub fn start_object_worker(tokens: &[uuid::Uuid]) -> Result<WorkerSession, PublicError> {
    if !matches!(tokens, [_] | [_, _]) || tokens.first() == tokens.get(1) {
        return Err(PublicError::from_code("INVALID_REQUEST"));
    }
    let runtime =
        installed_runtime().ok_or_else(|| PublicError::from_code("UNSAFE_DESTINATION"))?;
    windows::start_objects(&runtime, tokens)
}

#[cfg(windows)]
pub(crate) use objects::{infer_objects, object_worker_error};

pub mod recovery;
#[cfg(windows)]
pub use windows::exiftool::extract_metadata;
