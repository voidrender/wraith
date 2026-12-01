# CLAUDE.md

Guidance for Claude Code in this repository. The README covers installation, keybindings, user overrides and the cursor picker. This file holds the code map and the rules that aren't obvious from the code.

## What is Wraith

A Hyprland theme manager. Setting a wallpaper runs: wail builds a palette → awww sets the wallpaper → templates are rendered and deployed → apps reload. If wail can't decode the image, the pipeline stops before awww runs and the wallpaper doesn't change.

## Build and Test

```bash
cargo build --release --manifest-path tui/Cargo.toml
cargo test --manifest-path tui/Cargo.toml [test_name]
cargo clippy --manifest-path tui/Cargo.toml --all-targets -- -D warnings
shellcheck install.sh scripts/.local/bin/*.sh   # CI runs this too
wr-rebuild.sh                                   # rebuild and copy to ~/.local/bin/wraith
```

## Stow

Each top-level directory (`hypr`, `waybar`, `ghostty`, `rofi`, `swaync`, `wlogout`, `wail`, `scripts`) is a stow package mirroring `$HOME`.

- Always stow with `--no-folding`. Without it, stow links a whole directory when the target doesn't exist, and files other programs write to `~/.local/bin` or `~/.config/hypr` end up inside the repo. `install.sh` unfolds links from older installs and prunes dangling ones.
- When a package is renamed or dropped, add the old name to `LEGACY_PACKAGES` in `install.sh` so existing installs get unlinked.
- `~/Pictures/wallpapers` is created with `mkdir`, never stowed.
- User overrides (`user-vars.lua`, `user.lua`, `user-hypridle.conf` in `~/.config/hypr/`) are not stow-managed. Customizations go there, not in wraith-managed files.

## Color Pipeline

- `actions/palette.rs` decodes the wallpaper with the wail crate (PNG and JPEG only), writes `colors.json`, `colors` and `sequences` to `~/.cache/wail/`, and renders `~/.config/wail/templates/` (the `wail` package) into the same directory. Both paths stay under `$HOME` even when the XDG variables point elsewhere, because install.sh stows into `$HOME` and SwayNC imports the cache by a relative path.
- `actions/template.rs` (`MAPPINGS`) copies the rendered files into each app's config. `actions/reload.rs` signals the apps.
- Generated files (`~/.config/hypr/colors.lua`, `cursor.lua`, `~/.config/waybar/theme.css`, and so on) are outputs. Never edit them. Their repo paths stay in `.gitignore` because folded installs from before `--no-folding` wrote them into the packages.

Templates use pywal's placeholder syntax as wail implements it: `{color0}` to `{color15}`, `{background}`, `{foreground}`, `{cursor}`, with `.rgb` and `.strip` variants. Literal braces must be doubled (`{{`, `}}`), which matters most in `colors-hyprland.lua` since it returns a Lua table. A template wail can't render is skipped and named in the status line. `palette::tests::repo_templates_render_cleanly` renders every repo template, so run it after editing one. New templates follow the `colors-<app>.<ext>` name pattern and need a `MAPPINGS` entry.

## SwayNC

- `style.css` imports `../../.cache/wail/colors-swaync.css`, then `palette.css`, which maps the colors to semantic names (`@accent`, `@card`, `@stroke`, `@urgent`). The other stylesheets use only the semantic names.
- Don't reintroduce `* { all: unset }`. Under GTK4 it strips the layout swaync relies on, and popups and collapsed groups overlap. Card spacing lives in `.notification-background` padding.
- In `config.json`, every widget command runs as `/bin/sh -c "<cmd>"` through `g_shell_parse_argv`. Commands must not contain double quotes and don't need their own `sh -c`.
- The `slider` widget needs an explicit `max_limit`. A missing value reads as 0 and clamps the slider to 0.

## Hyprland

- Config is Lua. hyprlang `.conf` is deprecated and breaks in 0.57.
- `hyprland.lua` `require`s the modules and exposes a global `wraith` table (`mainMod`, `apps`, `colors`). Optional files (colors, cursor, user, user-vars) load through a `pcall(require, ...)` helper, so a missing file isn't an error.
- Validate changes with `Hyprland --verify-config -c hypr/.config/hypr/hyprland.lua`.
- `hyprctl dispatch` takes Lua, for example `hyprctl dispatch 'hl.dsp.exit()'`.

## Rust TUI (`tui/src/`)

- `main.rs`: CLI flags and `run_apply_pipeline`. With no flags it starts the TUI through `app::run()`.
- `app.rs`: `AppState` and the `Tab` enum. `ui/` has one renderer per tab plus `layout.rs`.
- `config.rs`: `~/.config/wraith/config.toml`. `theme.rs`: TUI colors from `~/.cache/wail/colors.json`, with a Catppuccin fallback.
- `actions/`: `palette.rs`, `wallpaper.rs` (scanning, cycling, awww), `template.rs`, `reload.rs`, `cursor.rs`, `systemd.rs` (random-wallpaper timer).
- `cursor.rs` treats a directory as an XCursor theme only if it has a `cursors/` subdirectory, which separates it from icon themes like Papirus. Its GTK `settings.ini` writer merges keys instead of overwriting, because the file also holds `gtk-application-prefer-dark-theme`.

## Conventions

- Helper scripts are named `wr-*.sh` and live in `scripts/.local/bin/`.
