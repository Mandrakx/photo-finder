use crate::background_policy::BackgroundPolicy;
use crate::background_schedule::{WeeklySchedule, WeeklyWindow};
use chrono::NaiveTime;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{self, Write};
use std::path::Path;

#[derive(Serialize)]
pub struct FaceScheduleWait {
    pub(super) day: String,
    pub(super) time: String,
    pub(super) job_ids: Vec<String>,
}

#[derive(Default, Deserialize, Serialize)]
pub struct ScheduleSettings {
    pub enabled: bool,
    pub windows: Vec<ScheduleWindow>,
}

#[derive(Deserialize, Serialize)]
pub struct ScheduleWindow {
    day: String,
    start: String,
    end: String,
}

impl ScheduleSettings {
    fn schedule(&self) -> io::Result<WeeklySchedule> {
        let invalid = || io::Error::new(io::ErrorKind::InvalidInput, "Plage horaire invalide.");
        let time = |value: &str| NaiveTime::parse_from_str(value, "%H:%M").map_err(|_| invalid());
        let mut windows = Vec::new();
        for window in &self.windows {
            windows.push(
                WeeklyWindow::new(
                    window.day.parse().map_err(|_| invalid())?,
                    time(&window.start)?,
                    time(&window.end)?,
                )
                .map_err(|_| invalid())?,
            );
        }
        WeeklySchedule::new(windows).map_err(|_| invalid())
    }

    pub(crate) fn policy(&self) -> io::Result<BackgroundPolicy> {
        if self.enabled {
            Ok(BackgroundPolicy::Hours(self.schedule()?))
        } else {
            Ok(BackgroundPolicy::Disabled)
        }
    }
}

fn document(profile: &Path) -> io::Result<Value> {
    let path = profile.join("config/settings.json");
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(json!({"version": 1})),
        Err(error) => return Err(error),
    };
    let value: Value = serde_json::from_slice(&bytes)?;
    if value["version"].as_u64() != Some(1) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Version de profil invalide.",
        ));
    }
    Ok(value)
}

fn settings(doc: &Value) -> io::Result<ScheduleSettings> {
    if doc["backgroundSchedule"].is_null() {
        return Ok(ScheduleSettings::default());
    }
    Ok(serde_json::from_value(doc["backgroundSchedule"].clone())?)
}

pub(crate) fn read(profile: &Path) -> io::Result<ScheduleSettings> {
    settings(&document(profile)?)
}

impl crate::library::Library {
    pub fn background_schedule(&self) -> io::Result<ScheduleSettings> {
        read(&self.profile)
    }

    /// Omettre les plages pour changer uniquement l'interrupteur.
    pub fn save_background_schedule(
        &self,
        enabled: bool,
        windows: Option<Vec<ScheduleWindow>>,
    ) -> io::Result<ScheduleSettings> {
        let registry = self
            .registry
            .lock()
            .map_err(|_| io::Error::other("Profil indisponible."))?;
        let mut doc = document(&self.profile)?;
        let mut saved = settings(&doc)?;
        if let Some(windows) = windows {
            saved.windows = windows;
            saved.schedule()?;
        } else if enabled {
            saved.schedule()?;
        }
        saved.enabled = enabled;
        let section = &mut doc["backgroundSchedule"];
        section["enabled"] = json!(enabled);
        section["windows"] = json!(saved.windows);
        let config = self.profile.join("config");
        registry
            .ensure_application_directory(&config)
            .map_err(super::denied)?;
        let mut output = tempfile::NamedTempFile::new_in(&config)?;
        serde_json::to_writer_pretty(&mut output, &doc)?;
        output.flush()?;
        output.as_file().sync_all()?;
        let policy = saved.policy()?;
        let mut active = self
            .face_policy
            .lock()
            .map_err(|_| io::Error::other("Horaires indisponibles."))?;
        output.persist(config.join("settings.json"))?;
        *active = Some(policy);
        drop(active);
        if let Some(wake) = &self.face_import_wake {
            wake.notify();
        }
        Ok(saved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::tests::{extract, source_manifest, Fixture};
    use crate::library::Library;

    #[test]
    fn saves_face_schedule_and_preserves_last_valid_preferences() {
        let f = Fixture::new();
        let manifest = source_manifest(&f.source);
        let library = Library::open(&f.profile).unwrap();
        library
            .import_with("copies", &f.source, &f.identity, extract)
            .unwrap();
        assert!(!library.background_schedule().unwrap().enabled);
        let config = f.profile.join("config");
        std::fs::create_dir_all(&config).unwrap();
        let path = config.join("settings.json");
        let other = json!({"formats": ["JPEG"], "cache": 1024});
        std::fs::write(&path, json!({"version": 1, "other": other}).to_string()).unwrap();

        let valid = json!([
            {"day": "Mon", "start": "22:00", "end": "07:00"},
            {"day": "Mon", "start": "12:00", "end": "13:00"}
        ]);
        library
            .save_background_schedule(true, Some(serde_json::from_value(valid.clone()).unwrap()))
            .unwrap();
        let previous = std::fs::read(&path).unwrap();
        for invalid in [
            json!([]),
            json!([{"day":"Mon","start":"22:00","end":"22:00"}]),
            json!([{"day":"Mon","start":"25:00","end":"07:00"}]),
            json!([{"day":"unknown","start":"22:00","end":"07:00"}]),
        ] {
            let windows = serde_json::from_value(invalid).unwrap();
            assert!(
                matches!(library.save_background_schedule(true, Some(windows)), Err(e) if e.kind() == io::ErrorKind::InvalidInput)
            );
            assert_eq!(std::fs::read(&path).unwrap(), previous);
        }
        library.save_background_schedule(false, None).unwrap();
        drop(library);
        let library = Library::open(&f.profile).unwrap();
        let paused = library.background_schedule().unwrap();
        assert!(!paused.enabled);
        assert_eq!(json!(paused.windows), valid);
        library.save_background_schedule(true, None).unwrap();
        let stored = document(&f.profile).unwrap();
        assert_eq!(stored["other"], other);
        assert_eq!(
            stored["backgroundSchedule"],
            json!({"enabled": true, "windows": valid})
        );
        assert!(matches!(
            BackgroundPolicy::from_profile(&f.profile).unwrap(),
            BackgroundPolicy::Hours(_)
        ));
        assert_eq!(source_manifest(&f.source), manifest);
    }
}
