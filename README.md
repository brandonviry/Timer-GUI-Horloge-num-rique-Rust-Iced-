# Timer GUI — Horloge numérique Studio en Rust (Iced) — v2.0

Application d’horloge numérique et tableau de bord d’horloges mondiales en Rust (**Iced 0.12 / WGPU**), dotée d’une interface **Studio Glassmorphique** entièrement **responsive** (mise à l’échelle dynamique jusqu’au plein écran 4K), de thèmes dégradés JSON rechargeables à chaud et d’une barre de contrôle interactive complète.

**Points clés (v2.0)**
- **Design Studio & Glassmorphisme** : Tuiles numériques en relief (`HH` / `MM` / `:SS`), barre de progression fluide de la minute, ombres portées adaptatives et dégradés linéaires.
- **Mise à l’échelle dynamique (Full-screen Ready)** : Toutes les polices, cartes, marges et bordures s’adaptent automatiquement à la taille de la fenêtre (`F11` Plein écran).
- **Mode Zen (`✦ ZEN`)** : Bascule instantanée (`Espace` ou `Z`) pour afficher uniquement l’horloge principale en format géant de bureau.
- **Horloges « monde » enrichies** : Grille adaptative (1 à 4 colonnes) avec badges Jour/Nuit (`☀ JOUR` / `☾ NUIT`), décalage relatif (`+5h`, `-6h`, `Même heure`), changement de jour (`Aujourd'hui`, `Demain`, `Hier`) et tiroir interactif `+ VILLES` (12 métropoles activables en un clic).
- **Localisation française native** : Formatage complet des jours et des mois en français (`Lundi 26 Octobre 2026`), numéro de semaine et jour de l’année.
- **Binaire Windows « GUI app »** : Aucune console en mode Release.

---

## 1. Utilisateur (Click-to-use)

1. Ouvrir le dossier `dist/timer_gui` (ou décompresser `timer_gui.zip` depuis la Release GitHub).
2. Double-cliquer sur `timer_gui.exe`.
3. Utiliser directement la **barre d’outils supérieure** ou les **raccourcis clavier** :
   - **`24H` / `12H`** (touche `H`) : basculer le format de l’heure.
   - **`:SS`** (touche `S`) : afficher ou masquer les secondes.
   - **`✦ ZEN`** (touche `Espace` ou `Z`) : activer le mode focus grand format.
   - **`+ VILLES`** : ouvrir le sélecteur rapide pour afficher/masquer *Paris, Londres, New York, Tokyo, Sydney, Dubaï, Los Angeles, Singapour, Séoul, Montréal, São Paulo, La Réunion*.
   - **`📌`** : épingler la fenêtre au premier plan (*Always on Top*).
   - **`⛶ PLEIN ÉCRAN`** (touche `F11` ou `F`) : basculer en plein écran.
   - **`◀` [ Thème ] `▶`** (touche `T` ou flèches `◀`/`▶`) : changer de thème instantanément.

Toutes vos préférences sont sauvegardées automatiquement dans `config.json`.

### Thèmes inclus (`assets/themes/`)
- **Nord Aurora** (`nord.json`)
- **Pro Dark** (`pro_dark.json`)
- **Cyberpunk 2077** (`cyberpunk.json`)
- **Dracula Studio** (`dracula.json`)
- **Emerald Matrix** (`emerald.json`)
- **Gruvbox Warm** (`gruvbox_dark.json`)
- **Solarized Deep** (`solarized_dark.json`)
- **Solarized Ivory** (`solarized_light.json`)
- **Pro Light** (`pro_light.json`)
- **Dark Obsidian** (`dark.json`)
- **Light Pearl** (`light.json`)

---

## 2. Développeur

Prérequis : Rust stable via `rustup`.

- **Lancer en dev** : `cargo run`
- **Exécuter les tests** : `cargo test`
- **Build Release** : `cargo build --release`
- **Packager (Windows)** : `powershell -ExecutionPolicy Bypass -File scripts/package.ps1`
  - Produit `dist/timer_gui/` avec `timer_gui.exe`, `assets/`, `config.json`.

### Structure du code
- `src/main.rs` — Entrée de l’application, configuration initiale de la fenêtre (`min_size`, centrage, `always_on_top`).
- `src/app.rs` — État, mise à l’échelle dynamique (`ui_scale`/`hero_scale`), barre d’outils, carte Hero, tiroir de villes, grille d’horloges monde et raccourcis clavier.
- `src/config.rs` — Modèle et chargement/validation de `config.json` (`serde`).
- `src/theme.rs` — Thèmes JSON, dégradés linéaires, calcul de luminance, glassmorphisme et feuilles de style Iced personnalisées.
- `src/timezones.rs` — Fuseaux IANA, calcul de `ClockSnapshot` (Jour/Nuit, décalage relatif, UTC), localisation française et catalogue de villes.

---

## 3. Configuration rapide (`config.json`)

- `time.use_24h` (`bool`), `time.show_seconds` (`bool`), `time.date_format` (pattern CLDR mappé et traduit en français).
- `window.width` / `window.height`, `window.decorations`, `window.always_on_top`, `window.fullscreen`.
- `theme.active` : chemin vers le thème JSON actif.
- `clocks[]` : `{ "label": "Paris", "timezone": "Europe/Paris", "enabled": true }`.
- `font.size_main` / `font.size_date` : tailles de référence pour la mise à l’échelle dynamique.

Pour l’architecture complète, la spécification v2.0 et la checklist QA, consulter `CONTEXT.md`.
