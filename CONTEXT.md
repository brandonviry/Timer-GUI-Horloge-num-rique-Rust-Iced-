# Contexte et Spécification — Horloge Numérique GUI en Rust

Ce document présente l’architecture, le comportement, le schéma de configuration JSON et les choix techniques pour l’application d’horloge GUI en Rust.

## Objectifs Fonctionnels
- Heure locale + date.
- Horloges « monde » configurables (IANA: Europe/Paris, America/New_York, etc.).
- Personnalisation via thèmes JSON (couleurs, layout, options horloge).
- Rechargement à chaud des fichiers (polling mtime, ~1s).

## Choix Techniques
- GUI: Iced 0.12 (WGPU, natif, multiplateforme).
- Config/JSON: serde, serde_json.
- Temps/fuseaux: chrono, chrono-tz.
- Reload: polling mtime (simple/fiable). Passage possible à notify.
- Police: heure en Font::MONOSPACE; chargement de police custom désactivé (contrainte Iced 0.12).

## Structure de Projet
```
TimerGUI/
 ├─ Cargo.toml
 ├─ src/
 │   ├─ main.rs        # Entrée + settings fenêtre
 │   ├─ app.rs         # Application Iced: état, messages, update/view
 │   ├─ config.rs      # Modèles config + chargement/validation
 │   ├─ theme.rs       # Modèles thème + parsing couleurs
 │   └─ timezones.rs   # Outils fuseaux + formatage
 ├─ assets/
 │   └─ themes/        # Thèmes JSON (pro_dark, pro_light, …)
 ├─ config.json        # Config principale
 └─ scripts/
     └─ package.ps1    # Packaging Windows (dist)
```

## Schéma de Configuration (config.json)
- version: number (default: 1)
- locale: string (ex: "fr-FR")
- time: { use_24h: bool, show_seconds: bool, date_format: string }
- window: { width: u32, height: u32, decorations: bool, always_on_top?: bool, fullscreen?: bool }
- theme: { active: string }  → chemin vers un thème JSON
- clocks: [ { label: string, timezone: "local" | IANA, enabled: bool } ]
- font: { family_path?: string|null, size_main: u16, size_date: u16 }

## Schéma de Thème (assets/themes/*.json)
- name: string
- background: { kind: "solid" | "linear_gradient", color?: hex, from?: hex, to?: hex, angle?: number }
- foreground: { time_color: hex, date_color: hex, accent_color: hex }
- layout: { padding: u16, spacing: u16, corner_radius: u16, shadow: bool }
- clock_style: { digit_spacing: u16, colon_blink: bool, align: "left"|"center"|"right" }

Thèmes fournis: pro_dark, pro_light, nord, dracula, gruvbox_dark, solarized_dark, solarized_light, cyberpunk, emerald.

## Cycle de Vie & Comportement
- Démarrage: charge config + thème; applique defaults en cas d’erreur; prépare horloges.
- Boucle UI: tick 1s; formatage heure/date selon options 12/24h, secondes; clignotement « : » optionnel.
- Reload: compare mtime de `config.json` et du thème actif; recharge en cas de changement.
- Résilience: en cas d’erreur JSON/thème, conserve la dernière config valide et loggue.

## Design & UX
- Hiérarchie: heure « hero » monospace, date secondaire; horloges monde en cartes, grille 2–3 colonnes.
- Accent discret, coins arrondis, lisibilité prioritaire.
- Palette cohérente via thèmes; clair/sombre disponibles.

## Commandes & Packaging
- Dev: `cargo run`
- Release: `cargo build --release`
- Packaging Windows: `powershell -ExecutionPolicy Bypass -File scripts/package.ps1` → `dist/timer_gui/` prêt à l’emploi.
- Binaire Release Windows sans console: attribut `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` dans `src/main.rs`.

## Roadmap (idées)
- Sélecteur de thème in‑app, mode compact (heure seule), transitions de thème.
- Watcher natif via notify.
- Installateurs: MSI (Windows), DMG (macOS), AppImage/DEB (Linux).

## État d’implémentation (Résumé)
- Fait
  - Structure modulaire (app, config, theme, timezones) et UI Iced 0.12.
  - Horloge locale + date + horloges « monde » (IANA).
  - Thèmes JSON complets + rechargement à chaud via mtime (1s).
  - Packaging Windows: `scripts/package.ps1` → `dist/timer_gui/` prêt à l’emploi.
  - Binaire Release Windows sans console (windows_subsystem = "windows").
- Manque (prévu dans la roadmap)
  - Watcher fichiers natif via `notify` (au lieu du polling mtime).
  - Application effective des options `always_on_top` et plein écran.
  - Chargement d’une police custom depuis `font.family_path` (contrainte Iced 0.12).
  - Fond dégradé (le modèle est prêt, rendu non implémenté).

Références
- Code: `src/app.rs`, `src/config.rs`, `src/theme.rs`, `src/timezones.rs`.
- Thèmes: `assets/themes/*.json`.
- Paquet utilisateur: `dist/timer_gui/` (généré par `scripts/package.ps1`).

## Spécification v1.0 (implémentée)
- Affichage: heure locale (12/24h, secondes), date, horloges « monde » (IANA).
- Thèmes: couleurs texte/accents, layout (padding/spacing/rayons), clignotement « : ».
- Reload config/thème: détection par mtime (≈1s) et rechargement automatique.
- Fenêtre: taille initiale + décorations (oui/non) via config.
- Distribution: binaire Windows sans console, dossier `dist` prêt à l’emploi.

## Compatibilité des champs de configuration (v1.0)
- `time.use_24h`, `time.show_seconds`, `time.date_format`: supportés.
- `clocks[].timezone` ("local" ou IANA) et `clocks[].label`/`enabled`: supportés (tz invalide ignoré avec log).
- `window.width/height`, `window.decorations`: supportés.
- `window.always_on_top`, `window.fullscreen`: ignorés pour l’instant.
- `theme.active`: supporté.
- Thème `foreground.time_color/date_color/accent_color`: supportés.
- Thème `layout.padding/spacing/corner_radius`: supportés; `layout.shadow`: ignoré.
- Thème `clock_style.colon_blink`: supporté; `clock_style.digit_spacing` et `clock_style.align`: ignorés.
- `font.size_main/size_date`: supportés; `font.family_path`: ignoré (police monospace par défaut pour l’heure).
# Dev Context — Timer GUI (Rust + Iced)

But: orienter vite un dev sans relire tout le code. Ce document sert de guide d’exécution, de référence config/thème, de carte des fichiers, et d’état d’implémentation avec une checklist vérifiable.

## Quick Start
- Lancer en dev: `cargo run`
- Build release: `cargo build --release`
- Packager (Windows): `powershell -ExecutionPolicy Bypass -File scripts/package.ps1`
- Exécutable utilisateur: `dist/timer_gui/timer_gui.exe`

## Pile Technique
- GUI: Iced 0.12 (WGPU)
- Temps: chrono + chrono-tz
- Config/Thème: serde + JSON
- Reload fichiers: polling mtime (≈ 1s)

## Fichiers Clés (carte)
- Entrée + fenêtre: `src/main.rs:1`
- Application (state/update/view + sélecteur de thème): `src/app.rs:1`
- Configuration JSON: `src/config.rs:1`
- Thèmes + couleurs: `src/theme.rs:1`
- Fuseaux/formatage: `src/timezones.rs:1`
- Exemples de thèmes: `assets/themes/*.json`
- Packaging Windows: `scripts/package.ps1:1`

## Config — Référence Rapide (config.json)
- `time.use_24h` bool, `time.show_seconds` bool, `time.date_format` string
- `window.width/height` u32, `window.decorations` bool
- `theme.active` string → chemin vers un thème JSON
- `clocks[]` objets `{ label, timezone: "local"|IANA, enabled }`
- `font.size_main/size_date` u16 (appliqué)
- `font.family_path` (ignoré pour l’instant)

## Thème — Référence Rapide (assets/themes/*.json)
- `foreground.time_color/date_color/accent_color` — supporté (hex #RRGGBB[AA])
- `layout.padding/spacing/corner_radius` — supporté
- `clock_style.colon_blink` — supporté
- `background.kind=color` — fond uni supporté
- `layout.shadow`, `clock_style.align/digit_spacing`, `background.linear_gradient` — non câblés

## Comportement Attendu (v1)
- Heure locale et date en en‑tête (heure mono‑spaced, deux‑points clignotants optionnels).
- Horloges « monde » en grille (IANA) sous l’en‑tête.
- Reload auto: modif de `config.json` ou du thème actif → rechargement ≈1s.
- Sélecteur de thème (pick‑list) en topbar; persiste dans `config.json`.

## État d’Implémentation (checklist)
- Fait
  - [x] Horloge locale + date + fuseaux IANA (format 12/24h, secondes)
  - [x] Thèmes JSON + parsing couleurs + layout de base
  - [x] Reload par mtime (polling) pour config et thème
  - [x] Taille + décorations fenêtre depuis config
  - [x] Packaging Windows (dist) + binaire Release sans console
  - [x] Sélecteur de thème in‑app + persistance dans `config.json`
- À faire (backlog)
  - [ ] Watcher natif `notify` (remplacer polling)
  - [ ] `always_on_top` et plein écran effectifs
  - [ ] Police custom via `font.family_path`
  - [ ] Fond dégradé et options avancées de thème

## QA Manuelle (5 minutes)
- Lancer l’app: `cargo run` → l’heure et la date s’affichent.
- Passer 12/24h: modifier `time.use_24h` dans `config.json`, sauvegarder → l’heure change.
- Activer/désactiver secondes: `time.show_seconds` → reflété à l’écran.
- Changer de thème: `theme.active` vers `assets/themes/pro_dark.json` → couleurs changent.
- Ajouter une horloge monde: `{"label":"Tokyo","timezone":"Asia/Tokyo","enabled":true}` → carte ajoutée.
- Packager: `scripts/package.ps1` → lancer `dist/timer_gui/timer_gui.exe` (pas de console).
- Tester pick‑list: choisir un thème dans la topbar → couleurs changent et `config.json` est mis à jour; redémarrer l’app → le thème choisi est conservé.

## Dépannage
- La console s’ouvre en Release: vérifier `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` en tête de `src/main.rs:1`.
- Le thème ne se recharge pas: vérifier le chemin `theme.active` et l’écriture du fichier.
- Fuseau inconnu: l’entrée est ignorée (check logs console en Debug `cargo run`).

## Bugs Connus
- Changement de thème → rafraîchissement des horloges « monde » instable
  - Symptôme: après sélection d’un nouveau thème via le pick‑list, les heures des horloges monde peuvent geler pendant un tick ou afficher un décalage transitoire.
  - Repro: lancer l’app, ouvrir le sélecteur de thème (topbar), choisir un thème différent; observer les horloges monde dans la seconde qui suit.
  - Cause probable: coût de rechargement du thème + style entraînant un repaiment complet pendant le tick; absence de re‑construction des données monde dans ce chemin.
  - État: à corriger.
  - Contournement: attendre 1–2 secondes (le tick reprend normalement) ou changer de thème hors seconde de bascule.
  - Piste de fix: forcer une mise à jour logique après `ThemePicked` (recalcul world clocks + invalidation explicite) et/ou découpler le style du flux de tick.

## Décisions (pour mémoire)
- Reload par mtime (simple/fiable) plutôt que watcher natif pour v1.
- Heure en monospace pour stabilité visuelle; police custom repoussée (Iced 0.12).
- Fond uni: gradients prévus dans le modèle mais non câblés (priorisation UI propre d’abord).
