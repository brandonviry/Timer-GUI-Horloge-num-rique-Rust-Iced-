//! Thème JSON et conversion vers types Iced

use serde::{Deserialize, Serialize};
use iced::Color;
use std::{fs, path::Path};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ThemeError {
    #[error("Erreur d’E/S: {0}")]
    Io(#[from] std::io::Error),
    #[error("Erreur JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Couleur invalide: {0}")]
    InvalidColor(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub name: Option<String>,
    #[serde(default)] pub background: Background,
    #[serde(default)] pub foreground: Foreground,
    #[serde(default)] pub layout: Layout,
    #[serde(default)] pub clock_style: ClockStyle,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            name: Some("Default Dark".into()),
            background: Background { kind: BackgroundKind::Solid, color: Some("#101317".into()), ..Default::default() },
            foreground: Foreground { time_color: Some("#E6EDF3".into()), date_color: Some("#9DA7B1".into()), accent_color: Some("#3B82F6".into()) },
            layout: Layout::default(),
            clock_style: ClockStyle::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackgroundKind { Solid, LinearGradient }

impl Default for BackgroundKind {
    fn default() -> Self { BackgroundKind::Solid }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Background {
    #[serde(default = "default_bg_kind")] pub kind: BackgroundKind,
    #[serde(default)] pub color: Option<String>,
    #[serde(default)] pub from: Option<String>,
    #[serde(default)] pub to: Option<String>,
    #[serde(default)] pub angle: Option<f32>,
}
fn default_bg_kind() -> BackgroundKind { BackgroundKind::Solid }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Foreground {
    pub time_color: Option<String>,
    pub date_color: Option<String>,
    pub accent_color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Layout {
    #[serde(default = "default_padding")] pub padding: u16,
    #[serde(default = "default_spacing")] pub spacing: u16,
    #[serde(default = "default_radius")] pub corner_radius: u16,
    #[serde(default)] pub shadow: bool,
}
fn default_padding() -> u16 { 16 }
fn default_spacing() -> u16 { 8 }
fn default_radius() -> u16 { 12 }
impl Default for Layout { fn default() -> Self { Self { padding: 16, spacing: 8, corner_radius: 12, shadow: true } } }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClockStyle {
    #[serde(default = "default_digit_spacing")] pub digit_spacing: u16,
    #[serde(default)] pub colon_blink: bool,
    #[serde(default = "default_align")] pub align: Align,
}
fn default_digit_spacing() -> u16 { 2 }
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align { Left, Center, Right }
fn default_align() -> Align { Align::Center }
impl Default for ClockStyle { fn default() -> Self { Self { digit_spacing: 2, colon_blink: true, align: Align::Center } } }

pub struct ThemeColors {
    pub bg: Color,
    pub time: Color,
    pub date: Color,
    pub accent: Color,
}

impl ThemeConfig {
    pub fn load(path: &Path) -> Result<Self, ThemeError> {
        let text = fs::read_to_string(path)?;
        let mut cfg: ThemeConfig = serde_json::from_str(&text)?;
        // Merge with defaults to ensure sensible values
        let default = ThemeConfig::default();
        if cfg.background.color.is_none() && matches!(cfg.background.kind, BackgroundKind::Solid) {
            cfg.background.color = default.background.color;
        }
        if cfg.foreground.time_color.is_none() { cfg.foreground.time_color = default.foreground.time_color; }
        if cfg.foreground.date_color.is_none() { cfg.foreground.date_color = default.foreground.date_color; }
        if cfg.foreground.accent_color.is_none() { cfg.foreground.accent_color = default.foreground.accent_color; }
        Ok(cfg)
    }

    pub fn colors(&self) -> Result<ThemeColors, ThemeError> {
        let bg = parse_color(self.background.color.as_deref().unwrap_or("#101317"))?;
        let time = parse_color(self.foreground.time_color.as_deref().unwrap_or("#E6EDF3"))?;
        let date = parse_color(self.foreground.date_color.as_deref().unwrap_or("#9DA7B1"))?;
        let accent = parse_color(self.foreground.accent_color.as_deref().unwrap_or("#3B82F6"))?;
        Ok(ThemeColors { bg, time, date, accent })
    }
}

pub fn parse_color(s: &str) -> Result<Color, ThemeError> {
    let s = s.trim();
    let s = s.strip_prefix('#').unwrap_or(s);
    match s.len() {
        6 => {
            let r = u8::from_str_radix(&s[0..2], 16).ok();
            let g = u8::from_str_radix(&s[2..4], 16).ok();
            let b = u8::from_str_radix(&s[4..6], 16).ok();
            match (r, g, b) {
                (Some(r), Some(g), Some(b)) => Ok(Color::from_rgba8(r, g, b, 1.0)),
                _ => Err(ThemeError::InvalidColor(s.to_string())),
            }
        }
        8 => {
            let r = u8::from_str_radix(&s[0..2], 16).ok();
            let g = u8::from_str_radix(&s[2..4], 16).ok();
            let b = u8::from_str_radix(&s[4..6], 16).ok();
            let a = u8::from_str_radix(&s[6..8], 16).ok();
            match (r, g, b, a) {
                (Some(r), Some(g), Some(b), Some(a)) => Ok(Color::from_rgba8(r, g, b, (a as f32) / 255.0)),
                _ => Err(ThemeError::InvalidColor(s.to_string())),
            }
        }
        _ => Err(ThemeError::InvalidColor(s.to_string())),
    }
}
