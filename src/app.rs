//! Logique principale de l’application (Iced Application)

use crate::config::{Config, ConfigError};
use crate::theme::{ThemeConfig, ThemeError};
use crate::timezones::{self, WorldClock, Zone};
use chrono::Timelike;

use iced::{Application, Command, Element, Subscription};
use iced::widget::{column, row, container, text, pick_list, Column, Row, Container, Text};
use iced::time;
use iced::Length;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    ConfigReloaded(Result<(Config, ThemeConfig), String>),
    ThemePicked(String),
}

pub struct ClockApp {
    cfg_path: PathBuf,
    cfg: Config,
    theme: ThemeConfig,
    world: Vec<WorldClock>,
    themes: Vec<String>,
    now_system: SystemTime,
    last_cfg_mtime: Option<SystemTime>,
    last_theme_mtime: Option<SystemTime>,
}

impl Application for ClockApp {
    type Executor = iced::executor::Default;
    type Message = Message;
    type Theme = iced::Theme;
    type Flags = ();

    fn new(_flags: Self::Flags) -> (Self, Command<Self::Message>) {
        let cfg_path = PathBuf::from("config.json");
        let (cfg, theme) = load_all(&cfg_path).unwrap_or_else(|e| {
            eprintln!("[WARN] {}", e);
            (Config::default(), ThemeConfig::default())
        });
        let world = build_world_clocks(&cfg);
        let themes = list_theme_files("assets/themes");
        let (last_cfg_mtime, last_theme_mtime) = file_times(&cfg_path, theme_path(&cfg));

        
        (
            Self {
                cfg_path,
                cfg,
                theme,
                world,
                themes,
                now_system: SystemTime::now(),
                last_cfg_mtime,
                last_theme_mtime,
                
            },
            Command::none(),
        )
    }

    fn title(&self) -> String {
        "Timer GUI — Horloge".into()
    }

    fn update(&mut self, message: Self::Message) -> Command<Self::Message> {
        match message {
            Message::Tick => {
                self.now_system = SystemTime::now();

                // Polling: détecter changements fichiers toutes les secondes
                let (cfg_mtime, theme_mtime) = file_times(&self.cfg_path, theme_path(&self.cfg));
                let cfg_changed = cfg_mtime.is_some() && cfg_mtime != self.last_cfg_mtime;
                let theme_changed = theme_mtime.is_some() && theme_mtime != self.last_theme_mtime;
                if cfg_changed || theme_changed {
                    let cfg_path = self.cfg_path.clone();
                    return Command::perform(async move { load_all(&cfg_path) }, |r| {
                        Message::ConfigReloaded(r.map_err(|e| e.to_string()))
                    });
                }

                Command::none()
            }
            Message::ConfigReloaded(Ok((cfg, theme))) => {
                self.cfg = cfg;
                self.theme = theme;
                self.world = build_world_clocks(&self.cfg);
                let (cfg_mtime, theme_mtime) = file_times(&self.cfg_path, theme_path(&self.cfg));
                self.last_cfg_mtime = cfg_mtime;
                self.last_theme_mtime = theme_mtime;
                Command::none()
            }
            Message::ConfigReloaded(Err(err)) => {
                eprintln!("[ERROR] Reload config/theme: {}", err);
                Command::none()
            }
            Message::ThemePicked(path) => {
                self.cfg.theme.active = path.clone();
                match ThemeConfig::load(&PathBuf::from(&self.cfg.theme.active)) {
                    Ok(t) => {
                        self.theme = t;
                        let _ = save_config(&self.cfg_path, &self.cfg);
                    }
                    Err(e) => eprintln!("[ERROR] Load picked theme: {}", e),
                }
                Command::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Self::Message, Self::Theme, iced::Renderer> {
        let colors = match self.theme.colors() {
            Ok(c) => c,
            Err(_) => ThemeConfig::default().colors().unwrap(),
        };

        let now_utc = chrono::Utc::now();
        let seconds = now_utc.time().second();
        let blink_on = if self.theme.clock_style.colon_blink { seconds % 2 == 0 } else { true };

        let mut time_str = timezones::format_time(now_utc, &timezones::Zone::Local, self.cfg.time.use_24h, self.cfg.time.show_seconds);
        if !blink_on {
            time_str = time_str.replace(":", " ");
        }
        let date_str = timezones::format_date(now_utc, &timezones::Zone::Local, &self.cfg.time.date_format);

        let time_text: Text<_> = text(time_str)
            .size(self.cfg.font.size_main)
            .font(iced::Font::MONOSPACE)
            .style(colors.time);

        let date_text: Text<_> = text(date_str)
            .size(self.cfg.font.size_date)
            .style(colors.date);

        // Liste des horloges monde (hors locale déjà affichée)
        let world_row: Row<Message> = Row::new();

        // Barre d'accent sous l'heure principale
        let mut accent_bar = colors.accent;
        accent_bar.a = 0.65;
        let accent_sep = container(iced::widget::Space::with_height(2))
            .width(Length::Fill)
            .style(move |_: &iced::Theme| iced::widget::container::Appearance {
                background: Some(iced::Background::Color(accent_bar)),
                ..Default::default()
            });

        // Bloc principal: Heure + séparateur + date
        let hero = column!(time_text, accent_sep, date_text)
            .spacing(8)
            .width(Length::Fill)
            .align_items(iced::Alignment::Center);

        // Grille responsive simple: lignes de 3 cartes
        let items: Vec<&WorldClock> = self.world.iter().filter(|w| !matches!(w.zone, Zone::Local)).collect();
        let mut world_col = column!().spacing(self.theme.layout.spacing);
        for chunk in items.chunks(3) {
            let mut r = Row::new().spacing(self.theme.layout.spacing);
            for wc in chunk {
                let t = timezones::format_time(now_utc, &wc.zone, self.cfg.time.use_24h, self.cfg.time.show_seconds);
                let label = text(&wc.label).size(14).style(colors.date);
                let val = text(t).size(18).style(colors.time);
                let inner = column!(label, val).spacing(4).width(Length::Shrink);

                let mut accent_bg = colors.accent;
                let mut border_col = colors.accent;
                accent_bg.a = 0.08;
                border_col.a = 0.35;
                let corner_radius = self.theme.layout.corner_radius as f32;
                let card = container(inner)
                    .padding(8)
                    .style(move |_: &iced::Theme| iced::widget::container::Appearance {
                        background: Some(iced::Background::Color(accent_bg)),
                        border: iced::Border { radius: (corner_radius).into(), width: 1.0, color: border_col },
                        ..Default::default()
                    });
                r = r.push(card);
            }
            world_col = world_col.push(r);
        }

        // Topbar: sélecteur de thème
        let theme_selector = {
            let current = Some(self.cfg.theme.active.clone());
            pick_list(self.themes.clone(), current, Message::ThemePicked)
                .placeholder("Choisir un thème")
        };

        let topbar = row!(text("Thème:"), theme_selector).spacing(8);

        let content: Column<_> = column!(topbar, hero, world_col)
            .spacing(self.theme.layout.spacing + 8)
            .padding(self.theme.layout.padding)
            .width(Length::Fill)
            .height(Length::Fill);

        let root: Container<_> = container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_: &iced::Theme| {
                iced::widget::container::Appearance {
                    background: Some(iced::Background::Color(colors.bg)),
                    text_color: Some(colors.time),
                    ..Default::default()
                }
            });

        root.into()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        time::every(Duration::from_millis(1000)).map(|_| Message::Tick)
    }
}

fn load_all(cfg_path: &Path) -> Result<(Config, ThemeConfig), anyhow::Error> {
    let cfg = match Config::load(cfg_path) {
        Ok(cfg) => cfg,
        Err(ConfigError::NotFound(_)) => Config::default(),
        Err(e) => return Err(e.into()),
    };
    let theme = match ThemeConfig::load(&PathBuf::from(theme_path(&cfg))) {
        Ok(t) => t,
        Err(ThemeError::Io(_)) | Err(ThemeError::Json(_)) => ThemeConfig::default(),
        Err(e) => return Err(e.into()),
    };
    Ok((cfg, theme))
}

fn build_world_clocks(cfg: &Config) -> Vec<WorldClock> {
    cfg.clocks
        .iter()
        .filter_map(|c| timezones::parse_zone(&c.timezone).map(|z| WorldClock { label: c.label.clone(), zone: z }))
        .collect()
}

fn file_times(cfg_path: &Path, theme_path: &str) -> (Option<SystemTime>, Option<SystemTime>) {
    let cfg = std::fs::metadata(cfg_path).and_then(|m| m.modified()).ok();
    let theme = std::fs::metadata(theme_path).and_then(|m| m.modified()).ok();
    (cfg, theme)
}

fn theme_path(cfg: &Config) -> &str { cfg.theme.active.as_str() }

// placeholder non chargée: Iced 0.12 nécessite un nom 'static.

fn list_theme_files(dir: &str) -> Vec<String> {
    let mut v = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            if let Ok(t) = e.file_type() {
                if t.is_file() {
                    let p = e.path();
                    if p.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("json")).unwrap_or(false) {
                        if let Some(s) = p.to_str() { v.push(s.replace('\\',"/")); }
                    }
                }
            }
        }
    }
    v.sort();
    v
}

fn save_config(path: &Path, cfg: &Config) -> std::io::Result<()> {
    let text = serde_json::to_string_pretty(cfg).unwrap_or_default();
    std::fs::write(path, text)
}
