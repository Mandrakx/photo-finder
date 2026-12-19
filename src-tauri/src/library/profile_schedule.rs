use crate::background_policy::{BackgroundDecision, BackgroundPolicy, LoadThresholds, LowUsage};
use crate::background_schedule::{WeeklySchedule, WeeklyWindow};
use chrono::NaiveTime;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{self, Write};
use std::path::Path;
use std::time::Duration;

#[derive(Serialize)]
pub struct FaceScheduleWait {
    #[serde(flatten)]
    pub(super) condition: FaceWaitCondition,
    pub(super) job_ids: Vec<String>,
}

#[derive(Serialize)]
#[serde(untagged)]
pub(super) enum FaceWaitCondition {
    Schedule { day: String, time: String },
    LowUsage(crate::background_policy::LowUsageWait),
}

impl FaceWaitCondition {
    pub(super) fn from_decision(decision: BackgroundDecision) -> Option<Self> {
        match decision {
            BackgroundDecision::Allowed => None,
            BackgroundDecision::WaitUntil { day, time } => Some(Self::Schedule {
                day: day.to_string(),
                time: time.format("%H:%M").to_string(),
            }),
            BackgroundDecision::WaitForLowUsage(wait) => Some(Self::LowUsage(wait)),
        }
    }
}

#[derive(Default, Deserialize, Serialize)]
pub struct ScheduleSettings {
    #[serde(
        default,
        rename = "planningEnabled",
        skip_serializing_if = "Option::is_none"
    )]
    planning_enabled: Option<bool>,
    pub enabled: bool,
    pub windows: Vec<ScheduleWindow>,
    #[serde(default, rename = "lowUsage", skip_serializing_if = "Option::is_none")]
    pub low_usage: Option<LowUsageSettings>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LowUsageSettings {
    enabled: bool,
    idle_seconds: u32,
    cpu_resume: u8,
    cpu_suspend: u8,
    gpu_resume: u8,
    gpu_suspend: u8,
}

impl LowUsageSettings {
    fn policy(&self) -> io::Result<LowUsage> {
        let invalid = |_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Réglage de faible utilisation invalide.",
            )
        };
        LowUsage::new(
            Duration::from_secs(u64::from(self.idle_seconds)),
            Duration::from_secs(4),
            Duration::from_secs(5),
            LoadThresholds::new(self.cpu_resume, self.cpu_suspend).map_err(invalid)?,
            LoadThresholds::new(self.gpu_resume, self.gpu_suspend).map_err(invalid)?,
        )
        .map_err(invalid)
    }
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
        if self.planning_enabled == Some(false) {
            return Ok(BackgroundPolicy::Disabled);
        }
        let usage = self.low_usage.as_ref().filter(|settings| settings.enabled);
        Ok(match (self.enabled, usage) {
            (false, None) => BackgroundPolicy::Disabled,
            (true, None) => BackgroundPolicy::Hours(self.schedule()?),
            (false, Some(settings)) => BackgroundPolicy::LowUsage(settings.policy()?),
            (true, Some(settings)) => {
                BackgroundPolicy::HoursAndLowUsage(self.schedule()?, settings.policy()?)
            }
        })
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
        self.save_background_settings(enabled, windows, None)
    }

    pub fn save_background_settings(
        &self,
        enabled: bool,
        windows: Option<Vec<ScheduleWindow>>,
        low_usage: Option<LowUsageSettings>,
    ) -> io::Result<ScheduleSettings> {
        self.save_planning_settings(enabled, windows, low_usage, None)
    }

    pub fn save_planning_settings(
        &self,
        enabled: bool,
        windows: Option<Vec<ScheduleWindow>>,
        low_usage: Option<LowUsageSettings>,
        planning_enabled: Option<bool>,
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
        if let Some(usage) = low_usage {
            usage.policy()?;
            section["lowUsage"] = json!(usage);
            saved.low_usage = Some(usage);
        }
        if let Some(planning_enabled) = planning_enabled {
            if planning_enabled && !enabled && !saved.low_usage.as_ref().is_some_and(|s| s.enabled)
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Choisissez une condition de planification.",
                ));
            }
            saved.planning_enabled = Some(planning_enabled);
            section["planningEnabled"] = json!(planning_enabled);
        }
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
    fn legacy_schedule_edits_preserve_low_usage_and_reject_invalid_thresholds() {
        let f = Fixture::new();
        let library = Library::open(&f.profile).unwrap();
        let usage = json!({"enabled": true, "idleSeconds": 5, "cpuResume": 20, "cpuSuspend": 40,
                           "gpuResume": 10, "gpuSuspend": 30});
        let windows = json!([{"day":"Mon","start":"22:00","end":"07:00"}]);
        library
            .save_background_settings(
                true,
                Some(serde_json::from_value(windows).unwrap()),
                Some(serde_json::from_value(usage.clone()).unwrap()),
            )
            .unwrap();
        assert!(matches!(
            BackgroundPolicy::from_profile(&f.profile).unwrap(),
            BackgroundPolicy::HoursAndLowUsage(_, _)
        ));
        let path = f.profile.join("config/settings.json");
        let before = std::fs::read(&path).unwrap();
        for (field, value) in [("cpuSuspend", 20), ("idleSeconds", 0), ("gpuSuspend", 101)] {
            let mut invalid = usage.clone();
            invalid[field] = json!(value);
            let result = library.save_background_settings(
                false,
                None,
                Some(serde_json::from_value(invalid).unwrap()),
            );
            assert_eq!(result.err().unwrap().kind(), io::ErrorKind::InvalidInput);
            assert_eq!(std::fs::read(&path).unwrap(), before);
        }
        library.save_background_schedule(false, None).unwrap();
        drop(library);
        let reopened = Library::open(&f.profile).unwrap();
        assert_eq!(
            json!(reopened.background_schedule().unwrap().low_usage),
            usage
        );
        assert!(matches!(
            BackgroundPolicy::from_profile(&f.profile).unwrap(),
            BackgroundPolicy::LowUsage(_)
        ));
    }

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
