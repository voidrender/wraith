# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What is Wraith

Wraith is a Hyprland theme manager that coordinates wallpaper selection, pywal color generation, and application theming. Setting a wallpaper triggers: swww transition → pywal palette extraction → Jinja2 template deployment → app reload signals.

## Build and Test

```bash
# Build the TUI binary
cargo build --release --manifest-path tui/Cargo.toml

# Run tests
cargo test --manifest-path tui/Cargo.toml

# Run a single test
cargo test --manifest-path tui/Cargo.toml test_name

# Full install (pacman deps, stow, build, deploy binary)
./install.sh
```

The built binary goes to `tui/target/release/wraith` and gets copied to `~/.local/bin/wraith` during install.

## Architecture

### Deployment Model — GNU Stow

Each top-level directory is a stow package mirroring `$HOME`. Running `stow -v <pkg> -t $HOME` creates symlinks:

```
wraith/hypr/.config/hypr/hyprland.conf  →  ~/.config/hypr/hyprland.conf
wraith/waybar/.config/waybar/style.css  →  ~/.config/waybar/style.css
```

Stow packages: `hypr`, `waybar`, `kitty`, `rofi`, `swaync`, `wlogout`, `wal`, `scripts`, `wallpapers`

User overrides live in two files (not stow-managed, persist across updates):
- `~/.config/hypr/user-vars.conf` — variable overrides (`$TERMINAL`, `$BROWSER`, etc.), sourced before modules
- `~/.config/hypr/user.conf` — keybindings, window rules, settings, exec-once, sourced after modules

The install script seeds both from `hypr/.config/hypr/examples/`.

### Color Pipeline

```
Wallpaper image
  → wal -i <image> [-l] -n -q -e        (pywal generates ~/.cache/wal/)
  → Jinja2 templates in wal/.config/wal/templates/ are rendered by pywal
  → deploy_templates() copies rendered files from ~/.cache/wal/ to app configs:
      colors-hyprland.conf  →  ~/.config/hypr/colors.conf
      colors-waybar.css     →  ~/.config/waybar/theme.css
      colors-kitty.conf     →  ~/.config/kitty/theme.conf
      colors-rofi.rasi      →  ~/.config/rofi/theme.rasi
      colors-swaync.css     →  ~/.config/swaync/theme.css
      colors-gtk4.css       →  ~/.config/gtk-4.0/gtk.css
  → App reloads: hyprctl reload, killall -SIGUSR2 waybar, killall -SIGUSR1 kitty, swaync-client -rs
```

### Template Variable System

Pywal templates use `{color0}`–`{color15}`, `{background}`, `{foreground}`, `{cursor}`, and `.rgb`/`.strip` variants. Each app's template maps these to its native format:

- **Hyprland** (`colors-hyprland.conf`): `$color4 = rgb({color4.strip})`
- **Waybar/SwayNC/GTK4** (`colors-*.css`): `@define-color` with `rgba({background.rgb}, 0.8)` for transparency
- **Kitty** (`colors-kitty.conf`): `color4 {color4}`
- **Rofi** (`colors-rofi.rasi`): `main-bg: {background}E6;` (hex + alpha suffix)

App stylesheets import the generated theme file (e.g., `@import "theme.css"`) then reference the `@define-color` variables.

### SwayNC CSS Structure

SwayNC uses a modular CSS import chain:
```
style.css
  → @import "../../.cache/wal/colors-swaync.css"   (pywal color variables)
  → @import "notifications.css"                      (floating popup styling)
  → @import "control-center.css"                     (panel + widget styling)
```

The `colors-swaync.css` template defines semantic aliases (`@noti-bg`, `@cc-border`, `@background-alt`, etc.) over the raw pywal colors. The CSS files use GTK CSS conventions (`alpha()`, `@define-color`).

### Rust TUI (`tui/src/`)

- `main.rs` — CLI parsing (clap), pipeline orchestration, delegates to `app::run()` for TUI mode
- `app.rs` — `AppState` state machine with `Tab` enum (Wallpaper, Theme, Reload, Settings)
- `config.rs` — `Config` struct, TOML serialization, loaded from `~/.config/wraith/config.toml`
- `theme.rs` — Parses `~/.cache/wal/colors.json` into `TuiTheme` for ratatui rendering; falls back to Catppuccin
- `actions/` — `wallpaper.rs` (swww), `pywal.rs` (wal), `template.rs` (deploy), `reload.rs` (signal apps)
- `ui/` — Tab renderers: `wallpaper_tab.rs`, `theme_tab.rs`, `reload_tab.rs`, `settings_tab.rs`, `layout.rs` (logo, tabs, status, footer)

### Waybar Module System

Waybar config (`waybar/.config/waybar/config.jsonc`) imports module definitions from `waybar/.config/waybar/modules/*.jsonc`. The swaync custom module queries notification count via `swaync-client -swb` and toggles the panel on click.

### Generated Files (gitignored)

These are outputs of the color pipeline — never edit directly:
- `hypr/.config/hypr/colors.conf`
- `waybar/.config/waybar/theme.css`
- `kitty/.config/kitty/theme.conf`
- `rofi/.config/rofi/theme.rasi`
- `swaync/.config/swaync/theme.css`

## Conventions

- Helper scripts use `wr-` prefix and live in `scripts/.local/bin/`
- Pywal template filenames use `colors-<app>.<ext>` pattern
- CSS stylesheets import a `theme.css` (or `colors-swaync.css`) for color variables, then define layout/styling separately
- Hyprland config uses `source =` imports for modularity (colors, monitors, animations, keybindings, windowrules)
- User customizations (apps, startup, monitors, extra keybindings) go in `~/.config/hypr/user.conf`, not in wraith-managed files
