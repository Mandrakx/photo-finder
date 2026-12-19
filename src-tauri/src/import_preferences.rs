use serde::{Deserialize, Serialize};
use std::io;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use source_access::{RootRegistry, UnsafeDestination, WritableRoot};
use tauri::State;
use uuid::Uuid;

use crate::error::PublicError;

#[derive(Clone, Copy, Hash, PartialEq, Eq, Deserialize, Serialize)]
pub(crate) enum Format {
    #[serde(rename = "JPEG")]
    Jpeg,
    #[serde(rename = "PNG")]
    Png,
    #[serde(rename = "WebP")]
    Webp,
    #[serde(rename = "TIFF")]
    Tiff,
    #[serde(rename = "HEIC")]
    Heic,
    #[serde(rename = "RAW")]
    Raw,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Device {
    Auto,
    Cpu,
    Cuda,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ImportPreferences {
    formats: Vec<Format>,
    cache_mib: NonZeroU32,
    device: Device,
}

impl Default for ImportPreferences {
    fn default() -> Self {
        Self {
            formats: vec![
                Format::Jpeg,
                Format::Png,
                Format::Webp,
                Format::Tiff,
                Format::Heic,
                Format::Raw,
            ],
            cache_mib: NonZeroU32::new(1024).unwrap(),
            device: Device::Auto,
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "field", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Change {
    Format { format: Format, selected: bool },
    Cache { mib: NonZeroU32 },
    Device { device: Device },
}

impl ImportPreferences {
    fn apply(&mut self, change: Change) {
        match change {
            Change::Format { format, selected } => {
                if !selected {
                    self.formats.retain(|entry| *entry != format);
                } else if !self.formats.contains(&format) {
                    self.formats.push(format);
                }
            }
            Change::Cache { mib } => self.cache_mib = mib,
            Change::Device { device } => self.device = device,
        }
    }
}

const SETTINGS: &str = "settings.json";
const MAX_SETTINGS_BYTES: u64 = 256 * 1024;

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Folder {
    pub(crate) id: String,
    pub(crate) path: PathBuf,
    pub(crate) identity: Vec<u8>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Settings {
    version: u32,
    preferences: ImportPreferences,
    pub(crate) folders: Vec<Folder>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 1,
            preferences: ImportPreferences::default(),
            folders: Vec::new(),
        }
    }
}

pub(crate) struct Preferences {
    application_root: PathBuf,
    access: Mutex<()>,
}

fn unsafe_destination(_: UnsafeDestination) -> PublicError {
    PublicError::from_code("UNSAFE_DESTINATION")
}

fn internal_error() -> PublicError {
    PublicError::from_code("INTERNAL_ERROR")
}

fn exists(path: &Path) -> Result<bool, PublicError> {
    match path.symlink_metadata() {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(_) => Err(unsafe_destination(UnsafeDestination)),
    }
}

fn document_name(revision: u64) -> String {
    if revision == 0 {
        SETTINGS.into()
    } else {
        format!("settings-{revision:020}.json")
    }
}

fn revision_number(name: &str) -> Option<u64> {
    let digits = name.strip_prefix("settings-")?.strip_suffix(".json")?;
    if digits.len() != 20 || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok().filter(|revision| *revision != 0)
}

impl Preferences {
    pub(crate) fn new(application_root: PathBuf) -> Self {
        Self {
            application_root,
            access: Mutex::new(()),
        }
    }

    fn load(root: Option<&WritableRoot<'_>>) -> Result<(Settings, Option<u64>), PublicError> {
        let Some(root) = root else {
            return Ok((Settings::default(), None));
        };
        let revision = root
            .document_names()
            .map_err(unsafe_destination)?
            .iter()
            .filter_map(|name| revision_number(name.to_str()?))
            .max();
        let name = document_name(revision.unwrap_or(0));
        let bytes = root
            .read_document(&name, MAX_SETTINGS_BYTES)
            .map_err(unsafe_destination)?;
        let Some(document) = &bytes else {
            if revision.is_some() {
                return Err(unsafe_destination(UnsafeDestination));
            }
            return Ok((Settings::default(), None));
        };
        let settings: Settings = serde_json::from_slice(document).map_err(|_| internal_error())?;
        let mut ids = std::collections::HashSet::new();
        let mut keys = std::collections::HashSet::new();
        let mut formats = std::collections::HashSet::new();
        if settings.version != 1
            || !settings
                .preferences
                .formats
                .iter()
                .all(|format| formats.insert(format))
            || !settings.folders.iter().all(|folder| {
                Uuid::parse_str(&folder.id).is_ok_and(|id| ids.insert(id))
                    && keys.insert(&folder.identity)
            })
        {
            return Err(internal_error());
        }
        Ok((settings, Some(revision.unwrap_or(0))))
    }

    fn config_root<'a>(
        &self,
        registry: &'a RootRegistry,
    ) -> Result<Option<WritableRoot<'a>>, PublicError> {
        let config = self.application_root.join("config");
        if !exists(&config)? {
            return Ok(None);
        }
        registry
            .document_root(&config)
            .map(Some)
            .map_err(unsafe_destination)
    }

    pub(crate) fn read(&self) -> Result<Settings, PublicError> {
        let _access = self.access.lock().map_err(|_| internal_error())?;
        let registry =
            RootRegistry::new(&[&self.application_root], &[]).map_err(unsafe_destination)?;
        let _application = registry
            .writable_root(&self.application_root)
            .map_err(unsafe_destination)?;
        let config = self.config_root(&registry)?;
        Self::load(config.as_ref()).map(|(settings, _)| settings)
    }

    pub(crate) fn update(
        &self,
        change: impl FnOnce(&mut Settings, &mut RootRegistry) -> Result<bool, PublicError>,
    ) -> Result<Settings, PublicError> {
        let _access = self.access.lock().map_err(|_| internal_error())?;
        let guard_registry =
            RootRegistry::new(&[&self.application_root], &[]).map_err(unsafe_destination)?;
        let _application_pin = guard_registry
            .writable_root(&self.application_root)
            .map_err(unsafe_destination)?;
        // This build owns import candidates only. An existing catalogue could know
        // about other sources and must be reconciled before any settings write.
        if exists(&self.application_root.join("catalog"))? {
            return Err(unsafe_destination(UnsafeDestination));
        }
        let config_pin = self.config_root(&guard_registry)?;
        let (mut settings, revision) = Self::load(config_pin.as_ref())?;
        let mut registry =
            RootRegistry::new(&[&self.application_root], &[]).map_err(unsafe_destination)?;
        for folder in &settings.folders {
            let registered = registry
                .prepare_local_source(&folder.path)
                .map_err(unsafe_destination)?;
            if registered.catalog_key() != folder.identity {
                return Err(unsafe_destination(UnsafeDestination));
            }
            registered.activate();
        }
        if !change(&mut settings, &mut registry)? {
            return Ok(settings);
        }
        let bytes = serde_json::to_vec(&settings).map_err(|_| internal_error())?;
        if bytes.len() as u64 > MAX_SETTINGS_BYTES {
            return Err(PublicError::from_code("INVALID_REQUEST"));
        }
        let application = registry
            .writable_root(&self.application_root)
            .map_err(unsafe_destination)?;
        let config = self.application_root.join("config");
        if config_pin.is_none() {
            application
                .create_directory("config")
                .map_err(unsafe_destination)?;
        }
        let root = registry
            .document_root(&config)
            .map_err(unsafe_destination)?;
        let staged = format!("settings-{}.tmp", Uuid::new_v4());
        let next = match revision {
            None => 0,
            Some(revision) => revision.checked_add(1).ok_or_else(internal_error)?,
        };
        root.publish_document(&document_name(next), &staged, &bytes)
            .map_err(unsafe_destination)?;
        Ok(settings)
    }
}

#[tauri::command]
pub(crate) fn import_preferences(
    state: State<'_, Preferences>,
) -> Result<ImportPreferences, PublicError> {
    Ok(state.read()?.preferences)
}

#[tauri::command]
pub(crate) fn change_import_preferences(
    state: State<'_, Preferences>,
    change: Change,
) -> Result<ImportPreferences, PublicError> {
    Ok(state
        .update(|settings, _| {
            settings.preferences.apply(change);
            Ok(true)
        })?
        .preferences)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn settings_ok<T>(value: Result<T, PublicError>) -> T {
        value.unwrap_or_else(|error| {
            panic!("Échec de la recette des réglages : {}", serde_json::to_value(error).unwrap())
        })
    }

    #[test]
    fn restores_an_isolated_windows_profile_and_refuses_a_physical_link() {
        let sandbox = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("ui-010-{}", Uuid::new_v4()));
        let app = sandbox.join("profile");
        let source = sandbox.join("synthetic");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::create_dir(&source).unwrap();
        let original = source.join("synthetic.jpg");
        std::fs::write(&original, b"synthetic fixture").unwrap();
        let before = std::fs::metadata(&original).unwrap();
        let settings_path = app.join("config").join(document_name(2));

        let state = Preferences::new(app.clone());
        assert_eq!(settings_ok(state.read()).preferences.cache_mib.get(), 1024);
        assert!(crate::source_selection::add(&state, &app).is_err());
        let added = settings_ok(crate::source_selection::add(&state, &source));
        assert_eq!(
            settings_ok(crate::source_selection::add(&state, &source))
                .folders
                .len(),
            1
        );
        settings_ok(state
            .update(|settings, _| {
                settings.preferences.apply(Change::Cache {
                    mib: NonZeroU32::new(512).unwrap(),
                });
                settings.preferences.apply(Change::Format {
                    format: Format::Raw,
                    selected: false,
                });
                settings.preferences.apply(Change::Device {
                    device: Device::Cpu,
                });
                Ok(true)
            }));
        drop(state);

        let state = Preferences::new(app.clone());
        let restored = settings_ok(state.read());
        assert_eq!(restored.folders[0].id, added.folders[0].id);
        assert_eq!(restored.preferences.cache_mib.get(), 512);
        assert!(!restored.preferences.formats.contains(&Format::Raw));
        assert!(matches!(restored.preferences.device, Device::Cpu));
        settings_ok(state
            .update(|settings, _| {
                settings.folders.clear();
                Ok(true)
            }));
        assert!(settings_ok(Preferences::new(app.clone()).read())
            .folders
            .is_empty());

        let committed = std::fs::read(&settings_path).unwrap();
        std::fs::create_dir(app.join("catalog")).unwrap();
        assert!(state.update(|_, _| Ok(true)).is_err());
        assert_eq!(std::fs::read(&settings_path).unwrap(), committed);
        std::fs::remove_dir(app.join("catalog")).unwrap();

        let unknown_version = br#"{"version":2,"preferences":{"formats":[],"cacheMib":512,"device":"cpu"},"folders":[]}"#;
        std::fs::write(&settings_path, unknown_version).unwrap();
        assert!(state.update(|_, _| Ok(true)).is_err());
        assert_eq!(std::fs::read(&settings_path).unwrap(), unknown_version);
        std::fs::remove_file(&settings_path).unwrap();
        std::fs::hard_link(&original, &settings_path).unwrap();
        assert!(state.update(|_, _| Ok(true)).is_err());
        assert_eq!(std::fs::read(&original).unwrap(), b"synthetic fixture");
        let after = std::fs::metadata(&original).unwrap();
        assert_eq!(after.modified().unwrap(), before.modified().unwrap());
        assert_eq!(after.permissions(), before.permissions());
        assert_eq!(std::fs::read_dir(&source).unwrap().count(), 1);
        assert!(
            !std::fs::read_dir(app.join("config")).unwrap().any(|entry| {
                entry
                    .unwrap()
                    .path()
                    .extension()
                    .is_some_and(|ext| ext == "tmp")
            })
        );
        // Keep the synthetic source intact for inspection.
    }

    #[test]
    fn updates_one_preference_at_a_time_and_rejects_invalid_values() {
        let mut prefs = ImportPreferences::default();
        for change in [
            json!({"field":"format","format":"RAW","selected":false}),
            json!({"field":"format","format":"RAW","selected":false}),
            json!({"field":"cache","mib":512}),
            json!({"field":"device","device":"cpu"}),
        ] {
            prefs.apply(serde_json::from_value(change).unwrap());
        }
        assert_eq!(
            serde_json::to_value(prefs).unwrap(),
            json!({
                "formats":["JPEG","PNG","WebP","TIFF","HEIC"], "cacheMib":512, "device":"cpu"
            })
        );
        for invalid in [
            json!({"field":"cache","mib":0}),
            json!({"field":"device","device":"network"}),
            json!({"field":"format","format":"PDF","selected":true}),
        ] {
            assert!(serde_json::from_value::<Change>(invalid).is_err());
        }
    }
}
