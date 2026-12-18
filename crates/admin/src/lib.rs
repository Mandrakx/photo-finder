//! Données de diagnostic locales et expurgées.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::{self, Write};
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use source_access::{create_output, WritableRoot};
use uuid::Uuid;

const MAX_LOG_BYTES: usize = 5 * 1024 * 1024;
static ERROR_CODES: LazyLock<BTreeSet<String>> = LazyLock::new(|| {
    let registry: BTreeMap<String, serde_json::Value> =
        serde_json::from_str(include_str!("../../../contracts/v1/error-codes.json"))
            .expect("valid checked-in error registry");
    registry.into_keys().collect()
});

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Component {
    Catalog,
    Indexing,
    Worker,
    Storage,
    Desktop,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Info,
    Warning,
    Error,
}

#[derive(Serialize)]
pub struct Event {
    utc_unix_seconds: u64,
    level: Level,
    component: Component,
    correlation_id: Uuid,
    code: String,
}

impl Event {
    /// Conserve uniquement un code de l’API publique et un identifiant opaque.
    pub fn from_public_error(
        utc_unix_seconds: u64,
        level: Level,
        component: Component,
        correlation_id: Uuid,
        code: &str,
    ) -> Self {
        Self {
            utc_unix_seconds,
            level,
            component,
            correlation_id,
            code: if ERROR_CODES.contains(code) {
                code.into()
            } else {
                "INTERNAL_ERROR".into()
            },
        }
    }
}

#[derive(Deserialize, Serialize)]
pub struct ModelVersion {
    model: String,
    version: String,
}

impl ModelVersion {
    /// Retient seulement les couples du registre embarqué, jamais une sortie du worker.
    pub fn registered(model: &str, version: &str) -> Option<Self> {
        let registered: Vec<Self> =
            serde_json::from_str(include_str!("../../models/registry.json"))
                .expect("valid checked-in model registry");
        registered
            .into_iter()
            .find(|entry| entry.model == model && entry.version == version)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cuda {
    Available,
    Unavailable,
    WorkerUnreachable,
}

#[derive(Serialize)]
pub struct QueueCounts {
    pub queued: u64,
    pub running: u64,
    pub paused: u64,
    pub waiting_source: u64,
    pub failed: u64,
}

#[derive(Serialize)]
pub struct DiagnosticStatus {
    pub app_version: [u32; 3],
    pub catalog_schema: Option<u32>,
    pub models: Vec<ModelVersion>,
    pub cuda: Cuda,
    pub available_bytes: Option<u64>,
    pub jobs: Option<QueueCounts>,
    pub latest_backup_utc_unix_seconds: Option<u64>,
    pub source_ids: Vec<Uuid>,
}

#[derive(Serialize)]
pub struct DiagnosticReport {
    version: u8,
    status: DiagnosticStatus,
    error_counts: BTreeMap<String, usize>,
}

impl DiagnosticReport {
    pub fn new(status: DiagnosticStatus, events: &[Event]) -> Self {
        let mut error_counts = BTreeMap::new();
        for event in events {
            if matches!(event.level, Level::Error) {
                *error_counts.entry(event.code.clone()).or_default() += 1;
            }
        }
        Self {
            version: 1,
            status,
            error_counts,
        }
    }

    pub fn preview(&self) -> Result<String, DiagnosticError> {
        serde_json::to_string_pretty(self).map_err(DiagnosticError::Json)
    }

    pub fn export(&self, destination: &WritableRoot<'_>) -> Result<String, DiagnosticError> {
        let contents = self.preview()?;
        write_new(destination, "diagnostic", "json", contents.as_bytes())
    }
}

#[derive(Debug)]
pub enum DiagnosticError {
    UnsafeDestination,
    LogTooLarge,
    Json(serde_json::Error),
    Io(io::Error),
}

impl fmt::Display for DiagnosticError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(match self {
            Self::UnsafeDestination => "La destination du diagnostic n’est pas sûre.",
            Self::LogTooLarge => "Le journal dépasse sa taille maximale.",
            Self::Json(_) => "Le diagnostic n’a pas pu être préparé.",
            Self::Io(_) => "Le diagnostic n’a pas pu être écrit.",
        })
    }
}

impl std::error::Error for DiagnosticError {}

/// Produit un segment JSONL borné par création exclusive.
pub fn write_event_segment(
    destination: &WritableRoot<'_>,
    events: &[Event],
) -> Result<String, DiagnosticError> {
    let mut contents = Vec::new();
    for event in events {
        serde_json::to_writer(&mut contents, event).map_err(DiagnosticError::Json)?;
        contents.push(b'\n');
        if contents.len() > MAX_LOG_BYTES {
            return Err(DiagnosticError::LogTooLarge);
        }
    }
    write_new(destination, "journal", "jsonl", &contents)
}

fn write_new(
    destination: &WritableRoot<'_>,
    kind: &str,
    extension: &str,
    contents: &[u8],
) -> Result<String, DiagnosticError> {
    let name = format!("{kind}-{}.{extension}", Uuid::new_v4());
    let mut file =
        create_output(destination, &name).map_err(|_| DiagnosticError::UnsafeDestination)?;
    file.write_all(contents)
        .and_then(|_| file.sync_all())
        .map_err(DiagnosticError::Io)?;
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use source_access::RootRegistry;
    use std::{fs, path::Path};

    #[test]
    fn preview_and_local_files_exclude_private_diagnostics() {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
        // Le workspace compile à la racine : ce dossier de travail peut manquer.
        std::fs::create_dir_all(&parent).unwrap();
        let registry = RootRegistry::new(&[], &[]).unwrap();
        let _cargo_output = registry.writable_root(&parent).unwrap();
        let destination = parent.join(format!("diagnostic-test-{}", Uuid::new_v4()));
        fs::create_dir(&destination).unwrap();
        let output = registry.writable_root(&destination).unwrap();
        let source_id = Uuid::new_v4();
        let pii = "\\\\NAS-fictif\\photos\\Élodie, 48.1234, jeton-synthetique";
        let events = [
            Event::from_public_error(1, Level::Error, Component::Worker, Uuid::new_v4(), pii),
            Event::from_public_error(
                2,
                Level::Error,
                Component::Indexing,
                Uuid::new_v4(),
                "SOURCE_OFFLINE",
            ),
        ];
        assert!(ModelVersion::registered(pii, "2023mar").is_none());
        let status = DiagnosticStatus {
            app_version: [0, 1, 0],
            catalog_schema: Some(10),
            models: vec![ModelVersion::registered("yunet", "2023mar").unwrap()],
            cuda: Cuda::WorkerUnreachable,
            available_bytes: None,
            jobs: None,
            latest_backup_utc_unix_seconds: None,
            source_ids: vec![source_id],
        };
        let report = DiagnosticReport::new(status, &events);
        let preview = report.preview().unwrap();
        let log = write_event_segment(&output, &events).unwrap();
        let log = fs::read_to_string(destination.join(log)).unwrap();
        let exported = report.export(&output).unwrap();
        assert_eq!(
            fs::read_to_string(destination.join(exported)).unwrap(),
            preview
        );
        for contents in [&preview, &log] {
            for value in ["NAS-fictif", "Élodie", "48.1234", "jeton-synthetique"] {
                assert!(!contents.contains(value));
            }
            assert!(contents.contains("SOURCE_OFFLINE"));
            assert!(contents.contains("INTERNAL_ERROR"));
        }
        assert!(preview.contains("worker_unreachable"));
        assert!(preview.contains(&source_id.to_string()));

        let oversized: Vec<_> = (0..60_000)
            .map(|_| {
                Event::from_public_error(
                    2,
                    Level::Error,
                    Component::Storage,
                    Uuid::nil(),
                    "DISK_FULL",
                )
            })
            .collect();
        assert!(matches!(
            write_event_segment(&output, &oversized),
            Err(DiagnosticError::LogTooLarge)
        ));
        assert_eq!(fs::read_dir(destination).unwrap().count(), 2);
    }
}
