use crate::PublicError;

#[cfg(windows)]
mod windows;

mod batches;
mod faces;
mod objects;
mod protocol;
pub mod scheduler;
mod transport;
mod vectors;

pub use batches::{
    photo_batches, AnalysisSpec, PhotoBatch, PhotoInput, PhotoResult, PhotoRevision,
    MAX_PHOTOS_PER_BATCH,
};
pub(crate) use faces::FaceEngine;
pub use faces::{FaceDetections, ViewerFaceDetections, FACES};
pub use objects::{ObjectRegions, OBJECTS};
pub use protocol::{
    Capabilities, InferenceBatch, InferenceInput, InferenceItem, InferenceResults, Model,
    RemoteError, WorkerError,
};
use std::time::Duration;
pub use transport::WorkerRequest;
#[cfg(test)]
pub(crate) use transport::SFACE_TEST_FRAMES;
pub use vectors::IMAGE_VECTOR;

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

pub(crate) fn object_provider() -> Result<&'static str, PublicError> {
    #[cfg(windows)]
    if let Some(dir) = installed_runtime() {
        let provider = std::fs::read_to_string(dir.join("provider.txt"))
            .map_err(|_| PublicError::from_code("INTERNAL_ERROR"))?;
        return match provider.trim() {
            "CPUExecutionProvider" => Ok("CPUExecutionProvider"),
            "DmlExecutionProvider" => Ok("DmlExecutionProvider"),
            _ => Err(PublicError::from_code("VERSION_MISMATCH")),
        };
    }
    Err(PublicError::from_code("INTERNAL_ERROR"))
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
pub(crate) fn preview_worker_error(error: WorkerError) -> PublicError {
    PublicError::from_code(match error {
        WorkerError::VersionMismatch => "VERSION_MISMATCH",
        WorkerError::Remote(ref error) => &error.code,
        _ => "INTERNAL_ERROR",
    })
}

#[cfg(windows)]
fn check_face_runtime(runtime: &std::path::Path) -> Result<(), PublicError> {
    for (relative, missing) in [
        ("python.exe", "FACE_RUNTIME_MISSING"),
        ("yunet/model.onnx", "YUNET_WEIGHTS_MISSING"),
    ] {
        match runtime.join(relative).metadata() {
            Ok(metadata) if metadata.is_file() => {}
            Ok(_) => return Err(PublicError::from_code(missing)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(PublicError::from_code(missing));
            }
            Err(_) => return Err(PublicError::from_code("UNSAFE_DESTINATION")),
        }
    }
    Ok(())
}

/// Send a single oriented preview without passing any source path to Python.
#[cfg(windows)]
pub(crate) fn infer_preview<'a>(
    revision: PhotoRevision<'a>,
    spec: AnalysisSpec<'a>,
    preview: Vec<u8>,
) -> Result<PhotoResult<'a>, PublicError> {
    const MAX_PREVIEW_BYTES: usize = 8 * 1024 * 1024;
    if preview.is_empty() || preview.len() > MAX_PREVIEW_BYTES {
        return Err(PublicError::from_code("INVALID_REQUEST"));
    }
    let mode = match spec {
        OBJECTS => "--rt-detr-preview",
        IMAGE_VECTOR => "--siglip2-preview",
        FACES => "--yunet-preview",
        _ if spec.kind == FACES.kind
            && faces::supported_detector(spec.model, spec.model_version)
            && spec.model == "scrfd" =>
        {
            "--scrfd-preview"
        }
        _ => return Err(PublicError::from_code("INVALID_REQUEST")),
    };
    let runtime =
        installed_runtime().ok_or_else(|| PublicError::from_code("UNSAFE_DESTINATION"))?;
    if spec == FACES {
        check_face_runtime(&runtime)?;
    }
    let token = uuid::Uuid::new_v4();
    let reference = token.to_string();
    let inputs = [PhotoInput {
        revision,
        input_ref: &reference,
    }];
    let batch = photo_batches(&inputs, spec, std::num::NonZeroUsize::MIN)
        .map_err(preview_worker_error)?
        .next()
        .ok_or_else(|| PublicError::from_code("INTERNAL_ERROR"))?;
    let session = windows::start_preview(&runtime, mode, token, preview)?;
    let devices = &session.capabilities().devices;
    if (spec == IMAGE_VECTOR && devices != &["CPUExecutionProvider"])
        || (spec.kind == FACES.kind && devices != &["cpu"])
    {
        return Err(PublicError::from_code("VERSION_MISMATCH"));
    }
    if spec.model == "scrfd"
        && !session
            .capabilities()
            .models
            .iter()
            .any(|m| m.model == spec.model && m.model_version == spec.model_version)
    {
        return Err(PublicError::from_code("VERSION_MISMATCH"));
    }
    #[cfg(test)]
    let inference_started = std::time::Instant::now();
    let result = session
        .infer_photo_batch(batch, Duration::from_secs(60))
        .map_err(preview_worker_error)?
        .into_iter()
        .next()
        .ok_or_else(|| PublicError::from_code("INTERNAL_ERROR"))?;
    #[cfg(test)]
    if spec == FACES {
        eprintln!(
            "yunet_inference_request_us={}",
            inference_started.elapsed().as_micros()
        );
    }
    Ok(PhotoResult {
        revision,
        analysis: spec,
        output: result.output,
    })
}

#[cfg(windows)]
pub(crate) fn has_sface_runtime() -> bool {
    installed_runtime().is_some_and(|root| {
        root.join("sface/model.onnx").is_file()
            && root.join("worker/faces/stdio_encoder.py").is_file()
    })
}

#[cfg(windows)]
pub(crate) fn encode_sface_region(
    preview: Vec<u8>,
    region: &photo_finder_catalog::PendingFaceRegion,
) -> Result<[f32; 128], PublicError> {
    let output = encode_region(preview, region, "--sface-preview", "sface", "2021dec")?;
    embedding_values(output)
}

#[cfg(windows)]
pub(crate) fn encode_arcface_region(
    preview: Vec<u8>,
    region: &photo_finder_catalog::PendingFaceRegion,
    weights: &str,
) -> Result<[f32; 512], PublicError> {
    let output = encode_region(preview, region, "--arcface-preview", "arcface", weights)?;
    if output.get("weights_sha256").and_then(|v| v.as_str()) != Some(weights)
        || output.get("alignment_version").and_then(|v| v.as_str())
            != Some(photo_finder_catalog::ARCFACE_ALIGNMENT)
    {
        return Err(PublicError::from_code("VERSION_MISMATCH"));
    }
    embedding_values(output)
}

#[cfg(windows)]
fn encode_region(
    preview: Vec<u8>,
    region: &photo_finder_catalog::PendingFaceRegion,
    mode: &str,
    model: &str,
    model_version: &str,
) -> Result<serde_json::Map<String, serde_json::Value>, PublicError> {
    let runtime =
        installed_runtime().ok_or_else(|| PublicError::from_code("UNSAFE_DESTINATION"))?;
    let token = uuid::Uuid::new_v4();
    let reference = token.to_string();
    let regions = std::collections::BTreeMap::from([(&region.face_id, region.landmarks)]);
    let invalid = || PublicError::from_code("INTERNAL_ERROR");
    let mut prelude = serde_json::to_vec(&regions).map_err(|_| invalid())?;
    prelude.push(b'\n');
    let session = windows::start_preview_with_prelude(&runtime, mode, token, preview, &prelude)?;
    if session.capabilities().devices != ["cpu"]
        || !session
            .capabilities()
            .models
            .iter()
            .any(|m| m.model == model && m.model_version == model_version)
    {
        return Err(PublicError::from_code("VERSION_MISMATCH"));
    }
    let batch = InferenceBatch {
        model,
        model_version,
        items: &[InferenceItem {
            item_id: &region.face_id,
            input: InferenceInput::InputRef(&reference),
        }],
    };
    let mut replies = session
        .infer(&batch, None, Duration::from_secs(60))
        .and_then(WorkerRequest::wait_items)
        .map_err(preview_worker_error)?;
    replies
        .remove(&region.face_id)
        .ok_or_else(invalid)?
        .map_err(preview_worker_error)
}

#[cfg(windows)]
fn embedding_values<const N: usize>(
    mut output: serde_json::Map<String, serde_json::Value>,
) -> Result<[f32; N], PublicError> {
    let invalid = || PublicError::from_code("INTERNAL_ERROR");
    let vector: Vec<f32> = serde_json::from_value(output.remove("embedding").ok_or_else(invalid)?)
        .map_err(|_| invalid())?;
    if vector.iter().any(|v| !v.is_finite()) || vector.iter().all(|v| *v == 0.0) {
        return Err(invalid());
    }
    vector.try_into().map_err(|_| invalid())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_missing_face_runtime_and_weights() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        assert_eq!(
            check_face_runtime(&root).unwrap_err().code(),
            "FACE_RUNTIME_MISSING"
        );
        std::fs::create_dir(&root).unwrap();
        std::fs::write(root.join("python.exe"), []).unwrap();
        assert_eq!(
            check_face_runtime(&root).unwrap_err().code(),
            "YUNET_WEIGHTS_MISSING"
        );
        std::fs::create_dir(root.join("yunet")).unwrap();
        std::fs::write(root.join("yunet/model.onnx"), []).unwrap();
        assert!(check_face_runtime(&root).is_ok());
        std::fs::remove_dir_all(root).unwrap();
    }
}

pub mod recovery;
#[cfg(windows)]
pub use windows::exiftool::{check_metadata_worker, extract_metadata};
