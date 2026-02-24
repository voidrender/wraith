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
- **Wallpaper management** — browse, cycle, and apply wallpapers with animated transitions via swww
- **Automatic color extraction** — pywal generates a 16-color palette from each wallpaper
- **Coordinated app theming** — Hyprland, Waybar, Kitty, Rofi, and SwayNC are themed and reloaded in one step
- **Template-based config** — Jinja2 templates map pywal colors into each application's config format
- **Light/dark mode** — toggle between light and dark pywal backends
- **Live settings editing** — modify swww transitions and wallpaper directory from the TUI
- **Helper scripts** — volume, brightness, screenshot, and window management utilities
- **GNU Stow deployment** — configs are symlinked into place for easy version control

## Screenshots

_Coming soon._

## Requirements

| Dependency | Purpose |
|---|---|
| [Hyprland](https://hyprland.org) | Wayland compositor |
| [swww](https://github.com/LGFae/swww) | Wallpaper daemon (must be running) |
| [pywal](https://github.com/dylanaraps/pywal) (`wal`) | Color scheme generation |
| [GNU Stow](https://www.gnu.org/software/stow/) | Symlink-based config deployment |
| [Rust toolchain](https://rustup.rs) (`cargo`) | Building the TUI binary |
| [Waybar](https://github.com/Alexays/Waybar) | Status bar |
| [Kitty](https://sw.kovidgoyal.net/kitty/) | Terminal emulator |
| [Rofi](https://github.com/lbonn/rofi) | Application launcher (Wayland fork) |
| [SwayNC](https://github.com/ErikReider/SwayNotificationCenter) | Notification daemon |

Additional runtime dependencies used by helper scripts: `brightnessctl`, `wpctl`, `grim`, `slurp`, `wl-copy`, `notify-send`, `jq`, `playerctl`, `wlogout`.

## Installation

```bash
git clone https://github.com/<your-user>/wraith.git
cd wraith
./install.sh
```

The install script will:

1. Check that `stow`, `wal`, and `cargo` are installed
2. Back up existing configs to `~/.config/wraith-backup-<timestamp>/`
3. Stow all config packages (`hypr`, `waybar`, `kitty`, `rofi`, `swaync`, `wlogout`, `scripts`, `wal`, `wallpapers`)
4. Build the Rust binary with `cargo build --release`
5. Copy the binary to `~/.local/bin/wraith`
6. Create a default `~/.config/wraith/config.toml` if one doesn't exist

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

When a wallpaper is applied, wraith runs the full pipeline: set wallpaper via swww, generate colors with pywal, deploy templates to app configs, and reload all applications.

## TUI Keybindings

### Global

| Key | Action |
|---|---|
| `q` / `Esc` | Quit |
| `Tab` | Next tab |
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
| `Enter` | Edit field / save changes |
| `Esc` | Cancel edit |
| `Backspace` | Delete character |

## Configuration

Config file: `~/.config/wraith/config.toml`

Created automatically on first run with these defaults:

```toml
wallpaper_dir = "~/Pictures/wallpapers"
light_mode = false

[swww]
transition_type = "grow"
transition_duration = 3
transition_fps = 60
transition_pos = "center"
```

| Field | Type | Description |
|---|---|---|
| `wallpaper_dir` | string | Path to wallpaper directory (supports `~`) |
| `light_mode` | bool | Use pywal's light color backend |
| `swww.transition_type` | string | Transition effect (`grow`, `fade`, `wipe`, `wave`, etc.) |
| `swww.transition_duration` | u32 | Transition duration in seconds |
| `swww.transition_fps` | u32 | Transition frames per second |
| `swww.transition_pos` | string | Transition origin (`center`, `top`, `bottom`, etc.) |

## Themed Applications

| Application | Reload Method | Template | Deployed To |
|---|---|---|---|
| Hyprland | `hyprctl reload` | `colors-hyprland.conf` | `~/.config/hypr/colors.conf` |
| Waybar | `killall -SIGUSR2 waybar` | `colors-waybar.css` | `~/.config/waybar/theme.css` |
| Kitty | `killall -SIGUSR1 kitty` | `colors-kitty.conf` | `~/.config/kitty/theme.conf` |
| SwayNC | `swaync-client -rs` | `colors-swaync.css` | `~/.config/swaync/theme.css` |
| Rofi | _(reads on launch)_ | `colors-rofi.rasi` | `~/.config/rofi/theme.rasi` |

Templates live in `wal/.config/wal/templates/` and use pywal's Jinja2 syntax (`{color0}`–`{color15}`, `{background}`, `{foreground}`, `{cursor}`).

## Helper Scripts

Installed to `~/.local/bin/`:

| Script | Description |
|---|---|
| `wr-volume.sh` | Volume control via PipeWire (`up`, `down`, `mute`, `mic-mute`) |
| `wr-brightness.sh` | Brightness control via brightnessctl (`up`, `down`) |
| `wr-screenshot.sh` | Screenshot capture via grim+slurp (`area`, `monitor`, `all`) |
| `wr-dontkillsteam.sh` | Minimizes Steam instead of killing it; kills other windows normally |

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
├── kitty/                      # Kitty config (stowed)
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
