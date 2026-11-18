```
 █     █░ ██▀███   ▄▄▄       ██▓▄▄▄█████▓ ██░ ██
▓█░ █ ░█░▓██ ▒ ██▒▒████▄    ▓██▒▓  ██▒ ▓▒▓██░ ██▒
▒█░ █ ░█ ▓██ ░▄█ ▒▒██  ▀█▄  ▒██▒▒ ▓██░ ▒░▒██▀▀██░
░█░ █ ░█ ▒██▀▀█▄  ░██▄▄▄▄██ ░██░░ ▓██▓ ░ ░▓█ ░██
░░██▒██▓ ░██▓ ▒██▒ ▓█   ▓██▒░██░  ▒██▒ ░ ░▓█▒░██▓
░ ▓░▒ ▒  ░ ▒▓ ░▒▓░ ▒▒   ▓▒█░░▓    ▒ ░░    ▒ ░░▒░▒
  ▒ ░ ░    ░▒ ░ ▒░  ▒   ▒▒ ░ ▒ ░    ░     ▒ ░▒░ ░
  ░   ░    ░░   ░   ░   ▒    ▒ ░  ░       ░  ░░ ░
    ░       ░           ░  ░ ░             ░  ░  ░
```

Lightweight Hyprland theme manager with pywal integration.

Wraith coordinates wallpaper selection, color scheme generation, and application theming through a single CLI tool and interactive TUI. Set a wallpaper and every themed application updates automatically.

## Features

- **Interactive TUI** — 4-tab interface (Wallpaper, Theme, Reload, Settings) with vim-style keybindings
- **Wallpaper management** — browse, cycle, and apply wallpapers with animated transitions via awww
- **Automatic color extraction** — pywal generates a 16-color palette from each wallpaper
- **Coordinated app theming** — Hyprland, Waybar, Ghostty, Rofi, and SwayNC are themed and reloaded in one step
- **Template-based config** — Jinja2 templates map pywal colors into each application's config format
- **Light/dark mode** — toggle between light and dark pywal backends
- **Live settings editing** — modify awww transitions and wallpaper directory from the TUI
- **Helper scripts** — volume, brightness, screenshot, and window management utilities
- **GNU Stow deployment** — configs are symlinked into place for easy version control

## Screenshots

_Coming soon._

## Requirements

- An **Arch-based** distro (install script uses `pacman`)
- [Hyprland](https://hyprland.org) as your Wayland compositor

All other dependencies are installed automatically by `install.sh`:

- **Official repos:** `stow`, `python-pywal`, `rustup`, `waybar`, `ghostty`, `awww`, `brightnessctl`, `grim`, `slurp`, `wl-clipboard`, `jq`, `playerctl`, `libnotify`
- **AUR** (requires `paru` or `yay`): `rofi-wayland`, `swaync`, `wlogout`, `hyprpicker`

## Installation

```bash
git clone https://github.com/<your-user>/wraith.git
cd wraith
./install.sh
```

The install script will:

1. Install official repo dependencies via `pacman` (prompts for sudo)
2. Install AUR dependencies via `paru`/`yay` if available
3. Set up the stable Rust toolchain via `rustup` if needed
3. Back up existing configs to `~/.config/wraith-backup-<timestamp>/`
4. Stow all config packages (`hypr`, `waybar`, `ghostty`, `rofi`, `swaync`, `wlogout`, `scripts`, `wal`, `wallpapers`)
5. Build the Rust binary with `cargo build --release`
6. Copy the binary to `~/.local/bin/wraith`
7. Create a default `~/.config/wraith/config.toml` if one doesn't exist

## Usage

```bash
# Launch the interactive TUI
wraith

# Apply a specific wallpaper (runs the full pipeline)
wraith --apply ~/Pictures/wallpapers/photo.jpg

# Cycle wallpapers
wraith --next-wallpaper
wraith --prev-wallpaper

# Reload all themed applications
wraith --reload
```

When a wallpaper is applied, wraith runs the full pipeline: set wallpaper via awww, generate colors with pywal, deploy templates to app configs, and reload all applications.

## TUI Keybindings

### Global

| Key | Action |
|---|---|
| `q` / `Esc` | Quit |
| `Tab` / `Shift+Tab` | Next / previous tab |
| `1`–`4` | Jump to tab |

### Wallpaper Tab

| Key | Action |
|---|---|
| `j` / `Down` | Next wallpaper |
| `k` / `Up` | Previous wallpaper |
| `Enter` | Apply selected wallpaper |

### Theme Tab

| Key | Action |
|---|---|
| `l` / `Enter` | Toggle light/dark mode |
| `r` | Regenerate colors from current wallpaper |

### Reload Tab

| Key | Action |
|---|---|
| `j` / `Down` | Next app |
| `k` / `Up` | Previous app |
| `Enter` | Reload selected app |
| `a` | Reload all apps |

### Settings Tab

| Key | Action |
|---|---|
| `j` / `Down` | Next field |
| `k` / `Up` | Previous field |
| `h` / `l` | Cycle options (Cursor Theme) |
| `Enter` | Edit field / save changes |
| `Esc` | Cancel edit |
| `Backspace` | Delete character |

The Cursor Theme field lists every XCursor theme found in `/usr/share/icons`,
`~/.local/share/icons`, and `~/.icons` — step through them with `h`/`l` and each
one applies immediately, or press `Enter` to type a name directly. Changing the
cursor writes `~/.config/hypr/cursor.lua` (loaded by `hyprland.lua`), the
GTK 3/4 `settings.ini` cursor keys, and `~/.icons/default/index.theme`, then
applies it live via `hyprctl setcursor` and `gsettings` — no relogin needed.

## Configuration

Config file: `~/.config/wraith/config.toml`

Created automatically on first run with these defaults:

```toml
wallpaper_dir = "~/Pictures/wallpapers"
light_mode = false

[awww]
transition_type = "grow"
transition_duration = 3
transition_fps = 60
transition_pos = "center"

[cursor]
theme = "Bibata-Modern-Ice"
size = 24
```

Set `WRAITH_CONFIG` to point wraith at a different config file:

```bash
WRAITH_CONFIG=~/.config/wraith/alt.toml wraith
```

| Field | Type | Description |
|---|---|---|
| `wallpaper_dir` | string | Path to wallpaper directory (supports `~`) |
| `light_mode` | bool | Use pywal's light color backend |
| `awww.transition_type` | string | Transition effect (`grow`, `fade`, `wipe`, `wave`, etc.) |
| `awww.transition_duration` | u32 | Transition duration in seconds |
| `awww.transition_fps` | u32 | Transition frames per second |
| `awww.transition_pos` | string | Transition origin (`center`, `top`, `bottom`, etc.) |

## Themed Applications

| Application | Reload Method | Template | Deployed To |
|---|---|---|---|
| Hyprland | `hyprctl reload` | `colors-hyprland.lua` | `~/.config/hypr/colors.lua` |
| Waybar | `killall -SIGUSR2 waybar` | `colors-waybar.css` | `~/.config/waybar/theme.css` |
| Ghostty | `killall -SIGUSR2 ghostty` | `colors-ghostty.conf` | `~/.config/ghostty/theme.ghostty` |
| SwayNC | `swaync-client -rs` | `colors-swaync.css` | `~/.config/swaync/theme.css` |
| GTK4/libadwaita | _(reads on launch)_ | `colors-gtk4.css` | `~/.config/gtk-4.0/gtk.css` |
| Rofi | _(reads on launch)_ | `colors-rofi.rasi` | `~/.config/rofi/theme.rasi` |

Templates live in `wal/.config/wal/templates/` and use pywal's Jinja2 syntax (`{color0}`–`{color15}`, `{background}`, `{foreground}`, `{cursor}`).

## Helper Scripts

Installed to `~/.local/bin/`:

| Script | Description |
|---|---|
| `wr-volume.sh` | Volume control via PipeWire (`up`, `down`, `mute`, `mic-mute`) |
| `wr-brightness.sh` | Brightness control via brightnessctl (`up`, `down`) |
| `wr-screenshot.sh` | Screenshot capture via grim+slurp (`area`, `monitor`, `all`) |

## Project Structure

```
wraith/
├── tui/                        # Rust TUI binary
│   └── src/
│       ├── main.rs             # CLI parsing and pipeline execution
│       ├── app.rs              # TUI state machine and keybindings
│       ├── config.rs           # Config loading and serialization
│       ├── theme.rs            # Pywal color parsing, TUI theme
│       ├── actions/            # Wallpaper, pywal, reload, template actions
│       └── ui/                 # Tab rendering (wallpaper, theme, reload, settings)
├── hypr/                       # Hyprland config (stowed)
├── waybar/                     # Waybar config (stowed)
├── ghostty/                    # Ghostty config (stowed)
├── rofi/                       # Rofi config (stowed)
├── swaync/                     # SwayNC config (stowed)
├── wlogout/                    # Logout menu config (stowed)
├── wal/                        # Pywal templates (stowed)
├── scripts/                    # Helper scripts (stowed)
├── wallpapers/                 # Default wallpaper directory (stowed)
└── install.sh                  # Installation script
```

## License

_No license specified yet._
