//! Logique principale de l’application (Iced Application) — Interface responsive & studio design.

use crate::config::{ClockDef, Config, ConfigError};
use crate::theme::{
    with_alpha, Align, ThemeChoice, ThemeColors, ThemeConfig, ThemeError,
};
use crate::timezones::{self, ClockSnapshot, WorldClock, Zone, PRESET_CITIES};

use iced::alignment::{Horizontal, Vertical};
use iced::keyboard;
use iced::time;
use iced::widget::{
    button, column, container, horizontal_space, pick_list, row, scrollable, text, vertical_space,
    Column, Row, Space,
};
use iced::window;
use iced::{Alignment, Application, Background, Border, Color, Command, Element, Font, Length, Size, Subscription};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    ConfigReloaded(Result<(Config, ThemeConfig), String>),
    ThemePicked(ThemeChoice),
    PrevTheme,
    NextTheme,
    Toggle24h,
    ToggleSeconds,
    ToggleZenMode,
    ToggleCityDrawer,
    TogglePresetCity(String, String),
    ToggleFullscreen,
    ToggleAlwaysOnTop,
    WindowResized(u32, u32),
}

pub struct ClockApp {
    cfg_path: PathBuf,
    cfg: Config,
    theme: ThemeConfig,
    world: Vec<WorldClock>,
    themes: Vec<ThemeChoice>,
    now_system: SystemTime,
    last_cfg_mtime: Option<SystemTime>,
    last_theme_mtime: Option<SystemTime>,
    window_size: Size,
    zen_mode: bool,
    show_city_drawer: bool,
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
        let themes = list_theme_choices("assets/themes");
        let (last_cfg_mtime, last_theme_mtime) = file_times(&cfg_path, theme_path(&cfg));
        let window_size = Size::new(
            cfg.window.width.max(500) as f32,
            cfg.window.height.max(340) as f32,
        );

        let startup_cmd = if cfg.window.fullscreen {
            window::change_mode(window::Id::MAIN, window::Mode::Fullscreen)
        } else {
            Command::none()
        };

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
                window_size,
                zen_mode: false,
                show_city_drawer: false,
            },
            startup_cmd,
        )
    }

    fn title(&self) -> String {
        let theme_name = self.theme.name.as_deref().unwrap_or("Studio");
        format!("Timer GUI — Horloge Mondiale ({})", theme_name)
    }

    fn update(&mut self, message: Self::Message) -> Command<Self::Message> {
        match message {
            Message::Tick => {
                self.now_system = SystemTime::now();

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
                self.themes = list_theme_choices("assets/themes");
                self.refresh_mtimes();
                Command::none()
            }
            Message::ConfigReloaded(Err(err)) => {
                eprintln!("[ERROR] Reload config/theme: {}", err);
                Command::none()
            }
            Message::ThemePicked(choice) => {
                self.apply_theme_path(choice.path);
                Command::none()
            }
            Message::PrevTheme => {
                if !self.themes.is_empty() {
                    let idx = self
                        .themes
                        .iter()
                        .position(|t| paths_equal(&t.path, &self.cfg.theme.active))
                        .unwrap_or(0);
                    let prev_idx = if idx == 0 {
                        self.themes.len() - 1
                    } else {
                        idx - 1
                    };
                    let path = self.themes[prev_idx].path.clone();
                    self.apply_theme_path(path);
                }
                Command::none()
            }
            Message::NextTheme => {
                if !self.themes.is_empty() {
                    let idx = self
                        .themes
                        .iter()
                        .position(|t| paths_equal(&t.path, &self.cfg.theme.active))
                        .unwrap_or(0);
                    let next_idx = (idx + 1) % self.themes.len();
                    let path = self.themes[next_idx].path.clone();
                    self.apply_theme_path(path);
                }
                Command::none()
            }
            Message::Toggle24h => {
                self.cfg.time.use_24h = !self.cfg.time.use_24h;
                self.persist_config();
                Command::none()
            }
            Message::ToggleSeconds => {
                self.cfg.time.show_seconds = !self.cfg.time.show_seconds;
                self.persist_config();
                Command::none()
            }
            Message::ToggleZenMode => {
                self.zen_mode = !self.zen_mode;
                if self.zen_mode {
                    self.show_city_drawer = false;
                }
                Command::none()
            }
            Message::ToggleCityDrawer => {
                self.show_city_drawer = !self.show_city_drawer;
                if self.show_city_drawer {
                    self.zen_mode = false;
                }
                Command::none()
            }
            Message::TogglePresetCity(label, tz) => {
                if let Some(existing) = self
                    .cfg
                    .clocks
                    .iter_mut()
                    .find(|c| c.timezone.eq_ignore_ascii_case(&tz))
                {
                    existing.enabled = !existing.enabled;
                } else {
                    self.cfg.clocks.push(ClockDef {
                        label,
                        timezone: tz,
                        enabled: true,
                    });
                }
                self.world = build_world_clocks(&self.cfg);
                self.persist_config();
                Command::none()
            }
            Message::ToggleFullscreen => {
                self.cfg.window.fullscreen = !self.cfg.window.fullscreen;
                self.persist_config();
                let mode = if self.cfg.window.fullscreen {
                    window::Mode::Fullscreen
                } else {
                    window::Mode::Windowed
                };
                window::change_mode(window::Id::MAIN, mode)
            }
            Message::ToggleAlwaysOnTop => {
                self.cfg.window.always_on_top = !self.cfg.window.always_on_top;
                self.persist_config();
                let level = if self.cfg.window.always_on_top {
                    window::Level::AlwaysOnTop
                } else {
                    window::Level::Normal
                };
                window::change_level(window::Id::MAIN, level)
            }
            Message::WindowResized(w, h) => {
                if w > 0 && h > 0 {
                    self.window_size = Size::new(w as f32, h as f32);
                }
                Command::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Self::Message, Self::Theme, iced::Renderer> {
        let colors = self
            .theme
            .colors()
            .unwrap_or_else(|_| ThemeConfig::default().colors().unwrap());

        let now_utc = chrono::Utc::now();
        let local_snap = timezones::snapshot(
            now_utc,
            &Zone::Local,
            self.cfg.time.use_24h,
            &self.cfg.time.date_format,
            &self.cfg.locale,
        );

        let world_items: Vec<&WorldClock> = self
            .world
            .iter()
            .filter(|w| !matches!(w.zone, Zone::Local))
            .collect();

        // Calcul du facteur d'échelle dynamique selon la taille de la fenêtre (plein écran inclus)
        let scale_w = self.window_size.width / 1020.0;
        let scale_h = self.window_size.height / 660.0;
        let ui_scale = scale_w.min(scale_h).clamp(0.65, 3.4);

        let hero_boost = if self.zen_mode || world_items.is_empty() {
            1.38
        } else {
            1.0
        };
        let hero_scale = (ui_scale * hero_boost).clamp(0.75, 4.2);

        let outer_pad = ((self.theme.layout.padding as f32) * ui_scale).clamp(14.0, 56.0) as u16;
        let section_spacing =
            ((self.theme.layout.spacing as f32 + 6.0) * ui_scale).clamp(12.0, 40.0) as u16;

        // 1. Barre supérieure (Topbar studio)
        let topbar = self.build_topbar(colors, ui_scale, &local_snap, world_items.len());

        // 2. Carte Hero (Horloge principale + barre de progression + date)
        let hero_section = self.build_hero(colors, hero_scale, &local_snap);

        // 3. Tiroir d'ajout rapide de villes (si ouvert)
        let mut main_body = Column::new()
            .spacing(section_spacing)
            .width(Length::Fill)
            .align_items(Alignment::Center);

        main_body = main_body.push(hero_section);

        if self.show_city_drawer && !self.zen_mode {
            let drawer = self.build_city_drawer(colors, ui_scale);
            main_body = main_body.push(drawer);
        }

        // 4. Grille des horloges monde (masquée en mode Zen)
        if !self.zen_mode && !world_items.is_empty() {
            let world_grid = self.build_world_grid(colors, ui_scale, now_utc, &world_items);
            main_body = main_body.push(world_grid);
        }

        // 5. Pied de page discret (raccourcis clavier & statut)
        let footer = self.build_footer(colors, ui_scale);

        // Disposition verticale centrée pour occuper élégamment tout l'écran (même en plein écran 4K)
        let layout_col = column!(
            topbar,
            vertical_space(),
            scrollable(
                container(main_body)
                    .width(Length::Fill)
                    .center_x()
            )
            .height(Length::Shrink),
            vertical_space(),
            footer
        )
        .spacing((10.0 * ui_scale).clamp(6.0, 24.0) as u16)
        .padding(outer_pad)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_items(Alignment::Center);

        container(layout_col)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_: &iced::Theme| container::Appearance {
                background: Some(colors.window_background()),
                text_color: Some(colors.time),
                ..Default::default()
            })
            .into()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        let tick_sub = time::every(Duration::from_millis(1000)).map(|_| Message::Tick);

        let event_sub = iced::event::listen_with(|event, status| {
            if matches!(status, iced::event::Status::Captured) {
                return None;
            }
            match event {
                iced::Event::Window(_id, window::Event::Resized { width, height }) => {
                    Some(Message::WindowResized(width, height))
                }
                iced::Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) => match key {
                    keyboard::Key::Named(keyboard::key::Named::F11) => {
                        Some(Message::ToggleFullscreen)
                    }
                    keyboard::Key::Named(keyboard::key::Named::Space) => {
                        Some(Message::ToggleZenMode)
                    }
                    keyboard::Key::Named(keyboard::key::Named::ArrowRight) => {
                        Some(Message::NextTheme)
                    }
                    keyboard::Key::Named(keyboard::key::Named::ArrowLeft) => {
                        Some(Message::PrevTheme)
                    }
                    keyboard::Key::Character(ref c) => match c.as_str() {
                        "f" | "F" => Some(Message::ToggleFullscreen),
                        "z" | "Z" => Some(Message::ToggleZenMode),
                        "t" | "T" => Some(Message::NextTheme),
                        "h" | "H" => Some(Message::Toggle24h),
                        "s" | "S" => Some(Message::ToggleSeconds),
                        _ => None,
                    },
                    _ => None,
                },
                _ => None,
            }
        });

        Subscription::batch(vec![tick_sub, event_sub])
    }
}

impl ClockApp {
    fn apply_theme_path(&mut self, path: String) {
        self.cfg.theme.active = path;
        match ThemeConfig::load(&PathBuf::from(&self.cfg.theme.active)) {
            Ok(t) => {
                self.theme = t;
                self.world = build_world_clocks(&self.cfg);
                self.persist_config();
            }
            Err(e) => eprintln!("[ERROR] Load picked theme: {}", e),
        }
    }

    fn persist_config(&mut self) {
        if let Err(e) = save_config(&self.cfg_path, &self.cfg) {
            eprintln!("[WARN] Impossible de sauvegarder config.json: {}", e);
        }
        self.refresh_mtimes();
    }

    fn refresh_mtimes(&mut self) {
        let (cfg_mtime, theme_mtime) = file_times(&self.cfg_path, theme_path(&self.cfg));
        self.last_cfg_mtime = cfg_mtime;
        self.last_theme_mtime = theme_mtime;
    }

    /// Construit la barre d'outils supérieure (Topbar).
    fn build_topbar(
        &self,
        colors: ThemeColors,
        scale: f32,
        local_snap: &ClockSnapshot,
        world_count: usize,
    ) -> Element<'_, Message> {
        let font_sm = (13.0 * scale).clamp(11.0, 22.0);
        let btn_pad_v = (6.0 * scale).clamp(4.0, 14.0) as u16;
        let btn_pad_h = (11.0 * scale).clamp(8.0, 22.0) as u16;
        let pill_radius = (9.0 * scale).clamp(6.0, 18.0);
        let bar_radius = ((self.theme.layout.corner_radius as f32) * scale).clamp(10.0, 26.0);

        // Indicateur Live pulsant à gauche
        let pulse_alpha = if local_snap.second % 2 == 0 { 1.0 } else { 0.45 };
        let live_dot = text("●")
            .size(font_sm)
            .style(with_alpha(colors.accent, pulse_alpha));
        let app_brand = text("HORLOGE STUDIO")
            .size(font_sm)
            .style(colors.time);
        let tz_chip = text(format!("•  {}", local_snap.utc_offset_str))
            .size(font_sm * 0.92)
            .style(colors.date);

        let brand_row = row!(live_dot, app_brand, tz_chip)
            .spacing((7.0 * scale).clamp(5.0, 14.0) as u16)
            .align_items(Alignment::Center);

        let brand_badge = container(brand_row)
            .padding([btn_pad_v, btn_pad_h])
            .style(move |_: &iced::Theme| container::Appearance {
                background: Some(Background::Color(with_alpha(colors.accent, 0.12))),
                border: Border {
                    radius: pill_radius.into(),
                    width: 1.0,
                    color: with_alpha(colors.accent, 0.35),
                },
                ..Default::default()
            });

        // Boutons de contrôle rapides
        let btn_24h = button(
            text(if self.cfg.time.use_24h { "24H" } else { "12H" })
                .size(font_sm)
                .horizontal_alignment(Horizontal::Center),
        )
        .padding([btn_pad_v, btn_pad_h])
        .style(colors.pill_button(self.cfg.time.use_24h, pill_radius))
        .on_press(Message::Toggle24h);

        let btn_sec = button(
            text(":SS")
                .size(font_sm)
                .horizontal_alignment(Horizontal::Center),
        )
        .padding([btn_pad_v, btn_pad_h])
        .style(colors.pill_button(self.cfg.time.show_seconds, pill_radius))
        .on_press(Message::ToggleSeconds);

        let btn_zen = button(
            text(if self.zen_mode { "✦ ZEN ON" } else { "✦ ZEN" })
                .size(font_sm)
                .horizontal_alignment(Horizontal::Center),
        )
        .padding([btn_pad_v, btn_pad_h])
        .style(colors.pill_button(self.zen_mode, pill_radius))
        .on_press(Message::ToggleZenMode);

        let cities_label = format!("+ VILLES ({})", world_count);
        let btn_cities = button(
            text(cities_label)
                .size(font_sm)
                .horizontal_alignment(Horizontal::Center),
        )
        .padding([btn_pad_v, btn_pad_h])
        .style(colors.pill_button(self.show_city_drawer, pill_radius))
        .on_press(Message::ToggleCityDrawer);

        let btn_pin = button(
            text(if self.cfg.window.always_on_top {
                "📌 ÉPINGLÉ"
            } else {
                "📌"
            })
            .size(font_sm)
            .horizontal_alignment(Horizontal::Center),
        )
        .padding([btn_pad_v, btn_pad_h])
        .style(colors.pill_button(self.cfg.window.always_on_top, pill_radius))
        .on_press(Message::ToggleAlwaysOnTop);

        let btn_full = button(
            text(if self.cfg.window.fullscreen {
                "⛶ QUITTER PLEIN ÉCRAN"
            } else {
                "⛶ PLEIN ÉCRAN"
            })
            .size(font_sm)
            .horizontal_alignment(Horizontal::Center),
        )
        .padding([btn_pad_v, btn_pad_h])
        .style(colors.pill_button(self.cfg.window.fullscreen, pill_radius))
        .on_press(Message::ToggleFullscreen);

        // Sélecteur de thème avec flèches ◀ / ▶
        let current_choice = self
            .themes
            .iter()
            .find(|t| paths_equal(&t.path, &self.cfg.theme.active))
            .cloned()
            .or_else(|| {
                Some(ThemeChoice {
                    name: self
                        .theme
                        .name
                        .clone()
                        .unwrap_or_else(|| "Thème actif".to_string()),
                    path: self.cfg.theme.active.clone(),
                })
            });

        let btn_prev_theme = button(text("◀").size(font_sm))
            .padding([btn_pad_v, (8.0 * scale).clamp(6.0, 16.0) as u16])
            .style(colors.pill_button(false, pill_radius))
            .on_press(Message::PrevTheme);

        let theme_picker = pick_list(self.themes.clone(), current_choice, Message::ThemePicked)
            .placeholder("Thème")
            .text_size(font_sm)
            .padding([btn_pad_v, btn_pad_h])
            .style(colors.pick_list_style(pill_radius));

        let btn_next_theme = button(text("▶").size(font_sm))
            .padding([btn_pad_v, (8.0 * scale).clamp(6.0, 16.0) as u16])
            .style(colors.pill_button(false, pill_radius))
            .on_press(Message::NextTheme);

        let controls_spacing = (6.0 * scale).clamp(4.0, 12.0) as u16;
        let controls = row!(
            btn_24h,
            btn_sec,
            btn_zen,
            btn_cities,
            btn_pin,
            btn_full,
            btn_prev_theme,
            theme_picker,
            btn_next_theme
        )
        .spacing(controls_spacing)
        .align_items(Alignment::Center);

        let bar_row = row!(brand_badge, horizontal_space(), controls)
            .spacing(12)
            .align_items(Alignment::Center)
            .width(Length::Fill);

        let shadow_on = self.theme.layout.shadow;
        container(bar_row)
            .width(Length::Fill)
            .padding([(8.0 * scale).clamp(6.0, 16.0) as u16, (14.0 * scale).clamp(10.0, 26.0) as u16])
            .style(move |_: &iced::Theme| container::Appearance {
                background: Some(Background::Color(colors.topbar_surface())),
                border: Border {
                    radius: bar_radius.into(),
                    width: 1.0,
                    color: colors.border_subtle(),
                },
                shadow: colors.shadow(shadow_on, 8.0),
                ..Default::default()
            })
            .into()
    }

    /// Construit la carte Hero centrale (horloge principale grand format, barre de progression et date).
    fn build_hero(
        &self,
        colors: ThemeColors,
        hero_scale: f32,
        snap: &ClockSnapshot,
    ) -> Element<'_, Message> {
        let base_main = (self.cfg.font.size_main.max(82)) as f32;
        let base_date = (self.cfg.font.size_date.max(20)) as f32;

        let main_font_size = (base_main * hero_scale).clamp(56.0, 340.0);
        let sec_font_size = (main_font_size * 0.36).clamp(20.0, 120.0);
        let badge_font_size = (13.0 * hero_scale).clamp(11.0, 26.0);
        let date_font_size = (base_date * hero_scale).clamp(15.0, 56.0);

        let card_radius = ((self.theme.layout.corner_radius as f32 + 6.0) * hero_scale).clamp(14.0, 44.0);
        let tile_radius = (card_radius * 0.65).clamp(10.0, 30.0);
        let pill_radius = (8.0 * hero_scale).clamp(6.0, 20.0);

        // En-tête de la carte Hero: Fuseau local & Semaine/Jour de l'année
        let left_meta = container(
            text(format!("● HEURE LOCALE  •  {}", snap.utc_offset_str))
                .size(badge_font_size)
                .style(colors.accent),
        )
        .padding([
            (4.0 * hero_scale).clamp(3.0, 10.0) as u16,
            (10.0 * hero_scale).clamp(8.0, 20.0) as u16,
        ])
        .style(move |_: &iced::Theme| container::Appearance {
            background: Some(Background::Color(with_alpha(colors.accent, 0.12))),
            border: Border {
                radius: pill_radius.into(),
                width: 1.0,
                color: with_alpha(colors.accent, 0.32),
            },
            ..Default::default()
        });

        let right_meta_str = format!(
            "SEMAINE {:02}  •  JOUR {:03}",
            snap.week_number, snap.day_of_year
        );
        let right_meta = container(
            text(right_meta_str)
                .size(badge_font_size)
                .style(colors.date),
        )
        .padding([
            (4.0 * hero_scale).clamp(3.0, 10.0) as u16,
            (10.0 * hero_scale).clamp(8.0, 20.0) as u16,
        ])
        .style(move |_: &iced::Theme| container::Appearance {
            background: Some(Background::Color(with_alpha(colors.bg, 0.35))),
            border: Border {
                radius: pill_radius.into(),
                width: 1.0,
                color: colors.border_subtle(),
            },
            ..Default::default()
        });

        let meta_header = row!(left_meta, horizontal_space(), right_meta)
            .align_items(Alignment::Center)
            .width(Length::Fill);

        // Tuiles des chiffres Heures et Minutes
        let tile_pad_v = (8.0 * hero_scale).clamp(6.0, 24.0) as u16;
        let tile_pad_h = (18.0 * hero_scale).clamp(12.0, 44.0) as u16;

        let hours_tile = container(
            text(&snap.hours_str)
                .size(main_font_size)
                .font(Font::MONOSPACE)
                .style(colors.time)
                .horizontal_alignment(Horizontal::Center)
                .vertical_alignment(Vertical::Center),
        )
        .padding([tile_pad_v, tile_pad_h])
        .style(move |_: &iced::Theme| container::Appearance {
            background: Some(Background::Color(colors.digit_tile_surface())),
            border: Border {
                radius: tile_radius.into(),
                width: 1.0,
                color: colors.border_subtle(),
            },
            ..Default::default()
        });

        // Deux-points central à largeur fixe (zéro décalage lors du clignotement)
        let blink_alpha = if self.theme.clock_style.colon_blink && snap.second % 2 == 1 {
            0.22
        } else {
            0.95
        };
        let colon_color = with_alpha(colors.accent, blink_alpha);
        let colon_widget = container(
            text(":")
                .size(main_font_size * 0.88)
                .font(Font::MONOSPACE)
                .style(colon_color)
                .horizontal_alignment(Horizontal::Center)
                .vertical_alignment(Vertical::Center),
        )
        .padding([0, (2.0 * hero_scale).clamp(1.0, 8.0) as u16]);

        let minutes_tile = container(
            text(&snap.minutes_str)
                .size(main_font_size)
                .font(Font::MONOSPACE)
                .style(colors.time)
                .horizontal_alignment(Horizontal::Center)
                .vertical_alignment(Vertical::Center),
        )
        .padding([tile_pad_v, tile_pad_h])
        .style(move |_: &iced::Theme| container::Appearance {
            background: Some(Background::Color(colors.digit_tile_surface())),
            border: Border {
                radius: tile_radius.into(),
                width: 1.0,
                color: colors.border_subtle(),
            },
            ..Default::default()
        });

        let digit_gap = ((self.theme.clock_style.digit_spacing as f32 + 4.0) * hero_scale)
            .clamp(6.0, 24.0) as u16;
        let mut clock_row = row!(hours_tile, colon_widget, minutes_tile)
            .spacing(digit_gap)
            .align_items(Alignment::Center);

        // Colonne latérale pour AM/PM et les secondes (:SS)
        if self.cfg.time.show_seconds || snap.am_pm.is_some() {
            let mut side_col = Column::new()
                .spacing((6.0 * hero_scale).clamp(4.0, 16.0) as u16)
                .align_items(Alignment::Center);

            let top_tag = snap.am_pm.as_deref().unwrap_or("SEC");
            let tag_pill = container(
                text(top_tag)
                    .size(badge_font_size * 0.95)
                    .font(Font::MONOSPACE)
                    .style(colors.accent),
            )
            .padding([
                (3.0 * hero_scale).clamp(2.0, 8.0) as u16,
                (8.0 * hero_scale).clamp(6.0, 18.0) as u16,
            ])
            .style(move |_: &iced::Theme| container::Appearance {
                background: Some(Background::Color(with_alpha(colors.accent, 0.16))),
                border: Border {
                    radius: (pill_radius * 0.85).into(),
                    width: 1.0,
                    color: with_alpha(colors.accent, 0.42),
                },
                ..Default::default()
            });
            side_col = side_col.push(tag_pill);

            if self.cfg.time.show_seconds {
                let sec_tile = container(
                    text(&snap.seconds_str)
                        .size(sec_font_size)
                        .font(Font::MONOSPACE)
                        .style(colors.accent)
                        .horizontal_alignment(Horizontal::Center),
                )
                .padding([
                    (6.0 * hero_scale).clamp(4.0, 16.0) as u16,
                    (10.0 * hero_scale).clamp(8.0, 24.0) as u16,
                ])
                .style(move |_: &iced::Theme| container::Appearance {
                    background: Some(Background::Color(colors.digit_tile_surface())),
                    border: Border {
                        radius: (tile_radius * 0.65).into(),
                        width: 1.0,
                        color: with_alpha(colors.accent, 0.35),
                    },
                    ..Default::default()
                });
                side_col = side_col.push(sec_tile);
            }

            clock_row = clock_row.push(side_col);
        }

        // Barre de progression fluide de la minute en cours (0..60s)
        let bar_height = (6.0 * hero_scale).clamp(4.0, 12.0);
        let filled_portion = (snap.second + 1).clamp(1, 60) as u16;
        let remain_portion = (60_u16).saturating_sub(filled_portion);

        let fill_bar = container(Space::with_height(bar_height))
            .width(Length::FillPortion(filled_portion))
            .style(move |_: &iced::Theme| container::Appearance {
                background: Some(Background::Color(colors.accent)),
                border: Border {
                    radius: (bar_height * 0.5).into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            });

        let mut progress_row = Row::new().width(Length::Fill). push(fill_bar);
        if remain_portion > 0 {
            let empty_bar = container(Space::with_height(bar_height))
                .width(Length::FillPortion(remain_portion));
            progress_row = progress_row.push(empty_bar);
        }

        let progress_track = container(progress_row)
            .width(Length::Fill)
            .height(bar_height)
            .style(move |_: &iced::Theme| container::Appearance {
                background: Some(Background::Color(with_alpha(colors.date, 0.16))),
                border: Border {
                    radius: (bar_height * 0.5).into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            });

        // Date localisée avec ornements
        let date_banner = row!(
            text("◆").size(date_font_size * 0.65).style(colors.accent),
            text(&snap.date_str).size(date_font_size).style(colors.date),
            text("◆").size(date_font_size * 0.65).style(colors.accent)
        )
        .spacing((10.0 * hero_scale).clamp(6.0, 20.0) as u16)
        .align_items(Alignment::Center);

        let align = match self.theme.clock_style.align {
            Align::Left => Alignment::Start,
            Align::Center => Alignment::Center,
            Align::Right => Alignment::End,
        };

        let hero_inner = column!(meta_header, clock_row, progress_track, date_banner)
            .spacing((14.0 * hero_scale).clamp(10.0, 32.0) as u16)
            .align_items(align)
            .width(Length::Fill);

        let hero_pad_v = (22.0 * hero_scale).clamp(16.0, 52.0) as u16;
        let hero_pad_h = (30.0 * hero_scale).clamp(20.0, 68.0) as u16;
        let max_hero_w = (760.0 * hero_scale).clamp(440.0, 1800.0);

        container(hero_inner)
            .max_width(max_hero_w)
            .width(Length::Fill)
            .padding([hero_pad_v, hero_pad_h])
            .style(colors.hero_card_style(card_radius, self.theme.layout.shadow))
            .into()
    }

    /// Construit le tiroir interactif de sélection rapide de villes mondiales.
    fn build_city_drawer(&self, colors: ThemeColors, scale: f32) -> Element<'_, Message> {
        let font_sm = (13.0 * scale).clamp(11.0, 20.0);
        let pill_radius = (8.0 * scale).clamp(6.0, 16.0);
        let card_radius = ((self.theme.layout.corner_radius as f32) * scale).clamp(10.0, 26.0);

        let title = text("Fuseaux Horaires Mondiaux — Cliquez pour afficher ou masquer une ville :")
            .size(font_sm)
            .style(colors.date);

        let mut rows_col = Column::new()
            .spacing((8.0 * scale).clamp(6.0, 14.0) as u16)
            .align_items(Alignment::Center);

        for chunk in PRESET_CITIES.chunks(6) {
            let mut r = Row::new()
                .spacing((8.0 * scale).clamp(6.0, 14.0) as u16)
                .align_items(Alignment::Center);
            for (city_name, tz_id) in chunk {
                let is_active = self
                    .cfg
                    .clocks
                    .iter()
                    .any(|c| c.enabled && c.timezone.eq_ignore_ascii_case(tz_id));
                let prefix = if is_active { "✓ " } else { "+ " };
                let btn = button(
                    text(format!("{}{}", prefix, city_name))
                        .size(font_sm)
                        .horizontal_alignment(Horizontal::Center),
                )
                .padding([
                    (5.0 * scale).clamp(4.0, 12.0) as u16,
                    (11.0 * scale).clamp(8.0, 20.0) as u16,
                ])
                .style(colors.pill_button(is_active, pill_radius))
                .on_press(Message::TogglePresetCity(
                    city_name.to_string(),
                    tz_id.to_string(),
                ));
                r = r.push(btn);
            }
            rows_col = rows_col.push(r);
        }

        let max_w = (1020.0 * scale).clamp(480.0, 2200.0);
        container(
            column!(title, rows_col)
                .spacing((10.0 * scale).clamp(6.0, 16.0) as u16)
                .align_items(Alignment::Center),
        )
        .max_width(max_w)
        .width(Length::Fill)
        .padding([
            (12.0 * scale).clamp(8.0, 24.0) as u16,
            (18.0 * scale).clamp(12.0, 32.0) as u16,
        ])
        .style(move |_: &iced::Theme| container::Appearance {
            background: Some(Background::Color(colors.card_surface())),
            border: Border {
                radius: card_radius.into(),
                width: 1.0,
                color: colors.border_accent(),
            },
            ..Default::default()
        })
        .into()
    }

    /// Construit la grille responsive des horloges monde.
    fn build_world_grid(
        &self,
        colors: ThemeColors,
        scale: f32,
        now_utc: chrono::DateTime<chrono::Utc>,
        items: &[&WorldClock],
    ) -> Element<'_, Message> {
        let count = items.len();
        let w = self.window_size.width;

        // Choix intelligent du nombre de colonnes pour une grille équilibrée
        let cols = if count == 1 {
            1
        } else if count == 2 {
            if w < 560.0 { 1 } else { 2 }
        } else if count == 4 {
            if w >= 1220.0 {
                4
            } else if w >= 600.0 {
                2
            } else {
                1
            }
        } else if w >= 1380.0 && count >= 4 {
            4
        } else if w >= 880.0 {
            3
        } else if w >= 560.0 {
            2
        } else {
            1
        };

        let grid_spacing = ((self.theme.layout.spacing as f32 + 4.0) * scale).clamp(10.0, 28.0) as u16;
        let card_radius = ((self.theme.layout.corner_radius as f32) * scale).clamp(10.0, 28.0);
        let pill_radius = (7.0 * scale).clamp(5.0, 14.0);
        let shadow_on = self.theme.layout.shadow;

        let city_font = (18.0 * scale).clamp(14.0, 34.0);
        let time_font = (34.0 * scale).clamp(24.0, 68.0);
        let sec_font = (16.0 * scale).clamp(12.0, 32.0);
        let meta_font = (12.5 * scale).clamp(10.5, 22.0);

        let mut grid_col = Column::new()
            .spacing(grid_spacing)
            .width(Length::Fill)
            .align_items(Alignment::Center);

        for chunk in items.chunks(cols) {
            let mut row_cards = Row::new()
                .spacing(grid_spacing)
                .width(Length::Fill)
                .align_items(Alignment::Center);

            for wc in chunk {
                let snap = timezones::snapshot(
                    now_utc,
                    &wc.zone,
                    self.cfg.time.use_24h,
                    "EEE d MMM",
                    &self.cfg.locale,
                );

                // Badge Jour / Nuit
                let (dn_label, dn_color) = if snap.is_daytime {
                    (
                        "☀ JOUR",
                        if colors.is_light {
                            Color::from_rgb8(217, 119, 6)
                        } else {
                            Color::from_rgb8(251, 191, 36)
                        },
                    )
                } else {
                    (
                        "☾ NUIT",
                        if colors.is_light {
                            Color::from_rgb8(79, 70, 229)
                        } else {
                            Color::from_rgb8(129, 140, 248)
                        },
                    )
                };

                let dn_badge = container(text(dn_label).size(meta_font * 0.92).style(dn_color))
                    .padding([
                        (3.0 * scale).clamp(2.0, 8.0) as u16,
                        (8.0 * scale).clamp(6.0, 14.0) as u16,
                    ])
                    .style(move |_: &iced::Theme| container::Appearance {
                        background: Some(Background::Color(with_alpha(dn_color, 0.14))),
                        border: Border {
                            radius: pill_radius.into(),
                            width: 1.0,
                            color: with_alpha(dn_color, 0.38),
                        },
                        ..Default::default()
                    });

                let city_title_col = column!(
                    text(&wc.label).size(city_font).style(colors.time),
                    text(&wc.timezone_id)
                        .size(meta_font * 0.88)
                        .style(with_alpha(colors.date, 0.72))
                )
                .spacing(1);

                let header_row = row!(city_title_col, horizontal_space(), dn_badge)
                    .align_items(Alignment::Center)
                    .width(Length::Fill);

                // Ligne de l'heure de la carte
                let hm_str = format!("{}:{}", snap.hours_str, snap.minutes_str);
                let mut time_row = row!(
                    text(hm_str)
                        .size(time_font)
                        .font(Font::MONOSPACE)
                        .style(colors.time)
                )
                .spacing((6.0 * scale).clamp(4.0, 12.0) as u16)
                .align_items(Alignment::End);

                if self.cfg.time.show_seconds {
                    time_row = time_row.push(
                        text(format!(":{}", snap.seconds_str))
                            .size(sec_font)
                            .font(Font::MONOSPACE)
                            .style(colors.accent),
                    );
                }

                if let Some(ref period) = snap.am_pm {
                    time_row = time_row.push(
                        text(period)
                            .size(sec_font * 0.9)
                            .font(Font::MONOSPACE)
                            .style(colors.date),
                    );
                }

                // Séparateur interne subtil
                let sep_line = container(Space::with_height(1))
                    .width(Length::Fill)
                    .style(move |_: &iced::Theme| container::Appearance {
                        background: Some(Background::Color(colors.border_subtle())),
                        ..Default::default()
                    });

                // Pied de carte: Décalage relatif + jour & fuseau
                let left_footer = text(format!("{} • {}", snap.day_shift_str, snap.date_str))
                    .size(meta_font)
                    .style(colors.date);

                let offset_pill = container(
                    text(format!("{} ({})", snap.relative_offset_str, snap.utc_offset_str))
                        .size(meta_font * 0.92)
                        .style(colors.accent),
                )
                .padding([
                    (2.0 * scale).clamp(1.0, 6.0) as u16,
                    (7.0 * scale).clamp(5.0, 14.0) as u16,
                ])
                .style(move |_: &iced::Theme| container::Appearance {
                    background: Some(Background::Color(with_alpha(colors.accent, 0.11))),
                    border: Border {
                        radius: (pill_radius * 0.85).into(),
                        width: 1.0,
                        color: with_alpha(colors.accent, 0.28),
                    },
                    ..Default::default()
                });

                let footer_row = row!(left_footer, horizontal_space(), offset_pill)
                    .align_items(Alignment::Center)
                    .width(Length::Fill);

                let card_col = column!(header_row, time_row, sep_line, footer_row)
                    .spacing((8.0 * scale).clamp(6.0, 18.0) as u16)
                    .width(Length::Fill);

                let card_pad_v = (14.0 * scale).clamp(10.0, 30.0) as u16;
                let card_pad_h = (18.0 * scale).clamp(12.0, 36.0) as u16;

                let card = container(card_col)
                    .width(Length::FillPortion(1))
                    .padding([card_pad_v, card_pad_h])
                    .style(move |_: &iced::Theme| container::Appearance {
                        background: Some(Background::Color(colors.card_surface())),
                        border: Border {
                            radius: card_radius.into(),
                            width: 1.0,
                            color: colors.border_subtle(),
                        },
                        shadow: colors.shadow(shadow_on, 10.0),
                        ..Default::default()
                    });

                row_cards = row_cards.push(card);
            }

            grid_col = grid_col.push(row_cards);
        }

        let max_grid_w = (1140.0 * scale).clamp(480.0, 2400.0);
        container(grid_col)
            .max_width(max_grid_w)
            .width(Length::Fill)
            .into()
    }

    /// Construit le pied de page discret avec aide mémoire des raccourcis clavier.
    fn build_footer(&self, colors: ThemeColors, scale: f32) -> Element<'_, Message> {
        let font_xs = (11.5 * scale).clamp(10.0, 18.0);
        let theme_label = self.theme.name.as_deref().unwrap_or("Personnalisé");
        let hint_str = format!(
            "Thème : {}   •   Raccourcis :  [F11 / F] Plein écran   •   [Espace / Z] Mode Zen   •   [◀ / ▶ / T] Changer de thème   •   [H] 12/24h   •   [S] Secondes",
            theme_label
        );

        let hint = text(hint_str)
            .size(font_xs)
            .style(with_alpha(colors.date, 0.78))
            .horizontal_alignment(Horizontal::Center);

        container(hint)
            .width(Length::Fill)
            .center_x()
            .padding([(4.0 * scale).clamp(2.0, 8.0) as u16, 0])
            .into()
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
        .filter(|c| c.enabled)
        .filter_map(|c| {
            timezones::parse_zone(&c.timezone).map(|z| WorldClock {
                label: c.label.clone(),
                timezone_id: c.timezone.clone(),
                zone: z,
            })
        })
        .collect()
}

fn file_times(cfg_path: &Path, theme_path: &str) -> (Option<SystemTime>, Option<SystemTime>) {
    let cfg = std::fs::metadata(cfg_path).and_then(|m| m.modified()).ok();
    let theme = std::fs::metadata(theme_path).and_then(|m| m.modified()).ok();
    (cfg, theme)
}

fn theme_path(cfg: &Config) -> &str {
    cfg.theme.active.as_str()
}

fn paths_equal(a: &str, b: &str) -> bool {
    a.replace('\\', "/").eq_ignore_ascii_case(&b.replace('\\', "/"))
}

fn list_theme_choices(dir: &str) -> Vec<ThemeChoice> {
    let mut v = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            if let Ok(t) = e.file_type() {
                if t.is_file() {
                    let p = e.path();
                    if p.extension()
                        .and_then(|s| s.to_str())
                        .map(|s| s.eq_ignore_ascii_case("json"))
                        .unwrap_or(false)
                    {
                        if let Some(s) = p.to_str() {
                            let normalized = s.replace('\\', "/");
                            let name = ThemeConfig::load(&p)
                                .ok()
                                .and_then(|tc| tc.name)
                                .unwrap_or_else(|| {
                                    p.file_stem()
                                        .and_then(|st| st.to_str())
                                        .unwrap_or("Thème")
                                        .replace('_', " ")
                                });
                            v.push(ThemeChoice {
                                name,
                                path: normalized,
                            });
                        }
                    }
                }
            }
        }
    }
    v.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    v
}

fn save_config(path: &Path, cfg: &Config) -> std::io::Result<()> {
    let text = serde_json::to_string_pretty(cfg).unwrap_or_default();
    std::fs::write(path, text)
}
