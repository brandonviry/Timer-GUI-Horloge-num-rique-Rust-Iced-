#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Entrée de l’application Timer GUI

mod app;
mod config;
mod theme;
mod timezones;

use iced::Application;
use iced::Settings;

fn main() -> iced::Result {
    // Lire la config pour paramétrer la fenêtre au démarrage
    let cfg = config::Config::load("config.json").unwrap_or_default();
    let width = cfg.window.width.max(500) as f32;
    let height = cfg.window.height.max(340) as f32;
    let level = if cfg.window.always_on_top {
        iced::window::Level::AlwaysOnTop
    } else {
        iced::window::Level::Normal
    };

    let settings = Settings {
        window: iced::window::Settings {
            size: iced::Size::new(width, height),
            min_size: Some(iced::Size::new(500.0, 340.0)),
            position: iced::window::Position::Centered,
            decorations: cfg.window.decorations,
            level,
            ..Default::default()
        },
        antialiasing: true,
        ..Default::default()
    };

    app::ClockApp::run(settings)
}
