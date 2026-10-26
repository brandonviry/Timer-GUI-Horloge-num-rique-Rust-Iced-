# Contexte et Spécification — Horloge Numérique GUI en Rust (v2.0 Studio)

Ce document présente l’architecture, le comportement, le schéma de configuration JSON et les choix techniques pour l’application d’horloge GUI en Rust.

## Objectifs Fonctionnels
- Heure locale grand format (tuiles numériques en relief) + barre de progression de la minute + date localisée en français.
- Horloges « monde » configurables (IANA : `Europe/Paris`, `America/New_York`, `Asia/Tokyo`, `Europe/London`, etc.) avec badges Jour/Nuit (`☀ JOUR` / `☾ NUIT`), décalage relatif (`+5h`, `Même heure`) et changement de jour (`Aujourd'hui`, `Demain`, `Hier`).
- Mise à l’échelle dynamique intégrale (**Responsive Scaling**) : adaptation automatique de toutes les polices, cartes et marges à la taille de la fenêtre (du mode compact au plein écran 4K).
- **Mode Zen (`✦ ZEN`)** : mode focus affichant l’horloge principale en format géant (`+38%`).
- Barre d’outils studio interactive (bascule `12h/24h`, secondes `:SS`, tiroir `+ VILLES`, épinglage `📌 Always on Top`, `⛶ PLEIN ÉCRAN`, sélecteur de thème avec navigation `◀`/`▶`).
- Personnalisation via thèmes JSON (dégradés linéaires, couleurs, layout, ombres portées, options d’horloge).
- Rechargement à chaud des fichiers (polling `mtime` ~1s synchronisé avec les sauvegardes in-app).

## Choix Techniques
- GUI : Iced 0.12 (WGPU, natif, multiplateforme, antialiasing activé).
- Config/JSON : `serde`, `serde_json`.
- Temps/fuseaux : `chrono`, `chrono-tz` + moteur de localisation française intégré.
- Reload : polling `mtime` (simple, fiable, sans conflit lors des sauvegardes internes).
- Police : heure en `Font::MONOSPACE` pour une stabilité visuelle parfaite ; deux-points clignotant par variation d’opacité (zéro décalage horizontal).

## Structure de Projet
```
TimerGUI/
 ├─ Cargo.toml
 ├─ src/
 │   ├─ main.rs        # Entrée + paramètres fenêtre (taille min, centrage, always_on_top)
 │   ├─ app.rs         # Application Iced : état, responsive scaling, topbar, hero, tiroir villes, grille monde
 │   ├─ config.rs      # Modèles config + chargement/validation
 │   ├─ theme.rs       # Modèles thème, dégradés linéaires, glassmorphisme et styles Iced custom
 │   └─ timezones.rs   # Outils fuseaux, snapshots enrichis, traduction FR et catalogue de 12 villes
 ├─ assets/
 │   └─ themes/        # 11 Thèmes JSON avec dégradés (nord, pro_dark, cyberpunk, dracula, …)
 ├─ config.json        # Configuration principale
 └─ scripts/
     └─ package.ps1    # Packaging Windows (dist/timer_gui)
```

## Schéma de Configuration (`config.json`)
- `version` : number (default: `1`)
- `locale` : string (ex: `"fr-FR"`)
- `time` : `{ use_24h: bool, show_seconds: bool, date_format: string }`
- `window` : `{ width: u32, height: u32, decorations: bool, always_on_top: bool, fullscreen: bool }`
- `theme` : `{ active: string }` → chemin vers un thème JSON
- `clocks` : `[ { label: string, timezone: "local" | IANA, enabled: bool } ]`
- `font` : `{ family_path?: string|null, size_main: u16, size_date: u16 }`

## Schéma de Thème (`assets/themes/*.json`)
- `name` : string (affiché directement dans le sélecteur de thème de l’application)
- `background` : `{ kind: "solid" | "linear_gradient", color?: hex, from?: hex, to?: hex, angle?: number }`
- `foreground` : `{ time_color: hex, date_color: hex, accent_color: hex }`
- `layout` : `{ padding: u16, spacing: u16, corner_radius: u16, shadow: bool }`
- `clock_style` : `{ digit_spacing: u16, colon_blink: bool, align: "left"|"center"|"right" }`

Thèmes fournis : `nord`, `pro_dark`, `pro_light`, `cyberpunk`, `dracula`, `emerald`, `gruvbox_dark`, `solarized_dark`, `solarized_light`, `dark`, `light`.

## Cycle de Vie & Comportement
- Démarrage : charge `config.json` + thème actif ; applique les valeurs par défaut en cas d’erreur ; applique `always_on_top` et `fullscreen` ; prépare les horloges monde.
- Boucle UI : tick 1s ; calcul des snapshots horaires (`ClockSnapshot`) ; mise à l’échelle dynamique selon `window_size`.
- Reload : compare `mtime` de `config.json` et du thème actif ; synchronise immédiatement `last_cfg_mtime` lors des modifications via l’interface pour éviter tout rechargement redondant.
- Résilience : en cas d’erreur JSON/thème, conserve la dernière configuration valide et journalise l’erreur.

## Design & UX (v2.0 Studio)
- **Hiérarchie** : Carte Hero centrale en glassmorphisme avec tuiles numériques `HH` et `MM`, colonne latérale `SEC` / `AM-PM`, barre de progression de la minute et date française encadrée.
- **Grille Monde** : 1 à 4 colonnes adaptatives selon la largeur de la fenêtre ; cartes glassmorphiques avec indicateur `☀ JOUR` / `☾ NUIT`, fuseau IANA, décalage relatif et décalage UTC.
- **Contrôles rapides & Raccourcis** :
  - `F11` ou `F` : Plein écran (`⛶ PLEIN ÉCRAN`)
  - `Espace` ou `Z` : Mode Zen (`✦ ZEN`)
  - `◀` / `▶` ou `T` : Thème précédent / suivant
  - `H` : Bascule 12h / 24h
  - `S` : Afficher / masquer les secondes (`:SS`)

## Commandes & Packaging
- Dev : `cargo run`
- Tests : `cargo test`
- Release : `cargo build --release`
- Packaging Windows : `powershell -ExecutionPolicy Bypass -File scripts/package.ps1` → génère `dist/timer_gui/` prêt à l’emploi.
- Binaire Release Windows sans console : attribut `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` dans `src/main.rs`.

## État d’implémentation (Résumé v2.0)
- **Fait**
  - Structure modulaire (`app`, `config`, `theme`, `timezones`) et UI Iced 0.12.
  - Design Studio Glassmorphique avec dégradés linéaires (`linear_gradient`), ombres portées (`shadow`), alignement (`align`) et espacement (`digit_spacing`).
  - Mise à l’échelle dynamique intégrale (`ui_scale` / `hero_scale`) sur redimensionnement et mode plein écran.
  - Mode Zen (`✦ ZEN`), Plein écran (`fullscreen`), et Épinglage (`always_on_top`) fonctionnels et persistants.
  - Tiroir interactif `+ VILLES` avec 12 métropoles mondiales activables en un clic.
  - Traduction française native des jours et des mois (`Lundi 26 Octobre 2026`).
  - Correction complète du bug de rafraîchissement lors du changement de thème.
- **Backlog futur (optionnel)**
  - Watcher fichiers natif via `notify`.
  - Chargement d’une police TTF externe depuis `font.family_path`.
  - Installateurs natifs (MSI Windows, DMG macOS, AppImage/DEB Linux).

---

# Dev Context — Timer GUI (Rust + Iced)

But : orienter rapidement un développeur sans relire tout le code. Ce document sert de guide d’exécution, de référence config/thème, de carte des fichiers et de checklist de vérification.

## Quick Start
- Lancer en dev : `cargo run`
- Lancer les tests : `cargo test`
- Build release : `cargo build --release`
- Packager (Windows) : `powershell -ExecutionPolicy Bypass -File scripts/package.ps1`
- Exécutable utilisateur : `dist/timer_gui/timer_gui.exe`

## Fichiers Clés (carte)
- Entrée + fenêtre : `src/main.rs`
- Application (state/update/view + responsive scaling + topbar + tiroir villes) : `src/app.rs`
- Configuration JSON : `src/config.rs`
- Thèmes + dégradés + styles Iced custom : `src/theme.rs`
- Fuseaux + snapshots + traduction FR : `src/timezones.rs`
- Thèmes inclus : `assets/themes/*.json`
- Packaging Windows : `scripts/package.ps1`

## Compatibilité des champs de configuration (v2.0)
- `time.use_24h`, `time.show_seconds`, `time.date_format` : **supportés** (et modifiables en direct dans l’UI).
- `clocks[].timezone` (`"local"` ou IANA) et `clocks[].label`/`enabled` : **supportés** (conservation des horloges désactivées dans `config.json` et gestion en direct via `+ VILLES`).
- `window.width/height`, `window.decorations`, `window.always_on_top`, `window.fullscreen` : **tous supportés**.
- `theme.active` : **supporté** (sélecteur déroulant avec noms de thèmes + flèches `◀`/`▶`).
- Thème `background.kind` (`solid` et `linear_gradient` avec `color`, `from`, `to`, `angle`) : **supporté**.
- Thème `foreground.time_color/date_color/accent_color` : **supporté** (hex `#RRGGBB[AA]`).
- Thème `layout.padding/spacing/corner_radius/shadow` : **tous supportés**.
- Thème `clock_style.colon_blink/digit_spacing/align` : **tous supportés**.
- `font.size_main/size_date` : **supportés** (servent de base au calcul du facteur d’échelle dynamique).

## État d’Implémentation (Checklist)
- [x] Horloge locale en tuiles + date en français + fuseaux IANA (format 12/24h, secondes, AM/PM)
- [x] Barre de progression fluide de la minute (0..60s)
- [x] Thèmes JSON avec dégradés linéaires, ombres portées et feuilles de style personnalisées
- [x] Mise à l’échelle dynamique (plein écran / 4K / redimensionnement) et Mode Zen
- [x] Options `always_on_top` et `fullscreen` actives au démarrage et via la barre d’outils
- [x] Tiroir interactif `+ VILLES` (12 villes mondiales) + badges `☀ JOUR` / `☾ NUIT` et décalages relatifs
- [x] Reload par `mtime` synchronisé (zéro gel lors du changement de thème)
- [x] Packaging Windows (`dist/timer_gui`) + binaire Release sans console

## QA Manuelle (5 minutes)
- Lancer l’app : `cargo run` → l’interface Studio s’ouvre centrée avec l’heure en tuiles, la barre de progression, la date en français et les 4 horloges monde par défaut.
- Passer en Plein Écran : cliquer sur `⛶ PLEIN ÉCRAN` ou appuyer sur `F11` → toute l’interface s’agrandit proportionnellement.
- Tester le Mode Zen : cliquer sur `✦ ZEN` ou appuyer sur `Espace` → les horloges monde se masquent et l’horloge centrale passe en très grand format.
- Gérer les villes : cliquer sur `+ VILLES (4)` → activer/désactiver `Sydney`, `Dubaï`, `Séoul`, etc. → la grille se met à jour immédiatement et `config.json` est sauvegardé.
- Changer de thème : utiliser `◀`, `▶`, la touche `T` ou la liste déroulante → le dégradé, les cartes et les couleurs changent instantanément sans gel des horloges.
- Packager : `powershell -ExecutionPolicy Bypass -File scripts/package.ps1` → lancer `dist/timer_gui/timer_gui.exe` (aucune console).

## Bugs Résolus (v2.0)
- **Changement de thème → rafraîchissement des horloges « monde » instable** : **Corrigé**. La sauvegarde de `config.json` lors d’un changement in-app met désormais immédiatement à jour `last_cfg_mtime` et `last_theme_mtime` et reconstruit les données sans déclencher de double rechargement asynchrone au tick suivant.
- **Interface trop petite en plein écran** : **Corrigé**. Ajout d’un système complet de mise à l’échelle dynamique (`ui_scale` et `hero_scale`) piloté par les dimensions réelles de la fenêtre.
- **Suppression involontaire des horloges désactivées lors de la sauvegarde** : **Corrigé**. `Config::load` conserve désormais toutes les entrées de `clocks` et le filtrage `enabled` s’effectue à la construction de la vue.
