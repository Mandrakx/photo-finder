use std::collections::BTreeSet;

use rusqlite::{params, Connection};

use crate::{Boundary, BoundaryDataset, BoundaryLayer, Gazetteer, GeoError, Locality};

#[derive(Clone, Copy, Debug)]
pub struct GeographicBounds {
    west: f64,
    south: f64,
    east: f64,
    north: f64,
}

impl GeographicBounds {
    /// Si l’ouest dépasse l’est, la fenêtre traverse l’antiméridien.
    pub fn new(west: f64, south: f64, east: f64, north: f64) -> Result<Self, GeoError> {
        if !(-180.0..=180.0).contains(&west)
            || !(-180.0..=180.0).contains(&east)
            || !(-90.0..=90.0).contains(&south)
            || !(-90.0..=90.0).contains(&north)
            || south > north
        {
            return Err(GeoError::InvalidBounds);
        }
        Ok(Self {
            west,
            south,
            east,
            north,
        })
    }

    fn longitude_intervals(self) -> impl Iterator<Item = (f64, f64)> {
        let (east, second) = if self.west > self.east {
            (180.0, Some((-180.0, self.east)))
        } else if self.east == 180.0 && self.west > -180.0 {
            (self.east, Some((-180.0, -180.0)))
        } else if self.west == -180.0 && self.east < 180.0 {
            (self.east, Some((180.0, 180.0)))
        } else {
            (self.east, None)
        };
        std::iter::once((self.west, east)).chain(second)
    }
}

pub struct BoundaryCandidate<'a> {
    pub layer: &'a BoundaryLayer,
    pub boundary: &'a Boundary,
}

/// Index dérivé des localités et des composants polygonaux. Les données restent en mémoire.
pub struct SpatialIndex<'a> {
    database: Connection,
    gazetteer: &'a Gazetteer,
    layers: &'a [BoundaryDataset],
    polygon_owners: Vec<(usize, usize)>,
}

const LOCALITIES_IN_BOUNDS: &str =
    "SELECT id FROM locality_bounds WHERE min_lon <= ?2 AND max_lon >= ?1
      AND min_lat <= ?4 AND max_lat >= ?3";
const BOUNDARIES_IN_BOUNDS: &str =
    "SELECT id FROM boundary_bounds WHERE min_lon <= ?2 AND max_lon >= ?1
      AND min_lat <= ?4 AND max_lat >= ?3";

impl<'a> SpatialIndex<'a> {
    pub fn build(
        gazetteer: &'a Gazetteer,
        layers: &'a [BoundaryDataset],
    ) -> Result<Self, GeoError> {
        let mut database = Connection::open_in_memory()?;
        database.execute_batch(
            "PRAGMA temp_store=MEMORY;
             PRAGMA trusted_schema=OFF;
             CREATE VIRTUAL TABLE locality_bounds USING rtree(id, min_lon, max_lon, min_lat, max_lat);
             CREATE VIRTUAL TABLE boundary_bounds USING rtree(id, min_lon, max_lon, min_lat, max_lat);",
        )?;
        let mut polygon_owners = Vec::new();
        let transaction = database.transaction()?;
        {
            let mut select = gazetteer
                .database
                .prepare("SELECT id, longitude, latitude FROM localities")?;
            let mut localities = select.query([])?;
            let mut insert =
                transaction.prepare("INSERT INTO locality_bounds VALUES (?1, ?2, ?2, ?3, ?3)")?;
            while let Some(row) = localities.next()? {
                let id: i64 = row.get(0)?;
                let longitude: f64 = row.get(1)?;
                let latitude: f64 = row.get(2)?;
                insert.execute(params![id, longitude, latitude])?;
            }
        }
        {
            let mut insert =
                transaction.prepare("INSERT INTO boundary_bounds VALUES (?1, ?2, ?3, ?4, ?5)")?;
            for (layer_index, layer) in layers.iter().enumerate() {
                for (boundary_index, boundary) in layer.boundaries().iter().enumerate() {
                    for polygon in &boundary.polygons {
                        let bounds = ring_bounds(&polygon[0]);
                        insert.execute(params![
                            polygon_owners.len(),
                            bounds.west,
                            bounds.east,
                            bounds.south,
                            bounds.north
                        ])?;
                        polygon_owners.push((layer_index, boundary_index));
                    }
                }
            }
        }
        transaction.commit()?;
        Ok(Self {
            database,
            gazetteer,
            layers,
            polygon_owners,
        })
    }

    /// Sélectionne les localités candidates à une recherche de proximité.
    pub fn localities_in(&self, bounds: GeographicBounds) -> Result<Vec<Locality>, GeoError> {
        let mut candidates = Vec::new();
        for id in self.query(LOCALITIES_IN_BOUNDS, bounds)? {
            let locality = self
                .gazetteer
                .locality(id)?
                .ok_or(GeoError::InvalidDatabase)?;
            candidates.push(locality);
        }
        Ok(candidates)
    }

    /// Sélectionne les limites candidates à un test d’inclusion géométrique.
    pub fn boundaries_at(
        &self,
        longitude: f64,
        latitude: f64,
    ) -> Result<Vec<BoundaryCandidate<'_>>, GeoError> {
        let bounds = GeographicBounds::new(longitude, latitude, longitude, latitude)?;
        let owners: BTreeSet<_> = self
            .query(BOUNDARIES_IN_BOUNDS, bounds)?
            .into_iter()
            .map(|id| self.polygon_owners[id as usize])
            .collect();
        Ok(owners
            .into_iter()
            .map(|(layer, boundary)| BoundaryCandidate {
                layer: self.layers[layer].layer(),
                boundary: &self.layers[layer].boundaries()[boundary],
            })
            .collect())
    }

    fn query(&self, sql: &str, bounds: GeographicBounds) -> Result<BTreeSet<i64>, GeoError> {
        let mut query = self.database.prepare_cached(sql)?;
        let mut candidates = BTreeSet::new();
        for (west, east) in bounds.longitude_intervals() {
            let ids = query.query_map(params![west, east, bounds.south, bounds.north], |row| {
                row.get(0)
            })?;
            for id in ids {
                candidates.insert(id?);
            }
        }
        Ok(candidates)
    }
}

fn ring_bounds(ring: &[[f64; 2]]) -> GeographicBounds {
    let [longitude, latitude] = ring[0];
    let mut bounds = GeographicBounds {
        west: longitude,
        south: latitude,
        east: longitude,
        north: latitude,
    };
    for &[lon, lat] in &ring[1..] {
        bounds.west = bounds.west.min(lon);
        bounds.east = bounds.east.max(lon);
        bounds.south = bounds.south.min(lat);
        bounds.north = bounds.north.max(lat);
    }
    // Pour un anneau non découpé à l’antiméridien, garder une enveloppe conservatrice.
    if ring
        .windows(2)
        .any(|segment| (segment[0][0] - segment[1][0]).abs() > 180.0)
    {
        bounds.west = -180.0;
        bounds.east = 180.0;
    }
    bounds
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AdminLevel, Attribution};

    #[test]
    fn queries_rtrees_by_bounds_without_scanning_the_data() {
        let rows = [(1, "179.5"), (2, "-179.5"), (3, "150"), (4, "-180")];
        let extract = rows.into_iter().map(|(id, longitude)| {
            format!("{id}\tBourg {id}\t\t\t4\t{longitude}\tP\tPPL\tFR\t\t\t\t\t\t0\t\t\t\t2026-01-01")
        }).collect::<Vec<_>>().join("\n");
        let gazetteer = Gazetteer::import(extract.as_bytes(), "test").unwrap();
        let layer = BoundaryLayer {
            country_code: "FRA".into(),
            level: AdminLevel::Country,
            attribution: Attribution {
                release: "test".into(),
                provider: "Synthétique".into(),
                source: "corpus".into(),
                license: "CC BY 4.0".into(),
                license_url: "https://creativecommons.org/licenses/by/4.0/".into(),
            },
        };
        let boundaries = br#"{"type":"FeatureCollection","features":[{
            "type":"Feature",
            "properties":{"shapeID":"test","shapeName":"Test","shapeGroup":"FRA","shapeType":"ADM0"},
            "geometry":{"type":"MultiPolygon","coordinates":[
                [[[4,4],[6,4],[6,6],[4,4]]],
                [[[4.5,4.5],[5.5,4.5],[5.5,5.5],[4.5,4.5]]],
                [[[179,3],[180,3],[180,5],[179,3]]]
            ]}
        }]}"#;
        let layers = [BoundaryDataset::import(boundaries.as_slice(), layer).unwrap()];
        let index = SpatialIndex::build(&gazetteer, &layers).unwrap();
        assert_eq!(
            index
                .localities_in(GeographicBounds::new(179.0, 0.0, -179.0, 5.0).unwrap())
                .unwrap()
                .into_iter()
                .map(|locality| locality.id)
                .collect::<Vec<_>>(),
            [1, 2, 4]
        );
        assert_eq!(index.boundaries_at(5.0, 5.0).unwrap().len(), 1);
        assert_eq!(
            index.boundaries_at(-180.0, 4.0).unwrap()[0].boundary.id,
            "test"
        );
        assert!(index.boundaries_at(40.0, 0.0).unwrap().is_empty());
        assert!(index.boundaries_at(0.0, f64::NAN).is_err());
        for sql in [LOCALITIES_IN_BOUNDS, BOUNDARIES_IN_BOUNDS] {
            let plan: String = index
                .database
                .query_row(
                    &format!("EXPLAIN QUERY PLAN {sql}"),
                    params![0.0, 1.0, 0.0, 1.0],
                    |row| row.get(3),
                )
                .unwrap();
            assert!(
                plan.contains("VIRTUAL TABLE INDEX") && plan.contains("B0D1B2D3"),
                "{plan}"
            );
        }
    }
}
