#[cfg(windows)]
use super::{photo_batches, PhotoInput, PhotoRevision};
use super::{AnalysisSpec, PhotoResult, WorkerError};
#[cfg(windows)]
use crate::PublicError;
use photo_finder_catalog::Analysis;
use serde::{Deserialize, Serialize};
#[cfg(windows)]
use std::{num::NonZeroUsize, time::Duration};
use uuid::Uuid;

pub const OBJECTS: AnalysisSpec<'static> = AnalysisSpec {
    kind: "objects",
    model: "rt-detr-r50vd",
    model_version: "b5266597ef253407995497df94da34f244bbec05",
    vector_dimension: None,
};

#[cfg(windows)]
pub(crate) fn object_worker_error(error: WorkerError) -> PublicError {
    PublicError::from_code(match error {
        WorkerError::VersionMismatch => "VERSION_MISMATCH",
        WorkerError::Remote(ref error) => &error.code,
        _ => "INTERNAL_ERROR",
    })
}

#[cfg(windows)]
pub(crate) fn infer_objects(
    revision: PhotoRevision<'_>,
    preview: Vec<u8>,
) -> Result<Analysis, PublicError> {
    const MAX_PREVIEW_BYTES: usize = 8 * 1024 * 1024;
    if preview.is_empty() || preview.len() > MAX_PREVIEW_BYTES {
        return Err(PublicError::from_code("INVALID_REQUEST"));
    }
    let runtime =
        super::installed_runtime().ok_or_else(|| PublicError::from_code("UNSAFE_DESTINATION"))?;
    let token = Uuid::new_v4();
    let reference = token.to_string();
    let photos = [PhotoInput {
        revision,
        input_ref: &reference,
    }];
    let batch = photo_batches(&photos, OBJECTS, NonZeroUsize::MIN)
        .map_err(object_worker_error)?
        .next()
        .ok_or_else(|| PublicError::from_code("INTERNAL_ERROR"))?;
    let session = super::windows::start_object_preview(&runtime, token, preview)?;
    let result = session
        .infer_photo_batch(batch, Duration::from_secs(60))
        .map_err(object_worker_error)?
        .into_iter()
        .next()
        .ok_or_else(|| PublicError::from_code("INTERNAL_ERROR"))?;
    result.into_object_analysis().map_err(object_worker_error)
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Region {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    score: f64,
    class_id: u8,
    label_fr: String,
}

impl Region {
    fn is_valid(&self) -> bool {
        let unit = 0.0..=1.0;
        [self.x, self.y, self.width, self.height, self.score]
            .iter()
            .all(|value| unit.contains(value))
            && self.width > 0.0
            && self.height > 0.0
            && self.x + self.width <= 1.0 + 1e-9
            && self.y + self.height <= 1.0 + 1e-9
            && self.class_id < 80
            && !self.label_fr.trim().is_empty()
    }
}

#[derive(Serialize)]
struct PublishedRegion<'a> {
    #[serde(flatten)]
    region: Region,
    model_id: &'a str,
    model_version: &'a str,
    content_id: &'a str,
}

impl PhotoResult<'_> {
    /// Validate RT-DETR regions and bind them to the host's catalog revision.
    /// The caller publishes against the same file snapshot via CAT-007.
    pub fn into_object_analysis(self) -> Result<Analysis, WorkerError> {
        let spec = self.analysis;
        if spec != OBJECTS {
            return Err(WorkerError::InvalidRequest);
        }
        let mut output = self.output?;
        let data = output.remove("regions").ok_or(WorkerError::InvalidReply)?;
        let regions: Vec<Region> =
            serde_json::from_value(data).map_err(|_| WorkerError::InvalidReply)?;
        if !output.is_empty() || !regions.iter().all(Region::is_valid) {
            return Err(WorkerError::InvalidReply);
        }
        let content_id = self.revision.content_id;
        let published: Vec<_> = regions
            .into_iter()
            .map(|region| PublishedRegion {
                region,
                model_id: spec.model,
                model_version: spec.model_version,
                content_id,
            })
            .collect();
        Ok(Analysis {
            analysis_id: Uuid::new_v4().to_string(),
            content_id: content_id.into(),
            kind: spec.kind.into(),
            model_id: spec.model.into(),
            model_version: spec.model_version.into(),
            payload_json: serde_json::to_string(&published)
                .map_err(|_| WorkerError::InvalidReply)?,
        })
    }
}
