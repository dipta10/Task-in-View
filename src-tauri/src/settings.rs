use serde::{Deserialize, Serialize};
use std::{fs, io::ErrorKind, path::PathBuf, time::Duration};

#[derive(Deserialize, Serialize)]
pub struct Settings {
    tasks: Vec<String>,
    selected: Option<usize>,
    minutes: u16,
    #[serde(default = "default_duration_ms")]
    duration_ms: u16,
    #[serde(default)]
    dismiss_on_escape: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            tasks: Vec::new(),
            selected: None,
            minutes: 5,
            duration_ms: default_duration_ms(),
            dismiss_on_escape: false,
        }
    }
}

impl Settings {
    fn validate(&self) -> Result<(), String> {
        validate_interval(self.minutes)?;
        validate_duration(self.duration_ms)?;
        for task in &self.tasks {
            validate_title(task)?;
        }
        if self.selected.is_some_and(|index| index >= self.tasks.len()) {
            return Err("Select a task from the list.".into());
        }
        Ok(())
    }
}

pub fn validate_title(title: &str) -> Result<(), String> {
    if title.trim().is_empty() || title.chars().count() > 120 || title.contains('\0') {
        return Err("Enter a task title between 1 and 120 characters.".into());
    }
    Ok(())
}

pub fn validate_interval(minutes: u16) -> Result<(), String> {
    if !(1..=1440).contains(&minutes) {
        return Err("Enter a whole number from 1 to 1440 minutes.".into());
    }
    Ok(())
}

pub const fn default_duration_ms() -> u16 {
    2500
}

pub fn validate_duration(milliseconds: u16) -> Result<Duration, String> {
    if !(500..=30_000).contains(&milliseconds) || !milliseconds.is_multiple_of(500) {
        return Err("Enter a duration from 0.5 to 30 seconds in half-second steps.".into());
    }
    Ok(Duration::from_millis(u64::from(milliseconds)))
}

pub struct SettingsFile {
    directory: PathBuf,
}

impl SettingsFile {
    pub fn new(directory: PathBuf) -> Self {
        Self { directory }
    }

    pub fn load(&self) -> Result<Settings, String> {
        let data = match fs::read(self.directory.join("settings.json")) {
            Ok(data) => data,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Settings::default()),
            Err(error) => return Err(format!("Could not read saved tasks. {error}")),
        };
        let settings: Settings = serde_json::from_slice(&data)
            .map_err(|error| format!("Could not read saved tasks. {error}"))?;
        settings.validate()?;
        Ok(settings)
    }

    pub fn save(&self, settings: &Settings) -> Result<(), String> {
        settings.validate()?;
        let data = serde_json::to_vec_pretty(settings)
            .map_err(|error| format!("Could not save settings. {error}"))?;
        let write_error = |error| format!("Could not save settings. {error}");
        fs::create_dir_all(&self.directory).map_err(write_error)?;

        let temp = self
            .directory
            .join(format!("settings.{}.tmp", std::process::id()));
        let result = fs::write(&temp, data)
            .and_then(|()| fs::rename(&temp, self.directory.join("settings.json")));
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result.map_err(write_error)
    }
}
