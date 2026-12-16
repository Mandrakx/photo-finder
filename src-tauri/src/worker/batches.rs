//! One scheduling unit of image inference. Catalog identities remain in Rust.
use super::protocol::{token, ItemReplies, MAX_FRAME};
use super::{InferenceBatch, InferenceInput, InferenceItem, WorkerError, WorkerSession};
use serde_json::{Map, Value};
use std::num::NonZeroUsize;
use std::time::Duration;

pub const MAX_PHOTOS_PER_BATCH: usize = 32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PhotoRevision<'a> {
    pub photo_id: &'a str,
    pub file_id: &'a str,
    pub content_id: &'a str,
    pub file_revision: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PhotoInput<'a> {
    pub revision: PhotoRevision<'a>,
    pub input_ref: &'a str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AnalysisSpec<'a> {
    pub kind: &'a str,
    pub model: &'a str,
    pub model_version: &'a str,
    pub vector_dimension: Option<usize>,
}

#[derive(Debug)]
pub struct PhotoResult<'a> {
    pub revision: PhotoRevision<'a>,
    pub analysis: AnalysisSpec<'a>,
    pub output: Result<Map<String, Value>, WorkerError>,
}

#[derive(Clone, Copy)]
pub struct PhotoBatch<'a> {
    analysis: AnalysisSpec<'a>,
    photos: &'a [PhotoInput<'a>],
}

impl<'a> PhotoBatch<'a> {
    pub fn analysis(&self) -> AnalysisSpec<'a> {
        self.analysis
    }

    pub fn photos(&self) -> &'a [PhotoInput<'a>] {
        self.photos
    }

    fn execute(
        self,
        submit: impl FnOnce(&InferenceBatch<'_>) -> Result<ItemReplies, WorkerError>,
    ) -> Result<Vec<PhotoResult<'a>>, WorkerError> {
        let mut results = Vec::with_capacity(self.photos.len());
        let mut valid = Vec::new();
        for (index, photo) in self.photos.iter().enumerate() {
            results.push(PhotoResult {
                revision: photo.revision,
                analysis: self.analysis,
                output: Err(WorkerError::InvalidRequest),
            });
            if photo.revision.file_revision > 0
                && !photo.revision.photo_id.is_empty()
                && !photo.revision.file_id.is_empty()
                && !photo.revision.content_id.is_empty()
                && token(photo.input_ref)
            {
                valid.push((index, index.to_string(), photo.input_ref));
            }
        }
        if valid.is_empty() {
            return Ok(results);
        }
        let items: Vec<_> = valid
            .iter()
            .map(|(_, id, reference)| InferenceItem {
                item_id: id,
                input: InferenceInput::InputRef(reference),
            })
            .collect();
        let mut replies = submit(&InferenceBatch {
            model: self.analysis.model,
            model_version: self.analysis.model_version,
            items: &items,
        })?;
        for (index, id, _) in valid {
            results[index].output = replies.remove(&id).ok_or(WorkerError::InvalidReply)?;
        }
        if !replies.is_empty() {
            return Err(WorkerError::InvalidReply);
        }
        Ok(results)
    }
}

/// Partition once without buffering images. The caller chooses when to submit each batch.
pub fn photo_batches<'a>(
    photos: &'a [PhotoInput<'a>],
    analysis: AnalysisSpec<'a>,
    limit: NonZeroUsize,
) -> Result<impl ExactSizeIterator<Item = PhotoBatch<'a>>, WorkerError> {
    if analysis.kind.is_empty()
        || !token(analysis.model)
        || !token(analysis.model_version)
        || analysis.vector_dimension == Some(0)
    {
        return Err(WorkerError::InvalidRequest);
    }
    // Reserve room for JSON framing and long decimal float representations.
    // The transport still enforces the exact 64 KiB limit on every response.
    let bytes_per_item = analysis
        .vector_dimension
        .unwrap_or(0)
        .saturating_mul(26)
        .saturating_add(256);
    let frame_limit = ((MAX_FRAME - 256) / bytes_per_item).max(1);
    let chunk = limit.get().min(MAX_PHOTOS_PER_BATCH).min(frame_limit);
    Ok(photos
        .chunks(chunk)
        .map(move |photos| PhotoBatch { photos, analysis }))
}

impl WorkerSession {
    /// Complete one bounded batch; a scheduler may run an interactive request before the next.
    /// The catalog publisher checks the returned file revision before committing its outputs.
    pub fn infer_photo_batch<'a>(
        &self,
        batch: PhotoBatch<'a>,
        timeout: Duration,
    ) -> Result<Vec<PhotoResult<'a>>, WorkerError> {
        batch.execute(|wire| {
            self.infer(wire, batch.analysis.vector_dimension, timeout)?
                .wait_items()
        })
    }
}

#[cfg(test)]
mod tests;
