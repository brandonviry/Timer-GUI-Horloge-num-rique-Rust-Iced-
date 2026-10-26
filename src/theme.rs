//! Thème JSON, dégradés, glassmorphisme et feuilles de style Iced personnalisées.

use iced::widget::{button, container, pick_list};
use iced::{overlay, Background, Border, Color, Gradient, Radians, Shadow, Vector};
use serde::{Deserialize, Serialize};
use std::{fmt, fs, path::Path, rc::Rc};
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeChoice {
    pub name: String,
    pub path: String,
}

impl fmt::Display for ThemeChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub name: Option<String>,
    #[serde(default)]
    pub background: BackgroundConfig,
    #[serde(default)]
    pub foreground: Foreground,
    #[serde(default)]
    pub layout: Layout,
    #[serde(default)]
    pub clock_style: ClockStyle,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            name: Some("Nord Studio".into()),
            background: BackgroundConfig {
                kind: BackgroundKind::LinearGradient,
                color: Some("#1E2430".into()),
                from: Some("#191E29".into()),
                to: Some("#2E3440".into()),
                angle: Some(135.0),
            },
            foreground: Foreground {
                time_color: Some("#ECEFF4".into()),
                date_color: Some("#D8DEE9".into()),
                accent_color: Some("#88C0D0".into()),
            },
            layout: Layout::default(),
            clock_style: ClockStyle::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackgroundKind {
    Solid,
    LinearGradient,
}

impl Default for BackgroundKind {
    fn default() -> Self {
        BackgroundKind::Solid
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BackgroundConfig {
    #[serde(default = "default_bg_kind")]
    pub kind: BackgroundKind,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
    #[serde(default)]
    pub angle: Option<f32>,
}

fn default_bg_kind() -> BackgroundKind {
    BackgroundKind::Solid
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Foreground {
    pub time_color: Option<String>,
    pub date_color: Option<String>,
    pub accent_color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Layout {
    #[serde(default = "default_padding")]
    pub padding: u16,
    #[serde(default = "default_spacing")]
    pub spacing: u16,
    #[serde(default = "default_radius")]
    pub corner_radius: u16,
    #[serde(default = "default_shadow")]
    pub shadow: bool,
}

fn default_padding() -> u16 {
    24
}
fn default_spacing() -> u16 {
    14
}
fn default_radius() -> u16 {
    16
}
fn default_shadow() -> bool {
    true
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            padding: 24,
            spacing: 14,
            corner_radius: 16,
            shadow: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClockStyle {
    #[serde(default = "default_digit_spacing")]
    pub digit_spacing: u16,
    #[serde(default = "default_colon_blink")]
    pub colon_blink: bool,
    #[serde(default = "default_align")]
    pub align: Align,
}

fn default_digit_spacing() -> u16 {
    2
}
fn default_colon_blink() -> bool {
    true
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    Left,
    Center,
    Right,
}

fn default_align() -> Align {
    Align::Center
}

impl Default for ClockStyle {
    fn default() -> Self {
        Self {
            digit_spacing: 2,
            colon_blink: true,
            align: Align::Center,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThemeColors {
    pub bg: Color,
    pub bg_from: Color,
    pub bg_to: Color,
    pub bg_angle_deg: f32,
    pub time: Color,
    pub date: Color,
    pub accent: Color,
    pub is_light: bool,
}

impl ThemeColors {
    /// Génère le fond principal (dégradé riche ou teinte ambiante).
    pub fn window_background(&self) -> Background {
        let angle_rad = self.bg_angle_deg.to_radians();
        let mid = mix_color(self.bg_from, self.bg_to, 0.5);
        let accent_tint = mix_color(mid, self.accent, if self.is_light { 0.05 } else { 0.08 });
        let linear = Gradient::Linear(
            iced::gradient::Linear::new(Radians(angle_rad))
                .add_stop(0.0, self.bg_from)
                .add_stop(0.55, accent_tint)
                .add_stop(1.0, self.bg_to),
        );
        Background::Gradient(linear)
    }

    /// Surface glassmorphique principale (carte Hero).
    pub fn hero_surface(&self) -> Color {
        if self.is_light {
            with_alpha(mix_color(Color::WHITE, self.accent, 0.04), 0.82)
        } else {
            let base = lighten(self.bg, 0.06);
            with_alpha(mix_color(base, self.accent, 0.07), 0.78)
        }
    }

    /// Surface interne pour les tuiles de chiffres de l'horloge principale.
    pub fn digit_tile_surface(&self) -> Color {
        if self.is_light {
            with_alpha(mix_color(self.bg, self.accent, 0.06), 0.65)
        } else {
            let darker = darken(self.bg, 0.18);
            with_alpha(mix_color(darker, self.accent, 0.06), 0.72)
        }
    }

    /// Surface d'une carte d'horloge monde.
    pub fn card_surface(&self) -> Color {
        if self.is_light {
            with_alpha(Color::WHITE, 0.76)
        } else {
            let elevated = lighten(self.bg, 0.055);
            with_alpha(mix_color(elevated, self.accent, 0.05), 0.74)
        }
    }

    /// Surface de la barre supérieure.
    pub fn topbar_surface(&self) -> Color {
        if self.is_light {
            with_alpha(Color::WHITE, 0.72)
        } else {
            let elevated = lighten(self.bg, 0.045);
            with_alpha(mix_color(elevated, self.accent, 0.04), 0.68)
        }
    }

    /// Couleur de bordure subtile.
    pub fn border_subtle(&self) -> Color {
        if self.is_light {
            with_alpha(mix_color(self.date, self.accent, 0.35), 0.25)
        } else {
            with_alpha(mix_color(self.time, self.accent, 0.55), 0.20)
        }
    }

    /// Couleur de bordure accentuée (Hero / focus).
    pub fn border_accent(&self) -> Color {
        with_alpha(self.accent, if self.is_light { 0.38 } else { 0.42 })
    }

    /// Ombre portée adaptée au thème.
    pub fn shadow(&self, enabled: bool, elevation: f32) -> Shadow {
        if !enabled {
            return Shadow::default();
        }
        let shadow_col = if self.is_light {
            with_alpha(darken(self.accent, 0.65), 0.14)
        } else {
            Color::from_rgba(0.0, 0.0, 0.0, 0.48)
        };
        Shadow {
            color: shadow_col,
            offset: Vector::new(0.0, elevation * 0.45),
            blur_radius: elevation * 1.6,
        }
    }
}

impl ThemeConfig {
    pub fn load(path: &Path) -> Result<Self, ThemeError> {
        let text = fs::read_to_string(path)?;
        let mut cfg: ThemeConfig = serde_json::from_str(&text)?;
        let default = ThemeConfig::default();
        if cfg.background.color.is_none() {
            cfg.background.color = default.background.color;
        }
        if cfg.foreground.time_color.is_none() {
            cfg.foreground.time_color = default.foreground.time_color;
        }
        if cfg.foreground.date_color.is_none() {
            cfg.foreground.date_color = default.foreground.date_color;
        }
        if cfg.foreground.accent_color.is_none() {
            cfg.foreground.accent_color = default.foreground.accent_color;
        }
        Ok(cfg)
    }

    pub fn colors(&self) -> Result<ThemeColors, ThemeError> {
        let bg = parse_color(self.background.color.as_deref().unwrap_or("#101317"))?;
        let time = parse_color(self.foreground.time_color.as_deref().unwrap_or("#E6EDF3"))?;
        let date = parse_color(self.foreground.date_color.as_deref().unwrap_or("#9DA7B1"))?;
        let accent = parse_color(self.foreground.accent_color.as_deref().unwrap_or("#3B82F6"))?;

        let luminance = 0.2126 * bg.r + 0.7152 * bg.g + 0.0722 * bg.b;
        let is_light = luminance > 0.55;

        let (bg_from, bg_to) = match self.background.kind {
            BackgroundKind::LinearGradient => {
                let from = self
                    .background
                    .from
                    .as_deref()
                    .map(parse_color)
                    .transpose()?
                    .unwrap_or_else(|| if is_light { lighten(bg, 0.04) } else { darken(bg, 0.22) });
                let to = self
                    .background
                    .to
                    .as_deref()
                    .map(parse_color)
                    .transpose()?
                    .unwrap_or_else(|| {
                        if is_light {
                            mix_color(darken(bg, 0.05), accent, 0.08)
                        } else {
                            mix_color(lighten(bg, 0.08), accent, 0.12)
                        }
                    });
                (from, to)
            }
            BackgroundKind::Solid => {
                // Même en mode "solid", on génère une subtile profondeur studio autour de la couleur de base
                let from = if is_light {
                    lighten(bg, 0.02)
                } else {
                    darken(bg, 0.16)
                };
                let to = if is_light {
                    mix_color(darken(bg, 0.04), accent, 0.06)
                } else {
                    mix_color(lighten(bg, 0.06), accent, 0.10)
                };
                (from, to)
            }
        };

        let bg_angle_deg = self.background.angle.unwrap_or(135.0);

        Ok(ThemeColors {
            bg,
            bg_from,
            bg_to,
            bg_angle_deg,
            time,
            date,
            accent,
            is_light,
        })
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
                (Some(r), Some(g), Some(b), Some(a)) => {
                    Ok(Color::from_rgba8(r, g, b, (a as f32) / 255.0))
                }
                _ => Err(ThemeError::InvalidColor(s.to_string())),
            }
        }
        _ => Err(ThemeError::InvalidColor(s.to_string())),
    }
}

pub fn with_alpha(mut c: Color, a: f32) -> Color {
    c.a = a.clamp(0.0, 1.0);
    c
}

pub fn mix_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

pub fn lighten(c: Color, amount: f32) -> Color {
    mix_color(c, Color::WHITE, amount)
}

pub fn darken(c: Color, amount: f32) -> Color {
    mix_color(c, Color::BLACK, amount)
}

// --- Feuilles de style personnalisées pour boutons et sélecteurs ---

#[derive(Debug, Clone, Copy)]
pub struct PillButtonStyle {
    pub colors: ThemeColors,
    pub active_toggle: bool,
    pub radius: f32,
}

impl button::StyleSheet for PillButtonStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> button::Appearance {
        let bg = if self.active_toggle {
            with_alpha(self.colors.accent, if self.colors.is_light { 0.20 } else { 0.26 })
        } else if self.colors.is_light {
            with_alpha(self.colors.bg, 0.55)
        } else {
            with_alpha(lighten(self.colors.bg, 0.08), 0.55)
        };

        let border_col = if self.active_toggle {
            with_alpha(self.colors.accent, 0.75)
        } else {
            self.colors.border_subtle()
        };

        let text_col = if self.active_toggle {
            if self.colors.is_light {
                darken(self.colors.accent, 0.25)
            } else {
                lighten(self.colors.accent, 0.22)
            }
        } else {
            self.colors.time
        };

        button::Appearance {
            background: Some(Background::Color(bg)),
            border: Border {
                color: border_col,
                width: 1.0,
                radius: self.radius.into(),
            },
            text_color: text_col,
            shadow: Shadow::default(),
            shadow_offset: Vector::default(),
        }
    }

    fn hovered(&self, style: &Self::Style) -> button::Appearance {
        let mut base = self.active(style);
        let bg = if self.active_toggle {
            with_alpha(self.colors.accent, if self.colors.is_light { 0.30 } else { 0.38 })
        } else {
            with_alpha(self.colors.accent, 0.16)
        };
        base.background = Some(Background::Color(bg));
        base.border.color = with_alpha(self.colors.accent, 0.85);
        base.text_color = self.colors.time;
        base
    }

    fn pressed(&self, style: &Self::Style) -> button::Appearance {
        let mut base = self.hovered(style);
        base.background = Some(Background::Color(with_alpha(self.colors.accent, 0.42)));
        base
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePickListStyle {
    pub colors: ThemeColors,
    pub radius: f32,
}

impl pick_list::StyleSheet for ThemePickListStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &<Self as pick_list::StyleSheet>::Style) -> pick_list::Appearance {
        let bg = if self.colors.is_light {
            with_alpha(Color::WHITE, 0.88)
        } else {
            with_alpha(lighten(self.colors.bg, 0.09), 0.88)
        };
        pick_list::Appearance {
            text_color: self.colors.time,
            placeholder_color: self.colors.date,
            handle_color: self.colors.accent,
            background: Background::Color(bg),
            border: Border {
                radius: self.radius.into(),
                width: 1.0,
                color: with_alpha(self.colors.accent, 0.45),
            },
        }
    }

    fn hovered(&self, style: &<Self as pick_list::StyleSheet>::Style) -> pick_list::Appearance {
        let mut base = self.active(style);
        base.border.color = with_alpha(self.colors.accent, 0.90);
        base.background = Background::Color(with_alpha(
            mix_color(self.colors.bg, self.colors.accent, 0.16),
            0.94,
        ));
        base
    }
}

impl overlay::menu::StyleSheet for ThemePickListStyle {
    type Style = iced::Theme;

    fn appearance(&self, _style: &Self::Style) -> overlay::menu::Appearance {
        let bg = if self.colors.is_light {
            with_alpha(Color::WHITE, 0.98)
        } else {
            with_alpha(lighten(self.colors.bg, 0.07), 0.98)
        };
        overlay::menu::Appearance {
            text_color: self.colors.time,
            background: Background::Color(bg),
            border: Border {
                width: 1.0,
                radius: self.radius.into(),
                color: with_alpha(self.colors.accent, 0.55),
            },
            selected_text_color: if self.colors.is_light {
                Color::WHITE
            } else {
                self.colors.time
            },
            selected_background: Background::Color(with_alpha(
                self.colors.accent,
                if self.colors.is_light { 0.85 } else { 0.35 },
            )),
        }
    }
}

impl ThemeColors {
    pub fn pill_button(&self, active_toggle: bool, radius: f32) -> iced::theme::Button {
        iced::theme::Button::Custom(Box::new(PillButtonStyle {
            colors: *self,
            active_toggle,
            radius,
        }))
    }

    pub fn pick_list_style(&self, radius: f32) -> iced::theme::PickList {
        let style = Rc::new(ThemePickListStyle {
            colors: *self,
            radius,
        });
        iced::theme::PickList::Custom(style.clone(), style)
    }

    pub fn hero_card_style(&self, radius: f32, shadow_on: bool) -> iced::theme::Container {
        let colors = *self;
        container::Appearance {
            text_color: Some(colors.time),
            background: Some(Background::Color(colors.hero_surface())),
            border: Border {
                radius: radius.into(),
                width: 1.5,
                color: colors.border_accent(),
            },
            shadow: colors.shadow(shadow_on, 18.0),
        }
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_all_theme_files_valid() {
        let rd = std::fs::read_dir("assets/themes").expect("dossier assets/themes introuvable");
        let mut count = 0;
        for entry in rd.flatten() {
            let p: PathBuf = entry.path();
            if p.extension().and_then(|s| s.to_str()) == Some("json") {
                let tc = ThemeConfig::load(&p)
                    .unwrap_or_else(|e| panic!("Échec chargement thème {:?}: {}", p, e));
                let _colors = tc
                    .colors()
                    .unwrap_or_else(|e| panic!("Couleurs invalides dans {:?}: {}", p, e));
                count += 1;
            }
        }
        assert!(count >= 11, "Au moins 11 thèmes doivent être présents");
    }
}

