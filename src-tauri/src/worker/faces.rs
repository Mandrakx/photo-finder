use super::{AnalysisSpec, PhotoResult, WorkerError};
use photo_finder_catalog::Analysis;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const FACES: AnalysisSpec<'static> = AnalysisSpec {
    kind: "faces",
    model: "yunet",
    model_version: "2023mar",
    vector_dimension: None,
};

#[derive(Deserialize)]
#[serde(tag = "engine", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum FaceEngine {
    Opencv,
    Insightface {
        scrfd_sha256: String,
        arcface_sha256: Option<String>,
    },
}

#[cfg(windows)]
pub(crate) enum FaceEmbedding {
    Sface([f32; 128]),
    Arcface(Box<[f32; 512]>),
}

impl FaceEngine {
    #[cfg(windows)]
    pub(crate) fn detect(
        &self,
        revision: super::PhotoRevision<'_>,
        preview: Vec<u8>,
    ) -> Result<Analysis, crate::PublicError> {
        super::infer_preview(revision, self.detector()?, preview)?
            .into_face_analysis()
            .map_err(super::preview_worker_error)
    }

    #[cfg(windows)]
    pub(crate) fn embed(
        &self,
        preview: Vec<u8>,
        region: &photo_finder_catalog::PendingFaceRegion,
    ) -> Result<FaceEmbedding, crate::PublicError> {
        match self {
            Self::Opencv => {
                let output =
                    super::encode_region(preview, region, "--sface-preview", "sface", "2021dec")?;
                super::embedding_values(output).map(FaceEmbedding::Sface)
            }
            Self::Insightface {
                arcface_sha256: Some(weights),
                ..
            } => {
                let output =
                    super::encode_region(preview, region, "--arcface-preview", "arcface", weights)?;
                if output.get("weights_sha256").and_then(|v| v.as_str()) != Some(weights)
                    || output.get("alignment_version").and_then(|v| v.as_str())
                        != Some(photo_finder_catalog::ARCFACE_ALIGNMENT)
                {
                    return Err(crate::PublicError::from_code("VERSION_MISMATCH"));
                }
                super::embedding_values(output)
                    .map(|values| FaceEmbedding::Arcface(Box::new(values)))
            }
            Self::Insightface { .. } => Err(crate::PublicError::from_code("VERSION_MISMATCH")),
        }
    }

    pub(crate) fn from_profile(profile: &std::path::Path) -> Result<Self, crate::PublicError> {
        match std::fs::read(profile.join("face-engine.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|_| crate::PublicError::from_code("INVALID_REQUEST")),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::Opencv),
            Err(_) => Err(crate::PublicError::from_code("INTERNAL_ERROR")),
        }
    }

    pub(crate) fn queued_detector(configuration: &str) -> Result<Self, crate::PublicError> {
        let mut fields = configuration.splitn(4, '/');
        let mismatch = || crate::PublicError::from_code("VERSION_MISMATCH");
        let model = fields.next().ok_or_else(mismatch)?;
        let version = fields.next().ok_or_else(mismatch)?;
        if fields.next() != Some("cpu") || !supported_detector(model, version) {
            return Err(mismatch());
        }
        let weights = fields
            .next()
            .map(|generation| {
                generation
                    .split_once('/')
                    .filter(|(weights, alignment)| {
                        model == "scrfd"
                            && is_weight_digest(weights)
                            && *alignment == photo_finder_catalog::ARCFACE_ALIGNMENT
                    })
                    .map(|(weights, _)| weights)
                    .ok_or_else(mismatch)
            })
            .transpose()?;
        Ok(if model == FACES.model {
            Self::Opencv
        } else {
            Self::Insightface {
                scrfd_sha256: version.to_owned(),
                arcface_sha256: weights.map(str::to_owned),
            }
        })
    }

    pub(crate) fn arcface_weights(&self) -> Option<&str> {
        match self {
            Self::Opencv => None,
            Self::Insightface { arcface_sha256, .. } => arcface_sha256.as_deref(),
        }
    }

    pub(crate) fn detection_configuration(&self, spec: AnalysisSpec<'_>) -> String {
        let mut configuration = format!("{}/{}/cpu", spec.model, spec.model_version);
        if let Some(weights) = self.arcface_weights() {
            configuration.push_str(&format!(
                "/{weights}/{}",
                photo_finder_catalog::ARCFACE_ALIGNMENT
            ));
        }
        configuration
    }

    pub(crate) fn detector(&self) -> Result<AnalysisSpec<'_>, crate::PublicError> {
        match self {
            Self::Opencv => Ok(FACES),
            Self::Insightface {
                scrfd_sha256,
                arcface_sha256,
            } if is_weight_digest(scrfd_sha256)
                && arcface_sha256.as_deref().is_none_or(is_weight_digest) =>
            {
                Ok(AnalysisSpec {
                    model: "scrfd",
                    model_version: scrfd_sha256,
                    ..FACES
                })
            }
            _ => Err(crate::PublicError::from_code("INVALID_REQUEST")),
        }
    }
}

fn is_weight_digest(version: &str) -> bool {
    version.len() == 64
        && version
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

pub(super) fn supported_detector(model: &str, version: &str) -> bool {
    (model == FACES.model && version == FACES.model_version)
        || (model == "scrfd" && is_weight_digest(version))
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FaceDetections {
    faces: Vec<Face>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Face {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    score: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    quality: Option<FaceQuality>,
    landmarks: Landmarks,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct FaceQuality {
    min_side_px: f64,
    laplacian_variance: f64,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Landmarks {
    right_eye: Point,
    left_eye: Point,
    nose: Point,
    right_mouth: Point,
    left_mouth: Point,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Point {
    x: f64,
    y: f64,
}

#[derive(Debug, Serialize)]
pub struct ViewerFaceDetections {
    file_id: String,
    revision: i64,
    faces: Vec<ViewerFace>,
    prior_confirmations: Vec<photo_finder_catalog::PriorConfirmedFace>,
    prior_masks: Vec<photo_finder_catalog::PriorFaceMask>,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
enum ViewerFace {
    Detected(IdentifiedFace),
    Manual(photo_finder_catalog::ManualFace),
}

#[derive(Debug, Serialize)]
struct IdentifiedFace {
    face_id: String,
    confirmed_person: Option<photo_finder_catalog::ConfirmedPerson>,
    proposed_person: Option<photo_finder_catalog::ConfirmedPerson>,
    #[serde(flatten)]
    detection: Face,
}

impl ViewerFaceDetections {
    pub(crate) fn from_stored(
        stored: photo_finder_catalog::PrimaryFaceAnalysis,
    ) -> Result<Self, WorkerError> {
        let detections = FaceDetections::from_analysis(&stored.analysis)?;
        if detections.faces.len() != stored.faces.len() {
            return Err(WorkerError::InvalidReply);
        }
        let mut faces: Vec<_> = stored
            .faces
            .into_iter()
            .zip(detections.faces)
            .filter(|(face, _)| !face.hidden)
            .map(|(face, detection)| IdentifiedFace {
                face_id: face.face_id,
                confirmed_person: face.confirmed_person,
                proposed_person: face.proposed_person,
                detection,
            })
            .map(ViewerFace::Detected)
            .collect();
        faces.extend(stored.manual_faces.into_iter().map(ViewerFace::Manual));
        Ok(Self {
            prior_confirmations: stored.prior_confirmations,
            prior_masks: stored.prior_masks,
            file_id: stored.file_id,
            revision: stored.revision,
            faces,
        })
    }
}

impl FaceDetections {
    fn validate(self) -> Result<Self, WorkerError> {
        let unit = 0.0..=1.0;
        if !self.faces.iter().all(|face| {
            [face.x, face.y, face.width, face.height, face.score]
                .iter()
                .all(|value| unit.contains(value))
                && face.width > 0.0
                && face.height > 0.0
                && face.quality.as_ref().is_none_or(|quality| {
                    quality.min_side_px > 0.0 && quality.laplacian_variance >= 0.0
                })
                && face.x + face.width <= 1.0 + 1e-9
                && face.y + face.height <= 1.0 + 1e-9
        }) {
            return Err(WorkerError::InvalidReply);
        }
        Ok(self)
    }

    pub(crate) fn from_analysis(analysis: &Analysis) -> Result<Self, WorkerError> {
        if analysis.kind != FACES.kind
            || !supported_detector(&analysis.model_id, &analysis.model_version)
        {
            return Err(WorkerError::InvalidReply);
        }
        serde_json::from_str::<Self>(&analysis.payload_json)
            .map_err(|_| WorkerError::InvalidReply)?
            .validate()
    }
}

impl PhotoResult<'_> {
    pub fn into_face_analysis(self) -> Result<Analysis, WorkerError> {
        if self.analysis.kind != FACES.kind
            || self.analysis.vector_dimension.is_some()
            || !supported_detector(self.analysis.model, self.analysis.model_version)
        {
            return Err(WorkerError::InvalidRequest);
        }
        let detections = serde_json::from_value::<FaceDetections>(self.output?.into())
            .map_err(|_| WorkerError::InvalidReply)?
            .validate()?;
        Ok(Analysis {
            analysis_id: Uuid::new_v4().to_string(),
            content_id: self.revision.content_id.into(),
            kind: FACES.kind.into(),
            model_id: self.analysis.model.into(),
            model_version: self.analysis.model_version.into(),
            payload_json: serde_json::to_string(&detections)
                .map_err(|_| WorkerError::InvalidReply)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worker::PhotoRevision;
    use serde_json::{json, Value};

    fn result(faces: Value) -> PhotoResult<'static> {
        PhotoResult {
            revision: PhotoRevision {
                file_id: "file",
                photo_id: "photo",
                content_id: "content",
                file_revision: 3,
            },
            analysis: FACES,
            output: Ok(serde_json::from_value(json!({ "faces": faces })).unwrap()),
        }
    }

    fn face() -> Value {
        json!({
            "x": 0.0, "y": 0.2, "width": 0.25, "height": 0.25, "score": 0.95,
            "landmarks": {
                "right_eye": { "x": -0.02, "y": 0.29 },
                "left_eye": { "x": 0.12, "y": 0.29 },
                "nose": { "x": 0.07, "y": 0.34 },
                "right_mouth": { "x": 0.01, "y": 0.40 },
                "left_mouth": { "x": 0.13, "y": 0.40 }
            }
        })
    }

    #[test]
    fn keeps_an_empty_detection_and_landmarks_beyond_the_edge() {
        for faces in [json!([]), json!([face()])] {
            let analysis = result(faces.clone()).into_face_analysis().unwrap();
            assert_eq!(analysis.content_id, "content");
            let restored = FaceDetections::from_analysis(&analysis).unwrap();
            assert_eq!(
                serde_json::to_value(restored).unwrap(),
                json!({ "faces": faces })
            );
        }
    }

    #[test]
    fn rejects_a_box_outside_the_image_or_an_incomplete_landmark_set() {
        let mut outside = face();
        outside["width"] = json!(1.1);
        assert!(matches!(
            result(json!([outside])).into_face_analysis(),
            Err(WorkerError::InvalidReply)
        ));

        let mut incomplete = face();
        incomplete["landmarks"]
            .as_object_mut()
            .unwrap()
            .remove("nose");
        assert!(matches!(
            result(json!([incomplete])).into_face_analysis(),
            Err(WorkerError::InvalidReply)
        ));
    }
}
