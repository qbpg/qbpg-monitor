use std::{env, fs, io, path::PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub lang: String,
    pub theme: String,
    pub refresh: u64,
    pub mouse: bool,
    pub color: bool,
    pub panel_percent: u16,
    pub cpu_alert: f64,
    pub memory_alert: f64,
    pub temperature_alert: f64,
    pub disk_alert: f64,
    pub alert_seconds: u64,
    pub history_points: usize,
    pub custom_background: String,
    pub custom_accent: String,
    pub custom_text: String,
    pub panel_style: String,
    pub dashboard_panels: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            lang: "en".into(),
            theme: "purple".into(),
            refresh: 1000,
            mouse: true,
            color: true,
            panel_percent: 36,
            cpu_alert: 90.0,
            memory_alert: 90.0,
            temperature_alert: 85.0,
            disk_alert: 95.0,
            alert_seconds: 10,
            history_points: 3600,
            custom_background: "#0C0812".into(),
            custom_accent: "#A855F7".into(),
            custom_text: "#E6E1EE".into(),
            panel_style: "rounded".into(),
            dashboard_panels: ["cpu", "memory", "network", "storage"]
                .map(String::from)
                .into(),
        }
    }
}

pub const THEMES: [&str; 10] = [
    "patrol",
    "purple",
    "amoled",
    "midnight",
    "ocean",
    "ember",
    "graphite",
    "monochrome",
    "contrast",
    "custom",
];
pub const PANEL_STYLES: [&str; 3] = ["rounded", "square", "minimal"];
pub const DASHBOARD_PANELS: [&str; 5] = ["cpu", "memory", "network", "storage", "processes"];

pub fn rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let hex = hex.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    Some((
        u8::from_str_radix(&hex[0..2], 16).ok()?,
        u8::from_str_radix(&hex[2..4], 16).ok()?,
        u8::from_str_radix(&hex[4..6], 16).ok()?,
    ))
}

pub fn path() -> io::Result<PathBuf> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|value| value.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "XDG_CONFIG_HOME / HOME"))?;
    Ok(base.join("qbpg-monitor").join("config.toml"))
}

impl Config {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        match fs::read_to_string(path()?) {
            Ok(raw) => Ok(toml::from_str(&raw)?),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error.into()),
        }
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        if !["en", "fr"].contains(&self.lang.as_str()) {
            return Err("lang");
        }
        if !THEMES.contains(&self.theme.as_str()) {
            return Err("theme");
        }
        if !PANEL_STYLES.contains(&self.panel_style.as_str()) {
            return Err("panel_style");
        }
        if self.dashboard_panels.is_empty()
            || self
                .dashboard_panels
                .iter()
                .any(|panel| !DASHBOARD_PANELS.contains(&panel.as_str()))
            || self
                .dashboard_panels
                .iter()
                .enumerate()
                .any(|(i, panel)| self.dashboard_panels[..i].contains(panel))
        {
            return Err("dashboard_panels");
        }
        for (key, value) in [
            ("custom_background", &self.custom_background),
            ("custom_accent", &self.custom_accent),
            ("custom_text", &self.custom_text),
        ] {
            if rgb(value).is_none() {
                return Err(key);
            }
        }
        if !(250..=60_000).contains(&self.refresh) {
            return Err("refresh");
        }
        if !(20..=75).contains(&self.panel_percent) {
            return Err("panel_percent");
        }
        if !(1..=600).contains(&self.alert_seconds) || !(60..=10_000).contains(&self.history_points)
        {
            return Err("alert_seconds / history_points");
        }
        for (name, threshold) in [
            ("cpu_alert", self.cpu_alert),
            ("memory_alert", self.memory_alert),
            ("temperature_alert", self.temperature_alert),
            ("disk_alert", self.disk_alert),
        ] {
            if !(1.0..=100.0).contains(&threshold) {
                return Err(name);
            }
        }
        Ok(())
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        use std::{io::Write, os::unix::fs::OpenOptionsExt};

        self.validate()?;
        let path = path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temporary)?;
        let result = (|| {
            file.write_all(toml::to_string_pretty(self)?.as_bytes())?;
            file.sync_all()?;
            fs::rename(&temporary, &path)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(temporary);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_configuration_uses_new_defaults() {
        let config: Config = toml::from_str("lang = \"fr\"\nrefresh = 250").unwrap();
        config.validate().unwrap();
        assert_eq!(rgb(&config.custom_accent), Some((168, 85, 247)));
        assert!(rgb("#0é000").is_none());
    }

    #[test]
    fn invalid_threshold_and_unknown_fields_are_rejected() {
        let config = Config {
            memory_alert: f64::NAN,
            ..Config::default()
        };
        assert_eq!(config.validate(), Err("memory_alert"));
        assert!(toml::from_str::<Config>("typo = true").is_err());
    }
}
