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

Wraith is a Hyprland desktop that themes itself from your wallpaper.

Pick a wallpaper and wraith sets it with an animated transition, pulls a color palette out of it with [wail](https://github.com/voidrender/wail), writes that palette into Hyprland, Waybar, Ghostty, Rofi, SwayNC, and GTK4, then tells each app to reload. One keypress recolors the whole desktop.

It ships as two pieces:

- **The `wraith` binary**, a Rust CLI and TUI that runs the theme pipeline and manages wallpapers, light/dark mode, and cursor themes.
- **A set of dotfiles** for Hyprland and the apps around it, installed with GNU Stow so they stay under version control.

## Demo

https://github.com/user-attachments/assets/288dc431-4b61-4000-956d-39bb9c6fd51d

Switching wallpapers from the `wraith` TUI. Waybar, the window borders, and the TUI itself take on each wallpaper's palette.

Wallpapers: [Green nebula with stars in deep space](https://unsplash.com/illustrations/green-nebula-with-stars-in-deep-space-JzAvCzl14rY) by [Dihumichi](https://unsplash.com/@dihumichi) and [Wavy orange and dark purple abstract background](https://unsplash.com/illustrations/wavy-orange-and-dark-purple-abstract-background-2MB8KwRBYF4) by [Simple Wallpapers](https://unsplash.com/@simple_wallpapers), both under the [Unsplash License](https://unsplash.com/license).

## Requirements

- An Arch-based distro. The installer uses `pacman`.
- [Hyprland](https://hyprland.org) 0.57 or newer. The config is written in Lua.
- `paru` or `yay` for the AUR packages. Without one, the installer prints the list for you to install by hand.

The installer pulls in everything else, including awww, Waybar, Ghostty, Rofi, SwayNC, wlogout, PipeWire, fonts, and the Papirus and Bibata icon and cursor themes. See `PACMAN_DEPS` and `AUR_DEPS` in [`install.sh`](install.sh) for the full list.

## Install

```bash
git clone https://github.com/voidrender/wraith.git
cd wraith
./install.sh
```

Run `./install.sh --help` for all options. The installer:

1. Installs packages from the official repos and the AUR, plus the stable Rust toolchain.
2. Asks whether to set up DDC/CI brightness control for external monitors (see [Monitor brightness](#monitor-brightness)). Pass `--ddcci` or `--no-ddcci` to answer up front.
3. Sets up gnome-keyring so apps that store passwords through libsecret have somewhere to put them (see [Keyring](#keyring)).
4. Copies any existing configs that aren't already wraith's links to `~/.config/wraith-backup-<timestamp>/`.
5. Links the config files into `$HOME` with Stow. Each file gets its own symlink, so the directories themselves stay real and files other programs write there stay out of the repo.
6. Creates `~/.config/hypr/user.lua`, `user-vars.lua`, `user-hypridle.conf`, and `cursor.lua` if they don't exist yet.
7. Builds `wraith` and copies it to `~/.local/bin/wraith`.
8. Writes a default `~/.config/wraith/config.toml`.

Running it again is safe. It re-stows everything and leaves your `user.lua`, `user-vars.lua`, and `user-hypridle.conf` alone. Older versions linked whole directories such as `~/.local/bin` and `~/Pictures` into the repo. If it finds one of those links, it turns it back into a real directory and moves your files into it.

After pulling changes to the Rust code, `wr-rebuild.sh` rebuilds and redeploys just the binary.

### Uninstall

```bash
./install.sh --uninstall
```

This removes the config links, the `wraith` binary, the generated theme files, the random wallpaper timer, the DDC/CI service if you set it up, and any gnome-keyring PAM lines the installer added. Your `user.lua`, `user-vars.lua`, `user-hypridle.conf`, and `config.toml` stay, as do the GTK theme and cursor settings and every installed package. It finishes by printing the oldest `~/.config/wraith-backup-*` directory so you can copy your old configs back.

## Usage

Run `wraith` with no arguments to open the TUI, or press `Super+R`.

The CLI covers the same actions for scripts and keybindings:

| Command | What it does |
|---|---|
| `wraith --apply <image>` | Apply an image and run the full theme pipeline |
| `wraith --next-wallpaper` | Apply the next wallpaper in the directory (`Super+Alt+Right`) |
| `wraith --prev-wallpaper` | Apply the previous wallpaper (`Super+Alt+Left`) |
| `wraith --random` | Apply a random wallpaper |
| `wraith --reload` | Reload every themed app without changing colors |

### The TUI

The TUI has four tabs. Switch with `Tab`/`Shift+Tab` or `1` through `4`, and quit with `q` or `Esc`.

The Wallpaper tab lists the images in your wallpaper directory.

| Key | Action |
|---|---|
| `j`/`k` | Move down/up |
| `Enter` | Apply the selected wallpaper |
| `r` | Apply a random wallpaper |
| `/` | Filter by name. `Enter` keeps the filter, `Esc` clears it |

The Theme tab controls the palette.

| Key | Action |
|---|---|
| `l` or `Enter` | Toggle light/dark mode |
| `r` | Regenerate colors from the current wallpaper |

The Reload tab restarts themed apps one at a time or all at once.

| Key | Action |
|---|---|
| `j`/`k` | Move down/up |
| `Enter` | Reload the selected app |
| `a` | Reload all apps |

The Settings tab edits `config.toml` in place.

| Key | Action |
|---|---|
| `j`/`k` | Move down/up |
| `Enter` | Edit the field, then `Enter` again to save |
| `Esc` | Cancel the edit |
| `h`/`l` | Step through installed cursor themes |

Cursor changes apply right away, with no relogin. Wraith finds every XCursor theme under `/usr/share/icons`, `/usr/local/share/icons`, `~/.local/share/icons`, and `~/.icons`. It writes the choice to `~/.config/hypr/cursor.lua`, the GTK 3 and 4 `settings.ini` files, and `~/.icons/default/index.theme`, then applies it live through `hyprctl setcursor` and `gsettings`.

Setting a random interval above zero installs a systemd user timer (`wraith-random.timer`) that runs `wraith --random` every N minutes. Setting it back to zero removes the timer.

## Configuration

### Wraith

`~/.config/wraith/config.toml` is created on first run. Set `WRAITH_CONFIG` to use a different file.

```toml
wallpaper_dir = "~/Pictures/wallpapers"
light_mode = false
random_interval = 0        # minutes between random wallpapers; 0 disables

[awww]
transition_type = "grow"   # grow, fade, wipe, wave, outer, ...
transition_duration = 3    # seconds
transition_fps = 60
transition_pos = "center"

[cursor]
theme = "Bibata-Modern-Ice"
size = 24
```

### Hyprland

The stowed Hyprland files belong to wraith and get replaced on update. Put your own changes in these files, which wraith never touches:

- `~/.config/hypr/user-vars.lua` returns a table of default apps, which `Super+T`, `Super+E`, `Super+C`, and `Super+B` open. The defaults are Ghostty, Nautilus, VS Code (`code`), and Firefox. The installer sets up Ghostty and Nautilus but not VS Code or Firefox, so install those or point `editor` and `browser` at apps you use.

  ```lua
  return {
      terminal = "ghostty",
      browser  = "firefox",
  }
  ```

- `~/.config/hypr/user.lua` loads after all of wraith's modules, so anything set there wins. Use it for monitors, extra keybindings, window rules, and startup apps. The global `wraith` table (`wraith.mainMod`, `wraith.apps`, `wraith.colors`) is available there.

- `~/.config/hypr/user-hypridle.conf` holds hypridle's idle timeouts. By default it has none, so the screen only locks before sleep. The file has commented-out examples for dimming, locking, turning the screen off, and suspending. Uncomment the ones you want and restart hypridle. Keep the file even if it's empty, because wraith's `hypridle.conf` sources it.

Check your changes with:

```bash
Hyprland --verify-config -c ~/.config/hypr/hyprland.lua
```

## How theming works

```
wallpaper ─▶ wail ─▶ awww ─▶ ~/.cache/wail/colors-* ─▶ app configs ─▶ reload
```

1. Wraith builds a palette from the image with wail. Wallpapers must be PNG or JPEG. If wail can't decode the image, wraith reports the error and stops, and the wallpaper doesn't change.
2. awww sets the wallpaper with the configured transition.
3. Wraith renders each template in `wail/.config/wail/templates/` into `~/.cache/wail/`.
4. Wraith copies the rendered files into each app's config directory.
5. Wraith signals each running app to reload.

| App | Template | Written to | Reload |
|---|---|---|---|
| Hyprland | `colors-hyprland.lua` | `~/.config/hypr/colors.lua` | `hyprctl reload` |
| Waybar | `colors-waybar.css` | `~/.config/waybar/theme.css` | `SIGUSR2` |
| Ghostty | `colors-ghostty.conf` | `~/.config/ghostty/theme.ghostty` | `SIGUSR2` |
| SwayNC | `colors-swaync.css` | `~/.config/swaync/theme.css` | `swaync-client -rs` |
| Rofi | `colors-rofi.rasi` | `~/.config/rofi/theme.rasi` | next launch |
| GTK4 | `colors-gtk4.css` | `~/.config/gtk-4.0/gtk.css` | next launch |

Templates use pywal's placeholder syntax, which wail implements: `{color0}` through `{color15}`, `{background}`, `{foreground}`, and `{cursor}`, plus `.rgb` and `.strip` variants. Any literal brace in a template has to be doubled (`{{` and `}}`). If a template uses a placeholder wail doesn't support, wraith skips that template and names it in the status line. To theme another app, add a `colors-<app>.<ext>` template and a matching entry in `tui/src/actions/template.rs`.

## Helper scripts

These are stowed into `~/.local/bin/` and wired to keybindings, Waybar, and the SwayNC panel.

| Script | Purpose | Bound to |
|---|---|---|
| `wr-volume.sh` | Volume and mic mute through `wpctl`, with a notification | Media keys |
| `wr-brightness.sh` | Backlight control through `brightnessctl` | Brightness keys |
| `wr-screenshot.sh` | `area`, `monitor`, or `all` screenshots, saved and copied | `Super+P`, `Super+Alt+P`, `Print`, SwayNC panel |
| `wr-emoji.sh` | Emoji picker through rofimoji | `Super+.` |
| `wr-updates.sh` | Counts pending pacman and AUR updates for the Waybar badge and the SwayNC update button | Waybar |
| `wr-sysupdate.sh` | Runs a full system update in a Ghostty window, through paru or yay if installed and pacman otherwise | Waybar update badge, SwayNC panel |
| `wr-rebuild.sh` | Rebuild and redeploy the `wraith` binary | |

## Monitor brightness

Laptop panels work out of the box. External monitors need DDC/CI, which changes system files, so the installer only sets it up if you say yes or pass `--ddcci`. When enabled, it:

- installs `ddcci-driver-linux-dkms-git` (the stable package doesn't build on kernel 6.19 and newer),
- loads `i2c-dev` and `ddcci_backlight` at boot,
- adds a `wraith-ddcci-attach` systemd service that binds the driver to each monitor once its DDC channel is up,
- adds you to the `video` group, which `brightnessctl` needs. Log out and back in once for this to take effect.

Later runs keep it without asking.

If the brightness keys do nothing on an external monitor, check `ls /sys/class/backlight` and `systemctl status wraith-ddcci-attach`.

## Keyring

Browsers, VS Code, `git-credential-libsecret`, and other apps that use the Secret Service API keep their passwords in gnome-keyring. The installer enables `gnome-keyring-daemon.socket` and checks the PAM file of your login screen so the keyring unlocks with your login password:

- If the file already loads `pam_gnome_keyring.so`, as ly, SDDM, GDM, and LightDM do, the installer leaves it alone.
- Otherwise (greetd or a TTY login, for example) it appends the lines to `/etc/pam.d/greetd` or `/etc/pam.d/login`, between `# wraith: gnome-keyring` markers. Uninstalling removes them.

Seahorse (Passwords and Keys) is installed too, for browsing or deleting stored secrets.

## Development

```bash
cargo build --release --manifest-path tui/Cargo.toml
cargo test --manifest-path tui/Cargo.toml
```

CI also runs clippy and shellcheck, and fails on any warning. Run them before opening a pull request:

```bash
cargo clippy --manifest-path tui/Cargo.toml --all-targets -- -D warnings
shellcheck install.sh scripts/.local/bin/*.sh
```

Repository layout:

```
tui/          Rust source for the wraith binary
hypr/         Hyprland, hyprlock, and hypridle config
waybar/       Waybar config, modules, and styles
ghostty/      Ghostty config
rofi/         Rofi config
swaync/       SwayNC config
wlogout/      Logout menu
wail/         color templates
scripts/      wr-* helper scripts
install.sh    Installer
```

Each top-level directory except `tui/` is a Stow package laid out like `$HOME`, so `hypr/.config/hypr/hyprland.lua` ends up at `~/.config/hypr/hyprland.lua`. The files wraith generates (`colors.lua`, `cursor.lua`, `theme.css`, and the rest) live in `$HOME` beside those links, not in the repo, and shouldn't be edited by hand.

## License

Wraith is released under the [MIT License](LICENSE).
