use super::{AnalysisSpec, PhotoResult, WorkerError};
use photo_finder_catalog::Analysis;
use serde::{Deserialize, Serialize};

const DIMENSION: usize = 768;

pub const IMAGE_VECTOR: AnalysisSpec<'static> = AnalysisSpec {
    kind: "image_vector",
    model: "siglip2",
    model_version: "75de2d55ec2d0b4efc50b3e9ad70dba96a7b2fa2",
    vector_dimension: Some(DIMENSION),
};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ImageVector {
    model_id: String,
    revision: String,
    key: String,
    vector: Vec<f64>,
}

impl PhotoResult<'_> {
    /// Validate the SigLIP 2 payload and attach the catalog identity held by Rust.
    pub(crate) fn into_image_vector(self) -> Result<Analysis, WorkerError> {
        if self.analysis != IMAGE_VECTOR {
            return Err(WorkerError::InvalidRequest);
        }
        let payload: ImageVector = serde_json::from_value(serde_json::Value::Object(self.output?))
            .map_err(|_| WorkerError::InvalidReply)?;
        let norm = payload
            .vector
            .iter()
            .map(|value| value * value)
            .sum::<f64>()
            .sqrt();
        if payload.model_id != IMAGE_VECTOR.model
            || payload.revision != IMAGE_VECTOR.model_version
            || payload.key.len() != 64
            || !payload.key.bytes().all(|byte| byte.is_ascii_hexdigit())
            || payload.vector.len() != DIMENSION
            || !norm.is_finite()
            || (norm - 1.0).abs() > 1e-3
        {
            return Err(WorkerError::InvalidReply);
        }
        Ok(Analysis {
            analysis_id: uuid::Uuid::new_v4().to_string(),
            content_id: self.revision.content_id.into(),
            kind: IMAGE_VECTOR.kind.into(),
            model_id: payload.model_id.clone(),
            model_version: payload.revision.clone(),
            payload_json: serde_json::to_string(&payload).map_err(|_| WorkerError::InvalidReply)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worker::PhotoRevision;
    use serde_json::{json, Value};

    fn payload() -> Value {
        let mut vector = vec![0.0; DIMENSION];
        vector[0] = 1.0;
        json!({
            "model_id": IMAGE_VECTOR.model,
            "revision": IMAGE_VECTOR.model_version,
            "key": "9a".repeat(32),
            "vector": vector,
        })
    }

    fn convert(payload: Value) -> Result<Analysis, WorkerError> {
        PhotoResult {
            revision: PhotoRevision {
                file_id: "file",
                photo_id: "photo",
                content_id: "catalog-content",
                file_revision: 3,
            },
            analysis: IMAGE_VECTOR,
            output: Ok(payload.as_object().unwrap().clone()),
        }
        .into_image_vector()
    }

    #[test]
    fn binds_vector_to_catalog_content() {
        let payload = payload();
        let analysis = convert(payload.clone()).unwrap();
        assert_eq!(analysis.content_id, "catalog-content");
        assert_eq!(analysis.kind, "image_vector");
        assert_eq!(analysis.model_version, IMAGE_VECTOR.model_version);
        assert_eq!(
            serde_json::from_str::<Value>(&analysis.payload_json).unwrap(),
            payload
        );
    }

    #[test]
    fn rejects_incompatible_or_unnormalized_results() {
        for (field, invalid) in [
            ("model_id", json!("other")),
            ("revision", json!("old")),
            ("key", json!("not a SHA-256")),
            ("vector", json!(vec![0.0; DIMENSION])),
            ("vector", json!([1.0])),
            ("content_id", json!("unexpected-worker-id")),
        ] {
            let mut payload = payload();
            payload[field] = invalid;
            assert!(matches!(convert(payload), Err(WorkerError::InvalidReply)));
        }
    }
}
