//! Répertoire local des localités GeoNames. Le moteur fournit les flux d'entrée
//! et réserve la destination applicative avant de publier une nouvelle version.
use std::fmt;
use std::io::{self, BufRead, Read, Write};

use rusqlite::{params, Connection, OptionalExtension, MAIN_DB};
use serde::{Deserialize, Serialize};
use source_access::{create_output, WritableRoot};

mod boundaries;
pub mod gps;
mod spatial;

pub use boundaries::{
    AdminLevel, Boundary, BoundaryDataset, BoundaryError, BoundaryLayer, Polygon,
};
pub use spatial::{BoundaryCandidate, GeographicBounds, SpatialIndex};

const SCHEMA_VERSION: i32 = 1;
const APPLICATION_ID: i32 = 0x5046474e;
const MAX_LINE_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Attribution {
    pub release: String,
    pub provider: String,
    pub source: String,
    pub license: String,
    pub license_url: String,
}

#[derive(Debug, PartialEq)]
pub struct Locality {
    pub id: i64,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub feature_code: String,
    pub country_code: Option<String>,
    pub admin1_code: Option<String>,
}

#[derive(Debug)]
pub enum GeoError {
    InvalidRelease,
    InvalidRow(usize),
    NoLocalities,
    InvalidDatabase,
    InvalidBounds,
    UnsafeDestination,
    Io(io::Error),
    Sqlite(rusqlite::Error),
}

impl fmt::Display for GeoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRelease => write!(f, "La version de l’extrait GeoNames est invalide."),
            Self::InvalidRow(line) => {
                write!(f, "La ligne {line} de l’extrait GeoNames est invalide.")
            }
            Self::NoLocalities => write!(f, "L’extrait GeoNames ne contient aucune localité."),
            Self::InvalidDatabase => {
                write!(f, "La base de localités est illisible ou incompatible.")
            }
            Self::InvalidBounds => write!(f, "Les bornes géographiques sont invalides."),
            Self::UnsafeDestination => write!(
                f,
                "La destination de la base de localités est indisponible."
            ),
            Self::Io(_) => write!(
                f,
                "La lecture ou l’écriture des données géographiques a échoué."
            ),
            Self::Sqlite(_) => write!(f, "L’opération sur la base de localités a échoué."),
        }
    }
}

impl std::error::Error for GeoError {}

impl From<io::Error> for GeoError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
impl From<rusqlite::Error> for GeoError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

pub struct Gazetteer {
    database: Connection,
}

impl Gazetteer {
    /// Importe le flux UTF-8 décompressé d'un extrait daté au format GeoNames.
    /// Les entités de classe P représentent les lieux habités.
    pub fn import(mut input: impl BufRead, release: &str) -> Result<Self, GeoError> {
        if release.trim().is_empty() || release.len() > 128 || release.chars().any(char::is_control)
        {
            return Err(GeoError::InvalidRelease);
        }
        let mut database = Connection::open_in_memory()?;
        database.execute_batch("PRAGMA temp_store=MEMORY; PRAGMA trusted_schema=OFF;")?;
        let transaction = database.transaction()?;
        transaction.pragma_update(None, "application_id", APPLICATION_ID)?;
        transaction.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        transaction.execute_batch(include_str!("schema.sql"))?;
        transaction.execute(
            "INSERT INTO attribution VALUES (1, ?1, 'GeoNames', 'https://www.geonames.org/', 'CC BY 4.0', 'https://creativecommons.org/licenses/by/4.0/')",
            [release],
        )?;
        let mut inserted = 0;
        {
            let mut insert = transaction.prepare(
                "INSERT INTO localities VALUES (?1, ?2, ?3, ?4, ?5, NULLIF(?6,''), NULLIF(?7,''))",
            )?;
            let mut line = String::new();
            for number in 1.. {
                line.clear();
                let count = input
                    .by_ref()
                    .take(MAX_LINE_BYTES + 1)
                    .read_line(&mut line)?;
                if count == 0 {
                    break;
                }
                if count as u64 > MAX_LINE_BYTES {
                    return Err(GeoError::InvalidRow(number));
                }
                let line = line.trim_end_matches(['\r', '\n']);
                let columns: Vec<_> = line.split('\t').take(20).collect();
                if columns.len() != 19 || line.contains('\0') {
                    return Err(GeoError::InvalidRow(number));
                }
                if columns[6] != "P" {
                    continue;
                }
                let id = columns[0]
                    .parse::<i64>()
                    .ok()
                    .filter(|id| *id > 0)
                    .ok_or(GeoError::InvalidRow(number))?;
                let lat = coordinate(columns[4], 90.0, number)?;
                let lon = coordinate(columns[5], 180.0, number)?;
                if columns[1].trim().is_empty() || columns[7].is_empty() {
                    return Err(GeoError::InvalidRow(number));
                }
                insert.execute(params![
                    id,
                    columns[1],
                    lat,
                    lon,
                    columns[7],
                    columns[8],
                    columns[10]
                ])?;
                inserted += 1;
            }
        }
        if inserted == 0 {
            return Err(GeoError::NoLocalities);
        }
        transaction.commit()?;
        Ok(Self { database })
    }

    /// Crée exclusivement un nouvel instantané autonome. Le moteur ne doit
    /// annoncer sa disponibilité qu'une fois la synchronisation terminée.
    pub fn save(&self, root: &WritableRoot<'_>, name: &str) -> Result<(), GeoError> {
        let bytes = self.database.serialize(MAIN_DB)?;
        let mut output = create_output(root, name).map_err(|_| GeoError::UnsafeDestination)?;
        output.write_all(&bytes)?;
        output.sync_all()?;
        Ok(())
    }

    /// Recharge une base depuis un flux de lecture. SQLite travaille en mémoire
    /// et n'a aucun accès au répertoire qui contient le fichier.
    pub fn load(input: impl Read, length: usize) -> Result<Self, GeoError> {
        if !(100..=i32::MAX as usize).contains(&length) {
            return Err(GeoError::InvalidDatabase);
        }
        let mut database = Connection::open_in_memory()?;
        database.deserialize_read_exact(MAIN_DB, input, length, true)?;
        database.execute_batch(
            "PRAGMA trusted_schema=OFF; PRAGMA temp_store=MEMORY; PRAGMA query_only=ON;",
        )?;
        let id: i32 = database.pragma_query_value(None, "application_id", |r| r.get(0))?;
        let version: i32 = database.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if id != APPLICATION_ID || version != SCHEMA_VERSION {
            return Err(GeoError::InvalidDatabase);
        }
        let check: String = database.pragma_query_value(None, "quick_check", |r| r.get(0))?;
        if check != "ok" {
            return Err(GeoError::InvalidDatabase);
        }
        let gazetteer = Self { database };
        gazetteer.attribution()?;
        Ok(gazetteer)
    }

    pub fn attribution(&self) -> Result<Attribution, GeoError> {
        Ok(self.database.query_row(
            "SELECT release,provider,source,license,license_url FROM attribution WHERE singleton=1",
            [],
            |r| {
                Ok(Attribution {
                    release: r.get(0)?,
                    provider: r.get(1)?,
                    source: r.get(2)?,
                    license: r.get(3)?,
                    license_url: r.get(4)?,
                })
            },
        )?)
    }

    pub fn locality(&self, id: i64) -> Result<Option<Locality>, GeoError> {
        Ok(self.database.query_row(
            "SELECT id,name,latitude,longitude,feature_code,country_code,admin1_code FROM localities WHERE id=?1", [id],
            |r| Ok(Locality { id:r.get(0)?, name:r.get(1)?, latitude:r.get(2)?, longitude:r.get(3)?, feature_code:r.get(4)?, country_code:r.get(5)?, admin1_code:r.get(6)? }),
        ).optional()?)
    }
}

fn coordinate(input: &str, limit: f64, line: usize) -> Result<f64, GeoError> {
    input
        .parse::<f64>()
        .ok()
        .filter(|n| (-limit..=limit).contains(n))
        .ok_or(GeoError::InvalidRow(line))
}

#[cfg(test)]
mod tests {
    use super::*;
    use source_access::RootRegistry;
    use std::{
        fs,
        path::Path,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn row(id: &str, name: &str, lat: &str, lon: &str, class: &str) -> String {
        [
            id,
            name,
            "",
            "",
            lat,
            lon,
            class,
            "PPL",
            "FR",
            "",
            "53",
            "",
            "",
            "",
            "12",
            "",
            "",
            "",
            "2026-01-01",
        ]
        .join("\t")
    }

    #[test]
    fn imports_synthetic_dump_and_reopens_a_separate_local_database() {
        let extract = [
            row("100", "Port fictif", "48.1", "-2.4", "P"),
            row("101", "Port fictif", "47.1", "3.2", "P"),
            row("102", "Montagne", "48.1", "-2.4", "T"),
        ]
        .join("\r\n");
        let index = Gazetteer::import(extract.as_bytes(), "cities500-2026-01-01").unwrap();
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
        let registry = RootRegistry::new(&[], &[]).unwrap();
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let _parent = registry.writable_root(manifest).unwrap();
        match fs::create_dir(&directory) {
            Ok(()) => (),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
            Err(e) => panic!("test directory: {e}"),
        }
        let root = registry.writable_root(&directory).unwrap();
        let name = format!(
            "geonames-{}-{}.sqlite3",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        index.save(&root, &name).unwrap();
        let saved = fs::read(directory.join(&name)).unwrap();
        assert!(matches!(
            index.save(&root, &name),
            Err(GeoError::UnsafeDestination)
        ));
        assert_eq!(saved, fs::read(directory.join(name)).unwrap());
        drop(index);

        let offline = Gazetteer::load(saved.as_slice(), saved.len()).unwrap();
        let credits = offline.attribution().unwrap();
        assert_eq!(credits.release, "cities500-2026-01-01");
        assert_eq!(credits.provider, "GeoNames");
        assert_eq!(credits.license, "CC BY 4.0");
        let town = offline.locality(100).unwrap().unwrap();
        assert_eq!(town.name, "Port fictif");
        assert_eq!(town.latitude, 48.1);
        assert_eq!(town.longitude, -2.4);
        assert_eq!(town.country_code.as_deref(), Some("FR"));
        assert_eq!(town.admin1_code.as_deref(), Some("53"));
        assert_eq!(offline.locality(101).unwrap().unwrap().name, town.name);
        assert!(offline.locality(102).unwrap().is_none());
    }

    #[test]
    fn rejects_invalid_rows_versions_and_incomplete_databases() {
        let good = row("1", "Bourg", "90", "-180", "P");
        for bad in [
            row("2", "Île", "91", "3", "P"),
            row("2", "Île", "0", "NaN", "P"),
            "invalid".to_owned(),
        ] {
            let input = format!("{good}\n{bad}");
            assert!(matches!(
                Gazetteer::import(input.as_bytes(), "test"),
                Err(GeoError::InvalidRow(2))
            ));
        }
        assert!(matches!(
            Gazetteer::import(good.as_bytes(), ""),
            Err(GeoError::InvalidRelease)
        ));
        assert!(matches!(
            Gazetteer::import("".as_bytes(), "test"),
            Err(GeoError::NoLocalities)
        ));
        let index = Gazetteer::import(good.as_bytes(), "test").unwrap();
        index
            .database
            .pragma_update(None, "user_version", 7)
            .unwrap();
        let bytes = index.database.serialize(MAIN_DB).unwrap();
        assert!(matches!(
            Gazetteer::load(bytes.as_ref(), bytes.len()),
            Err(GeoError::InvalidDatabase)
        ));
        assert!(Gazetteer::load(&bytes[..100], bytes.len()).is_err());
    }
}
