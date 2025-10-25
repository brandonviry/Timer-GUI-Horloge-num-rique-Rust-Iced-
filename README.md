# Timer GUI — Horloge numérique Rust (Iced)

Application d’horloge GUI en Rust, propre et modulaire, avec personnalisation complète via JSON: thèmes (couleurs), typographie, mise en page, et horloges « monde » (fuseaux IANA). Build utilisateur prêt à l’emploi + plusieurs thèmes inclus.

**Points clés**
- UI native Iced 0.12 (WGPU), rafraîchissement 1s.
- Thèmes JSON changeables à chaud (édition de fichier).
- Horloge locale + date + horloges « monde ».
- Binaire Windows « GUI app » (aucune console en Release).

## Utilisateur (click-to-use)

- Ouvrir `dist/timer_gui`.
- Lancer `timer_gui.exe`.
- Changer de thème: éditer `dist/timer_gui/config.json` et remplacer `theme.active` par l’un des fichiers dans `dist/timer_gui/assets/themes` (ex: `assets/themes/pro_dark.json`). L’application recharge automatiquement en ~1s.

Thèmes inclus:
- Pro Dark, Pro Light, Nord, Dracula, Gruvbox Dark, Solarized Dark/Light, Cyberpunk, Emerald.

## Développeur

Prérequis: Rust stable via `rustup`.

- Lancer en dev: `cargo run`
- Build Release: `cargo build --release`
- Packager (Windows): `powershell -ExecutionPolicy Bypass -File scripts/package.ps1`
  - Produit `dist/timer_gui/` avec `timer_gui.exe`, `assets/`, `config.json`.

Structure:
- `src/app.rs` — état, messages, update/view, grille d’horloges, styles.
- `src/config.rs` — modèle + chargement de `config.json` (serde).
- `src/theme.rs` — thèmes JSON, parsing couleurs hex (#RRGGBB[AA]).
- `src/timezones.rs` — fuseaux IANA et formatage heure/date.

## Configuration rapide

`config.json` (extrait):
- `time.use_24h` (bool), `time.show_seconds` (bool), `time.date_format` (pattern style CLDR mappé vers chrono).
- `theme.active`: chemin vers un thème JSON.
- `clocks[]`: `{ label, timezone: "local" | IANA, enabled }`.
- `window.width/height`, `window.decorations`.

## Notes et limites
- Reload: basé sur l’horodatage de fichiers (polling 1s) — simple et fiable. Passage à `notify` possible.
- Police custom: support côté config prévu mais non chargé (contrainte Iced 0.12). L’heure utilise `Font::MONOSPACE` pour une stabilité visuelle.
- Release Windows: console masquée via `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` en tête de `src/main.rs`.

Pour plus de détails techniques et la roadmap, voir `CONTEXT.md`.

## Statut des fonctionnalités
- Fait: UI Iced + horloge locale/date/monde, thèmes JSON (hot‑reload mtime), sélecteur de thème in‑app (persistant), build utilisateur `dist/timer_gui`, binaire Windows sans console.
- À faire (backlog): watcher `notify`, options fenêtre avancées (always_on_top/plein écran), police custom chargée depuis fichier, fond dégradé.

Détails complets et compatibilité des champs: voir `CONTEXT.md` (sections “Spécification v1.0” et “Compatibilité des champs”).
