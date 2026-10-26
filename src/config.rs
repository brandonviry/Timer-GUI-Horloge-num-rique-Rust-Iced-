//! Chargement et validation de la configuration JSON.

use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Fichier introuvable: {0}")]
    NotFound(String),
    #[error("Erreur d’E/S: {0}")]
    Io(#[from] std::io::Error),
    #[error("Erreur JSON: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default = "default_locale")]
    pub locale: String,
    #[serde(default)]
    pub time: TimeOptions,
    #[serde(default)]
    pub window: WindowOptions,
    #[serde(default)]
    pub theme: ThemeRef,
    #[serde(default)]
    pub clocks: Vec<ClockDef>,
    #[serde(default)]
    pub font: FontOptions,
}

fn default_version() -> u32 {
    1
}
fn default_locale() -> String {
    "fr-FR".to_string()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            locale: default_locale(),
            time: TimeOptions::default(),
            window: WindowOptions::default(),
            theme: ThemeRef::default(),
            clocks: vec![
                ClockDef {
                    label: "Local".into(),
                    timezone: "local".into(),
                    enabled: true,
                },
                ClockDef {
                    label: "Paris".into(),
                    timezone: "Europe/Paris".into(),
                    enabled: true,
                },
                ClockDef {
                    label: "New York".into(),
                    timezone: "America/New_York".into(),
                    enabled: true,
                },
                ClockDef {
                    label: "Tokyo".into(),
                    timezone: "Asia/Tokyo".into(),
                    enabled: true,
                },
                ClockDef {
                    label: "Londres".into(),
                    timezone: "Europe/London".into(),
                    enabled: true,
                },
            ],
            font: FontOptions::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeOptions {
    #[serde(default = "default_use_24h")]
    pub use_24h: bool,
    #[serde(default = "default_show_seconds")]
    pub show_seconds: bool,
    #[serde(default = "default_date_format")]
    pub date_format: String,
}

fn default_use_24h() -> bool {
    true
}
fn default_show_seconds() -> bool {
    true
}
fn default_date_format() -> String {
    "EEEE d MMMM yyyy".to_string()
}

impl Default for TimeOptions {
    fn default() -> Self {
        Self {
            use_24h: true,
            show_seconds: true,
            date_format: default_date_format(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowOptions {
    #[serde(default = "default_width")]
    pub width: u32,
    #[serde(default = "default_height")]
    pub height: u32,
    #[serde(default)]
    pub always_on_top: bool,
    #[serde(default = "default_decorations")]
    pub decorations: bool,
    #[serde(default)]
    pub fullscreen: bool,
}

fn default_width() -> u32 {
    1080
}
fn default_height() -> u32 {
    680
}
fn default_decorations() -> bool {
    true
}

impl Default for WindowOptions {
    fn default() -> Self {
        Self {
            width: 1080,
            height: 680,
            always_on_top: false,
            decorations: true,
            fullscreen: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeRef {
    #[serde(default = "default_theme_path")]
    pub active: String,
}
fn default_theme_path() -> String {
    "assets/themes/nord.json".to_string()
}
impl Default for ThemeRef {
    fn default() -> Self {
        Self {
            active: default_theme_path(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClockDef {
    pub label: String,
    pub timezone: String,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}
fn default_enabled() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontOptions {
    #[serde(default)]
    pub family_path: Option<String>,
    #[serde(default = "default_size_main")]
    pub size_main: u16,
    #[serde(default = "default_size_date")]
    pub size_date: u16,
}

fn default_size_main() -> u16 {
    88
}
fn default_size_date() -> u16 {
    22
}

impl Default for FontOptions {
    fn default() -> Self {
        Self {
            family_path: None,
            size_main: 88,
            size_date: 22,
        }
    }
}

impl Config {
    pub fn load(path: impl Into<PathBuf>) -> Result<Self, ConfigError> {
        let path = path.into();
        if !path.exists() {
            return Err(ConfigError::NotFound(path.to_string_lossy().to_string()));
        }
        let text = fs::read_to_string(&path)?;
        let cfg: Config = serde_json::from_str(&text)?;
        Ok(cfg)
    }
}
