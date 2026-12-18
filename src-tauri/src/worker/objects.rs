use super::{AnalysisSpec, PhotoResult, WorkerError};
use photo_finder_catalog::Analysis;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const OBJECTS: AnalysisSpec<'static> = AnalysisSpec {
    kind: "objects",
    model: "rt-detr-r50vd",
    model_version: "b5266597ef253407995497df94da34f244bbec05",
    vector_dimension: None,
};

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

#[derive(Deserialize, Serialize)]
struct PublishedRegion {
    #[serde(flatten)]
    region: Region,
    model_id: String,
    model_version: String,
    content_id: String,
}

#[derive(Serialize)]
pub struct ObjectRegions {
    model_id: String,
    model_version: String,
    regions: Vec<Region>,
}

impl ObjectRegions {
    pub fn from_analysis(analysis: Analysis) -> Result<Self, WorkerError> {
        let published: Vec<PublishedRegion> =
            serde_json::from_str(&analysis.payload_json).map_err(|_| WorkerError::InvalidReply)?;
        if !published.iter().all(|zone| {
            zone.region.is_valid()
                && zone.content_id == analysis.content_id
                && zone.model_id == analysis.model_id
                && zone.model_version == analysis.model_version
        }) {
            return Err(WorkerError::InvalidReply);
        }
        Ok(Self {
            model_id: analysis.model_id,
            model_version: analysis.model_version,
            regions: published.into_iter().map(|zone| zone.region).collect(),
        })
    }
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
                model_id: spec.model.into(),
                model_version: spec.model_version.into(),
                content_id: content_id.into(),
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
