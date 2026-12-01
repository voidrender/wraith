# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What is Wraith

Wraith is a Hyprland theme manager that coordinates wallpaper selection, color palette generation, and application theming. Setting a wallpaper triggers: wail palette generation → awww transition → template rendering and deployment → app reload signals. If wail can't decode the image, the pipeline stops before awww runs and the wallpaper doesn't change.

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

# Rebuild and redeploy just the TUI binary
wr-rebuild.sh
```

The built binary goes to `tui/target/release/wraith` and gets copied to `~/.local/bin/wraith` during install.

## Architecture

### Deployment Model — GNU Stow

Each top-level directory is a stow package mirroring `$HOME`. Running `stow -v --no-folding <pkg> -t $HOME` creates one symlink per file:

```
wraith/hypr/.config/hypr/hyprland.lua   →  ~/.config/hypr/hyprland.lua
wraith/waybar/.config/waybar/style.css  →  ~/.config/waybar/style.css
```

Stow packages: `hypr`, `waybar`, `ghostty`, `rofi`, `swaync`, `wlogout`, `wail`, `scripts`

Always stow with `--no-folding`. Without it, stow links a whole directory when the target doesn't exist yet, so files other programs write to `~/.local/bin` or `~/.config/hypr` end up inside the repo. `install.sh` unfolds links left by older installs and moves untracked files back into real directories. `~/Pictures/wallpapers` is created with `mkdir`, not stowed.

User overrides live in three files (not stow-managed, persist across updates):
- `~/.config/hypr/user-vars.lua` returns a table of app overrides (`terminal`, `browser`, etc.), merged into `wraith.apps` before modules load
- `~/.config/hypr/user.lua` holds keybindings, window rules, settings, and startup commands, loaded after modules
- `~/.config/hypr/user-hypridle.conf` holds hypridle `listener` blocks. Wraith's `hypridle.conf` `source`s it, and hypridle logs a config error if it's missing

The install script seeds all three from `hypr/.config/hypr/examples/`.

### Color Pipeline

```
Wallpaper image
  → actions/palette.rs decodes it with the wail crate in-process (PNG/JPEG only) and
    builds the palette. A decode error stops here, before the wallpaper changes
  → awww sets the wallpaper
  → palette.rs writes colors.json, colors, sequences to ~/.cache/wail/, plus sequences
    to open terminals
  → templates in wail/.config/wail/templates/ (installed to ~/.config/wail/templates/) are rendered into ~/.cache/wail/
  → deploy_templates() copies rendered files from ~/.cache/wail/ to app configs:
      colors-hyprland.lua   →  ~/.config/hypr/colors.lua
      colors-waybar.css     →  ~/.config/waybar/theme.css
      colors-ghostty.conf   →  ~/.config/ghostty/theme.ghostty
      colors-rofi.rasi      →  ~/.config/rofi/theme.rasi
      colors-swaync.css     →  ~/.config/swaync/theme.css
      colors-gtk4.css       →  ~/.config/gtk-4.0/gtk.css
  → App reloads: hyprctl reload, killall -SIGUSR2 waybar, killall -SIGUSR2 ghostty, swaync-client -rs
```

### Template Variable System

Templates use pywal's placeholder syntax as implemented by wail: `{color0}` to `{color15}`, `{background}`, `{foreground}`, `{cursor}`, and the `.rgb`/`.strip` variants (wail also supports `.rgba`, `.xrgba`, `.alpha`). wraith skips a template wail can't render and names it in the status line. `palette::tests::repo_templates_render_cleanly` renders every repo template. Each app's template maps these to its native format:

- **Hyprland** (`colors-hyprland.lua`): returns a Lua table, `color4 = "rgb({color4.strip})"`. Literal Lua braces are doubled (`{{`/`}}`) because the syntax follows Python `str.format`
- **Waybar/SwayNC/GTK4** (`colors-*.css`): `@define-color` with `rgba({background.rgb}, 0.8)` for transparency
- **Ghostty** (`colors-ghostty.conf`): `palette = 4={color4}`
- **Rofi** (`colors-rofi.rasi`): palette variables only, like `bg: {background}B3;` (hex + alpha suffix). `base.rasi` imports it and holds the shared panel styling, and `launcher.rasi` (the `config.rasi` theme), `clipboard.rasi`, and `emoji.rasi` import `base.rasi`

App stylesheets import the generated theme file (e.g., `@import "theme.css"`) then reference the `@define-color` variables.

### SwayNC CSS Structure

SwayNC (0.12+, GTK4) uses a modular CSS import chain:
```
style.css
  → @import "../../.cache/wail/colors-swaync.css"   (generated color variables)
  → @import "palette.css"                            (semantic colors, radii, base rules)
  → @import "notifications.css"                      (notification cards, popup + panel)
  → @import "control-center.css"                     (panel shell, notification groups)
  → @import "widgets.css"                            (toggles, sliders, mpris, headers)
```

`palette.css` maps the generated colors to semantic names (`@accent`, `@card`, `@stroke`, `@urgent`, etc.). The other stylesheets use only those names. Don't reintroduce `* { all: unset }`: under GTK4 it strips the layout swaync relies on and makes popups and collapsed groups overlap. Card spacing lives in `.notification-background` padding.

In `config.json`, swaync runs every widget command as `/bin/sh -c "<cmd>"` through `g_shell_parse_argv`. Commands must not contain double quotes and don't need their own `sh -c` wrapper. The `slider` widget also needs an explicit `max_limit`, because a missing value is read as 0 and clamps the slider to 0.

### Rust TUI (`tui/src/`)

- `main.rs` — CLI parsing (clap), pipeline orchestration, delegates to `app::run()` for TUI mode
- `app.rs` — `AppState` state machine with `Tab` enum (Wallpaper, Theme, Reload, Settings)
- `config.rs` — `Config` struct, TOML serialization, loaded from `~/.config/wraith/config.toml`
- `theme.rs` — Parses `~/.cache/wail/colors.json` into `TuiTheme` for ratatui rendering; falls back to Catppuccin
- `actions/` — `wallpaper.rs` (awww), `palette.rs` (wail palette + ~/.cache/wail outputs), `template.rs` (deploy), `reload.rs` (signal apps), `cursor.rs` (XCursor theme detection + apply), `systemd.rs` (random-wallpaper timer)
- `ui/` — Tab renderers: `wallpaper_tab.rs`, `theme_tab.rs`, `reload_tab.rs`, `settings_tab.rs`, `layout.rs` (logo, tabs, status, footer)

### Cursor Theme Pipeline

Independent of the color pipeline. `actions/cursor.rs` scans `/usr/share/icons`, `/usr/local/share/icons`, `~/.local/share/icons`, and `~/.icons` for directories containing a `cursors/` subdirectory (this check is what separates XCursor themes from plain icon themes like Papirus). Applying a cursor writes:

```
~/.config/hypr/cursor.lua         (hl.env XCURSOR_THEME / XCURSOR_SIZE, loaded by hyprland.lua)
~/.config/gtk-3.0/settings.ini    (gtk-cursor-theme-name / -size, merged into existing keys)
~/.config/gtk-4.0/settings.ini    (same)
~/.icons/default/index.theme      (Inherits=<theme>, for XWayland and apps that ignore XCURSOR_THEME)
```

then applies live with `hyprctl setcursor <theme> <size>` and `gsettings set org.gnome.desktop.interface cursor-theme/cursor-size`. Both live calls are best-effort — the on-disk config still takes effect at next login if they fail.

`cursor.lua` is generated and gitignored, and seeded by install.sh so a fresh install gets a themed cursor (hyprland.lua loads it optionally). The GTK settings.ini writer merges rather than overwrites, since it shares the file with `gtk-application-prefer-dark-theme`.

### Waybar Module System

Waybar config (`waybar/.config/waybar/config.jsonc`) imports module definitions from `waybar/.config/waybar/modules/*.jsonc`. The swaync custom module queries notification count via `swaync-client -swb` and toggles the panel on click.

### Generated Files

These are outputs of the color/cursor pipelines. They live in `$HOME`, not the repo, and should never be edited directly:
- `~/.config/hypr/colors.lua`
- `~/.config/hypr/cursor.lua`
- `~/.config/waybar/theme.css`
- `~/.config/ghostty/theme.ghostty`
- `~/.config/rofi/theme.rasi`
- `~/.config/swaync/theme.css`

Their repo paths stay in `.gitignore` because installs from before `--no-folding` write them into the package directories.

## Conventions

- Helper scripts use `wr-` prefix and live in `scripts/.local/bin/`
- Template filenames use `colors-<app>.<ext>` pattern
- CSS stylesheets import a `theme.css` (or `colors-swaync.css`) for color variables, then define layout/styling separately
- Hyprland config is Lua (hyprlang `.conf` is deprecated and breaks in 0.57). `hyprland.lua` `require`s modules (monitors, animations, keybindings, windowrules) and exposes a global `wraith` table (`mainMod`, `apps`, `colors`) to them. Optional files (colors, cursor, user, user-vars) load through a `pcall(require, ...)` helper so a missing file isn't an error
- Validate Hyprland config changes with `Hyprland --verify-config -c hypr/.config/hypr/hyprland.lua`. `hyprctl dispatch` now takes Lua (e.g. `hyprctl dispatch 'hl.dsp.exit()'`)
- User customizations (apps, startup, monitors, extra keybindings) go in `~/.config/hypr/user.lua`, not in wraith-managed files
