use std::collections::BTreeSet;
use std::fmt;
use std::io::{self, BufReader, BufWriter, Read, Write};

use serde::{Deserialize, Serialize};
use source_access::{create_output, WritableRoot};

use crate::Attribution;

const FORMAT_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum AdminLevel {
    #[serde(rename = "ADM0")]
    Country,
    #[serde(rename = "ADM1")]
    Region,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct BoundaryLayer {
    pub country_code: String,
    pub level: AdminLevel,
    pub attribution: Attribution,
}

pub type Polygon = Vec<Vec<[f64; 2]>>;
type InputPolygon = Vec<Vec<Vec<f64>>>;

#[derive(Debug, Deserialize, Serialize)]
pub struct Boundary {
    pub id: String,
    pub label: String,
    pub iso_code: Option<String>,
    pub parent_country_id: Option<String>,
    /// Anneaux WGS84 en longitude, latitude, avec l’extérieur suivi de ses trous.
    pub polygons: Vec<Polygon>,
}

#[derive(Debug)]
pub enum BoundaryError {
    InvalidMetadata,
    InvalidFeature,
    InvalidVersion,
    UnsafeDestination,
    Json(serde_json::Error),
    Io(io::Error),
}

impl fmt::Display for BoundaryError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(match self {
            Self::InvalidMetadata => "La provenance des limites est incomplète ou incohérente.",
            Self::InvalidFeature => "Le jeu contient une limite administrative invalide.",
            Self::InvalidVersion => "La version des limites administratives est incompatible.",
            Self::UnsafeDestination => "La destination des limites administratives n’est pas sûre.",
            Self::Json(_) => "Le fichier des limites administratives est illisible.",
            Self::Io(_) => "L’enregistrement des limites administratives a échoué.",
        })
    }
}

impl std::error::Error for BoundaryError {}

#[derive(Debug, Deserialize, Serialize)]
pub struct BoundaryDataset {
    format_version: u32,
    layer: BoundaryLayer,
    boundaries: Vec<Boundary>,
}

impl BoundaryDataset {
    /// Importe une couche geoBoundaries normalisée et les crédits exacts de cette couche.
    pub fn import(input: impl Read, layer: BoundaryLayer) -> Result<Self, BoundaryError> {
        let GeoJson::FeatureCollection { features, crs } =
            serde_json::from_reader(BufReader::new(input)).map_err(BoundaryError::Json)?;
        if crs.is_some_and(|reference| {
            !matches!(
                reference.properties.name.as_str(),
                "urn:ogc:def:crs:OGC:1.3:CRS84" | "urn:ogc:def:crs:OGC::CRS84" | "OGC:CRS84"
            )
        }) {
            return Err(BoundaryError::InvalidMetadata);
        }
        let mut boundaries = Vec::with_capacity(features.len());
        for Feature::Item {
            properties,
            geometry,
        } in features
        {
            if properties.group != layer.country_code || properties.level != layer.level {
                return Err(BoundaryError::InvalidMetadata);
            }
            let polygons = match geometry {
                Geometry::Polygon(polygon) => vec![polygon],
                Geometry::MultiPolygon(polygons) => polygons,
            };
            let polygons = polygons
                .into_iter()
                .map(|polygon| {
                    polygon
                        .into_iter()
                        .map(|ring| {
                            ring.into_iter()
                                .map(|point| match point.as_slice() {
                                    [longitude, latitude, ..] => Ok([*longitude, *latitude]),
                                    _ => Err(BoundaryError::InvalidFeature),
                                })
                                .collect::<Result<Vec<_>, _>>()
                        })
                        .collect::<Result<Vec<_>, _>>()
                })
                .collect::<Result<Vec<_>, _>>()?;
            boundaries.push(Boundary {
                id: properties.id,
                label: properties.name,
                iso_code: properties.iso_code.filter(|code| !code.trim().is_empty()),
                parent_country_id: properties
                    .parent_country_id
                    .filter(|id| !id.trim().is_empty()),
                polygons,
            });
        }
        let dataset = Self {
            format_version: FORMAT_VERSION,
            layer,
            boundaries,
        };
        dataset.validate()?;
        Ok(dataset)
    }

    pub fn layer(&self) -> &BoundaryLayer {
        &self.layer
    }

    pub fn boundaries(&self) -> &[Boundary] {
        &self.boundaries
    }

    /// Publie une représentation autonome sous un nom libre en espace applicatif validé.
    pub fn save(&self, root: &WritableRoot<'_>, name: &str) -> Result<(), BoundaryError> {
        let mut output = create_output(root, name).map_err(|_| BoundaryError::UnsafeDestination)?;
        {
            let mut writer = BufWriter::new(&mut output);
            serde_json::to_writer(&mut writer, self).map_err(BoundaryError::Json)?;
            writer.flush().map_err(BoundaryError::Io)?;
        }
        output.sync_all().map_err(BoundaryError::Io)
    }

    pub fn load(input: impl Read) -> Result<Self, BoundaryError> {
        let dataset: Self =
            serde_json::from_reader(BufReader::new(input)).map_err(BoundaryError::Json)?;
        dataset.validate()?;
        Ok(dataset)
    }

    fn validate(&self) -> Result<(), BoundaryError> {
        if self.format_version != FORMAT_VERSION {
            return Err(BoundaryError::InvalidVersion);
        }
        let credit = &self.layer.attribution;
        if self.layer.country_code.len() != 3
            || !self
                .layer
                .country_code
                .bytes()
                .all(|byte| byte.is_ascii_uppercase())
            || [
                &credit.release,
                &credit.provider,
                &credit.source,
                &credit.license,
                &credit.license_url,
            ]
            .into_iter()
            .any(|text| !valid_label(text))
        {
            return Err(BoundaryError::InvalidMetadata);
        }
        let mut ids = BTreeSet::new();
        if self.boundaries.is_empty()
            || self.boundaries.iter().any(|boundary| {
                !valid_label(&boundary.id)
                    || !valid_label(&boundary.label)
                    || boundary
                        .iso_code
                        .as_deref()
                        .is_some_and(|code| !valid_label(code))
                    || boundary
                        .parent_country_id
                        .as_deref()
                        .is_some_and(|id| !valid_label(id))
                    || !ids.insert(&boundary.id)
                    || boundary.polygons.is_empty()
                    || !boundary.polygons.iter().all(|polygon| {
                        !polygon.is_empty()
                            && polygon.iter().all(|ring| {
                                ring.len() >= 4
                                    && ring.first() == ring.last()
                                    && ring.iter().all(|[lon, lat]| {
                                        (-180.0..=180.0).contains(lon)
                                            && (-90.0..=90.0).contains(lat)
                                    })
                            })
                    })
            })
        {
            return Err(BoundaryError::InvalidFeature);
        }
        Ok(())
    }
}

fn valid_label(text: &str) -> bool {
    !text.trim().is_empty() && !text.chars().any(char::is_control)
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum GeoJson {
    FeatureCollection {
        features: Vec<Feature>,
        crs: Option<CoordinateReference>,
    },
}

#[derive(Deserialize)]
struct CoordinateReference {
    properties: CoordinateReferenceProperties,
}

#[derive(Deserialize)]
struct CoordinateReferenceProperties {
    name: String,
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum Feature {
    #[serde(rename = "Feature")]
    Item {
        properties: Properties,
        geometry: Geometry,
    },
}

#[derive(Deserialize)]
struct Properties {
    #[serde(rename = "shapeID")]
    id: String,
    #[serde(rename = "shapeName")]
    name: String,
    #[serde(rename = "shapeGroup")]
    group: String,
    #[serde(rename = "shapeType")]
    level: AdminLevel,
    #[serde(rename = "shapeISO")]
    iso_code: Option<String>,
    #[serde(rename = "ADM0_ID")]
    parent_country_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "type", content = "coordinates")]
enum Geometry {
    Polygon(InputPolygon),
    MultiPolygon(Vec<InputPolygon>),
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use source_access::RootRegistry;
    use std::{
        fs,
        path::Path,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn layer(level: AdminLevel) -> BoundaryLayer {
        BoundaryLayer {
            country_code: "FRA".into(),
            level,
            attribution: Attribution {
                release: "2026-01-test".into(),
                provider: "Fournisseur synthétique".into(),
                source: "https://example.test/limites".into(),
                license: "CC BY 4.0".into(),
                license_url: "https://creativecommons.org/licenses/by/4.0/".into(),
            },
        }
    }

    fn layer_json(level: &str, geometry: Value) -> Value {
        json!({
            "type": "FeatureCollection",
            "features": [{
                "type": "Feature",
                "properties": {
                    "shapeID": "entite-fictive", "shapeName": "Limite fictive",
                    "shapeISO": "FR-XX", "shapeGroup": "FRA", "shapeType": level
                },
                "geometry": geometry
            }]
        })
    }

    #[test]
    fn imports_country_and_region_layers_and_reopens_credits_and_geometry() {
        let polygon = json!([[[0, 0], [3, 0], [3, 3], [0, 0]]]);
        let country = layer_json("ADM0", json!({"type": "Polygon", "coordinates": polygon}));
        let region = layer_json(
            "ADM1",
            json!({"type": "MultiPolygon", "coordinates": [
                [[[0, 0, 4], [3, 0], [3, 3], [0, 0, 4]], [[1, 1], [1.5, 1.2], [1.5, 1.5], [1, 1]]],
                [[[10, 10], [11, 10], [11, 11], [10, 10]]]
            ]}),
        );
        let country =
            BoundaryDataset::import(country.to_string().as_bytes(), layer(AdminLevel::Country))
                .unwrap();
        let region =
            BoundaryDataset::import(region.to_string().as_bytes(), layer(AdminLevel::Region))
                .unwrap();
        assert_eq!(country.boundaries()[0].polygons.len(), 1);
        assert_eq!(region.boundaries()[0].polygons.len(), 2);
        assert_eq!(region.boundaries()[0].polygons[0].len(), 2);

        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let directory = manifest.join("target");
        let registry = RootRegistry::new(&[], &[]).unwrap();
        let _parent = registry.writable_root(manifest).unwrap();
        match fs::create_dir(&directory) {
            Ok(()) => (),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
            Err(error) => panic!("test directory: {error}"),
        }
        let root = registry.writable_root(&directory).unwrap();
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let name = format!("boundary-{}-{nonce}.json", std::process::id());
        region.save(&root, &name).unwrap();
        let bytes = fs::read(directory.join(&name)).unwrap();
        assert!(matches!(
            region.save(&root, &name),
            Err(BoundaryError::UnsafeDestination)
        ));
        assert_eq!(fs::read(directory.join(name)).unwrap(), bytes);
        let saved = BoundaryDataset::load(bytes.as_slice()).unwrap();
        assert_eq!(saved.layer().attribution, region.layer().attribution);
        assert_eq!(saved.layer().level, AdminLevel::Region);
        assert_eq!(
            saved.boundaries()[0].polygons,
            region.boundaries()[0].polygons
        );
        assert!(BoundaryDataset::load(&bytes[..100]).is_err());
    }

    #[test]
    fn rejects_wrong_level_missing_license_and_open_rings() {
        let geometry =
            json!({"type": "Polygon", "coordinates": [[[0, 0], [3, 0], [3, 3], [0, 0]]]});
        let document = layer_json("ADM0", geometry);
        assert!(matches!(
            BoundaryDataset::import(document.to_string().as_bytes(), layer(AdminLevel::Region)),
            Err(BoundaryError::InvalidMetadata)
        ));
        let mut no_license = layer(AdminLevel::Country);
        no_license.attribution.license.clear();
        assert!(matches!(
            BoundaryDataset::import(document.to_string().as_bytes(), no_license),
            Err(BoundaryError::InvalidMetadata)
        ));
        let open = layer_json(
            "ADM0",
            json!({"type": "Polygon", "coordinates": [[[0, 0], [3, 0], [3, 3], [0, 1]]]}),
        );
        assert!(matches!(
            BoundaryDataset::import(open.to_string().as_bytes(), layer(AdminLevel::Country)),
            Err(BoundaryError::InvalidFeature)
        ));
    }
}
