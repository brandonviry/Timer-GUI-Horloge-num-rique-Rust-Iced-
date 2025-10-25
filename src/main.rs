#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Entrée de l’application Timer GUI

mod app;
mod config;
mod theme;
mod timezones;

use iced::Settings;
use iced::Application;

fn main() -> iced::Result {
    // Lire la config pour paramétrer la fenêtre au démarrage
    let cfg = config::Config::load("config.json").unwrap_or_default();
    let settings = Settings {
        window: iced::window::Settings {
            size: iced::Size::new(cfg.window.width as f32, cfg.window.height as f32),
            decorations: cfg.window.decorations,
            // always_on_top: cfg.window.always_on_top, // disponible selon version d'Iced
            ..Default::default()
        },
        ..Default::default()
    };

    app::ClockApp::run(settings)
}