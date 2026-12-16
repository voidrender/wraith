#!/usr/bin/env bash
set -euo pipefail

WRAITH_DIR="$(cd "$(dirname "$0")" && pwd -P)"
BACKUP_DIR="$HOME/.config/wraith-backup-$(date +%Y%m%d-%H%M%S)"

STOW_PACKAGES=(hypr waybar ghostty rofi swaync wlogout scripts wail)
# Packages earlier versions stowed. They are only unlinked now.
LEGACY_PACKAGES=(wallpapers wal)
BACKUP_DIRS=(.config/hypr .config/waybar .config/ghostty .config/rofi .config/swaync .config/wlogout .config/wail/templates)
# Back up every helper script this repo installs, so the list can't go stale.
for script in "$WRAITH_DIR"/scripts/.local/bin/wr-*.sh; do
    BACKUP_DIRS+=(".local/bin/$(basename "$script")")
done

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
NC='\033[0m'

info()  { echo -e "${GREEN}[wraith]${NC} $*"; }
warn()  { echo -e "${YELLOW}[wraith]${NC} $*"; }
error() { echo -e "${RED}[wraith]${NC} $*"; exit 1; }

DDCCI_CONF=/etc/modules-load.d/wraith-ddcci.conf
DDCCI_ATTACH_BIN=/usr/local/bin/wraith-ddcci-attach
DDCCI_ATTACH_UNIT=/etc/systemd/system/wraith-ddcci-attach.service
KEYRING_PAM_BEGIN="# wraith: gnome-keyring begin"
KEYRING_PAM_END="# wraith: gnome-keyring end"

usage() {
    cat <<'USAGE'
Usage: ./install.sh [options]

  --ddcci       Set up DDC/CI brightness control for external monitors
  --no-ddcci    Skip DDC/CI setup without asking
  --uninstall   Remove wraith's links, binary, and services
  -h, --help    Show this help

Without --ddcci or --no-ddcci, the installer asks. It skips the question
and keeps DDC/CI when an earlier run already set it up.
USAGE
}

DDCCI=""
UNINSTALL=false
while (($#)); do
    case "$1" in
        --ddcci)    DDCCI=yes ;;
        --no-ddcci) DDCCI=no ;;
        --uninstall) UNINSTALL=true ;;
        -h|--help)  usage; exit 0 ;;
        *)          usage >&2; error "Unknown option: $1" ;;
    esac
    shift
done

# --- Stow helpers ---
# Older installs let stow fold whole directories into one symlink, so
# ~/.local/bin or ~/Pictures could point into this repo and anything
# written there landed in the clone. Turn each folded link back into a
# real directory and move the files git doesn't track out into it.
unfold_links() {
    local pkg dir rel dst file
    local -a dirs
    for pkg in "${STOW_PACKAGES[@]}" "${LEGACY_PACKAGES[@]}"; do
        [[ -d "$WRAITH_DIR/$pkg" ]] || continue
        mapfile -d '' dirs < <(find "$WRAITH_DIR/$pkg" -mindepth 1 -type d -print0)
        for dir in "${dirs[@]}"; do
            [[ -d "$dir" ]] || continue
            rel="${dir#"$WRAITH_DIR/$pkg/"}"
            dst="$HOME/$rel"
            [[ -L "$dst" && "$(readlink -f "$dst")" == "$dir" ]] || continue
            # shellcheck disable=SC2088 # the message shows a literal ~
            git -C "$WRAITH_DIR" rev-parse --git-dir >/dev/null 2>&1 \
                || error "~/$rel links into $WRAITH_DIR, which is not a git checkout. Move your files out of it and remove the link."
            info "  Unfolding ~/$rel"
            rm "$dst"
            mkdir -p "$dst"
            while IFS= read -r -d '' file; do
                mkdir -p "$(dirname "$dst/$file")"
                mv -n "$dir/$file" "$dst/$file"
            done < <(git -C "$dir" ls-files --others -z)
            find "$dir" -depth -mindepth 1 -type d -empty -delete
        done
    done
    for pkg in "${LEGACY_PACKAGES[@]}"; do
        if [[ -d "$WRAITH_DIR/$pkg" ]]; then
            find "$WRAITH_DIR/$pkg" -depth -type d -empty -delete
        fi
    done
}

# Remove symlinks into the repo whose targets are gone, such as files a
# newer wraith deleted or moved.
prune_stale_links() {
    local pkg rel link
    # .config/wal and .config/wal/templates held the links of the old
    # pywal-era wal package, folded or not.
    local -a rels=(Pictures/wallpapers .config/wal .config/wal/templates)
    for pkg in "${STOW_PACKAGES[@]}"; do
        while IFS= read -r -d '' rel; do
            rels+=("${rel#"$WRAITH_DIR/$pkg/"}")
        done < <(find "$WRAITH_DIR/$pkg" -mindepth 1 -type d -print0)
    done
    for rel in "${rels[@]}"; do
        [[ -d "$HOME/$rel" && ! -L "$HOME/$rel" ]] || continue
        while IFS= read -r -d '' link; do
            if [[ "$(readlink -m "$link")" == "$WRAITH_DIR/"* ]]; then
                rm "$link"
                info "  Removed stale link ${link#"$HOME/"}"
            fi
        done < <(find "$HOME/$rel" -maxdepth 1 -xtype l -print0)
    done
}

# Stow won't replace files it doesn't own. They're in the backup, so
# delete whatever sits where a wraith file is about to be linked.
clear_conflicts() {
    local pkg file rel dst
    for pkg in "${STOW_PACKAGES[@]}"; do
        while IFS= read -r -d '' file; do
            rel="${file#"$WRAITH_DIR/$pkg/"}"
            dst="$HOME/$rel"
            [[ -L "$dst" && "$(readlink -f "$dst")" == "$file" ]] && continue
            if [[ -f "$dst" || -L "$dst" ]]; then
                rm -f "$dst"
                info "  Replaced ~/$rel"
            fi
        done < <(find "$WRAITH_DIR/$pkg" \( -type f -o -type l \) ! -name .gitignore -print0)
    done
}

# --- Uninstall ---
# Generated files that wraith writes next to the stowed configs.
GENERATED_FILES=(
    .config/hypr/colors.lua
    .config/hypr/cursor.lua
    .config/waybar/theme.css
    .config/ghostty/theme.ghostty
    .config/rofi/theme.rasi
    .config/swaync/theme.css
)

# --- Keyring helpers ---
# Print the PAM service of the login screen in use. Without a display
# manager, the TTY login goes through "login".
login_pam_service() {
    local unit
    if [[ -n "$(systemctl list-units --plain --no-legend 'ly@*.service' 'ly.service' 2>/dev/null)" ]]; then
        echo ly
        return
    fi
    for unit in greetd sddm gdm lightdm; do
        if systemctl is-enabled --quiet "$unit.service" 2>/dev/null; then
            case "$unit" in
                gdm) echo gdm-password ;;
                *)   echo "$unit" ;;
            esac
            return
        fi
    done
    echo login
}

# Remove the PAM lines install.sh added from every file under /etc/pam.d.
remove_keyring_pam() {
    local file
    for file in /etc/pam.d/*; do
        grep -qxF "$KEYRING_PAM_BEGIN" "$file" 2>/dev/null || continue
        info "Removing gnome-keyring unlock from $file..."
        sudo sed -i "/^$KEYRING_PAM_BEGIN\$/,/^$KEYRING_PAM_END\$/d" "$file"
    done
}

uninstall() {
    command -v stow >/dev/null 2>&1 || error "stow not found."

    if [[ -t 0 ]]; then
        read -rp "Remove wraith's config links, binary, and services? [y/N] " reply || reply=""
        [[ "$reply" == [yY]* ]] || { info "Nothing removed."; exit 0; }
    fi

    info "Removing config links..."
    unfold_links
    cd "$WRAITH_DIR"
    for pkg in "${STOW_PACKAGES[@]}" "${LEGACY_PACKAGES[@]}"; do
        [[ -d "$pkg" ]] || continue
        stow -D "$pkg" -t "$HOME" 2>/dev/null || true
    done
    prune_stale_links

    info "Removing the wraith binary and generated theme files..."
    rm -f "$HOME/.local/bin/wraith"
    for rel in "${GENERATED_FILES[@]}"; do
        rm -f "$HOME/$rel"
    done

    local unit_dir="$HOME/.config/systemd/user"
    if [[ -f "$unit_dir/wraith-random.timer" ]]; then
        info "Removing the random wallpaper timer..."
        systemctl --user disable --now wraith-random.timer 2>/dev/null || true
        rm -f "$unit_dir/wraith-random.timer" "$unit_dir/wraith-random.service"
        systemctl --user daemon-reload 2>/dev/null || true
    fi

    remove_keyring_pam

    if [[ -e "$DDCCI_ATTACH_UNIT" || -e "$DDCCI_ATTACH_BIN" || -e "$DDCCI_CONF" ]]; then
        info "Removing DDC/CI setup..."
        sudo systemctl disable --now wraith-ddcci-attach.service 2>/dev/null || true
        sudo rm -f "$DDCCI_ATTACH_UNIT" "$DDCCI_ATTACH_BIN" "$DDCCI_CONF"
        sudo systemctl daemon-reload
    fi

    echo ""
    info "wraith is uninstalled."
    info ""
    info "Left in place:"
    info "  ~/.config/hypr/user.lua, user-vars.lua, and user-hypridle.conf"
    info "  ~/.config/wraith/config.toml"
    info "  The gnome-keyring socket and your stored secrets"
    info "  GTK theme and cursor settings in ~/.config/gtk-3.0, ~/.config/gtk-4.0, and ~/.icons/default"
    info "  Installed packages and group membership"

    local -a backups=()
    local backup
    for backup in "$HOME"/.config/wraith-backup-*; do
        [[ -d "$backup" ]] && backups+=("$backup")
    done
    if (( ${#backups[@]} )); then
        info ""
        info "install.sh backed up your configs on each run. The oldest backup is:"
        info "  ${backups[0]}"
        info "Restore it with: cp -a '${backups[0]}/.' ~/"
    fi
}

if $UNINSTALL; then
    uninstall
    exit 0
fi

# --- Prerequisites ---
command -v pacman >/dev/null 2>&1 || error "pacman not found — wraith requires an Arch-based distro."

# DDC/CI adds a DKMS kernel module, a root systemd service, and video group
# membership. Only external monitors need it, so it's opt-in.
if [[ -z "$DDCCI" ]]; then
    if [[ -f "$DDCCI_ATTACH_UNIT" ]]; then
        DDCCI=yes
    elif [[ -t 0 ]]; then
        read -rp "Set up DDC/CI brightness control for external monitors? [y/N] " reply || reply=""
        [[ "$reply" == [yY]* ]] && DDCCI=yes || DDCCI=no
    else
        DDCCI=no
    fi
fi

PACMAN_DEPS=(
    # Build
    base-devel
    stow
    rustup
    # Runtime — themed apps
    waybar
    ghostty
    hyprlock
    hypridle
    rofi
    swaync
    # Runtime — audio
    pipewire
    wireplumber
    pipewire-pulse
    pavucontrol
    # Runtime — bluetooth
    blueman
    # Runtime — network
    network-manager-applet
    # Runtime — secret storage (Secret Service API for browsers, git, etc.)
    gnome-keyring
    seahorse
    # Runtime — portals (bridges gsettings to GTK apps on Wayland)
    xdg-desktop-portal-gtk
    # Runtime — file manager
    nautilus
    # Runtime — core tools
    pacman-contrib       # checkupdates
    # Runtime — script dependencies
    brightnessctl
    grim
    slurp
    wl-clipboard
    jq
    playerctl
    libnotify        # notify-send
    hyprpicker
    cliphist
    rofimoji
    # Icons
    papirus-icon-theme
    # Fonts
    noto-fonts
    noto-fonts-emoji
    ttf-firacode-nerd
    ttf-jetbrains-mono-nerd
    otf-font-awesome
    # Runtime — wallpaper daemon
    awww
)

AUR_DEPS=(
    wlogout
    bibata-cursor-theme-bin
)
if [[ "$DDCCI" == yes ]]; then
    AUR_DEPS+=(ddcci-driver-linux-dkms-git)
fi

info "Installing official repo dependencies..."
sudo pacman -S --needed --noconfirm "${PACMAN_DEPS[@]}"

# Detect an AUR helper
AUR_HELPER=""
for helper in paru yay; do
    if command -v "$helper" >/dev/null 2>&1; then
        AUR_HELPER="$helper"
        break
    fi
done

if [[ -n "$AUR_HELPER" ]]; then
    # ddcci-driver-linux-dkms stable (0.4.5) does not build on kernel >=6.19;
    # remove it so -git can be installed in its place.
    if [[ "$DDCCI" == yes ]] && pacman -Qq ddcci-driver-linux-dkms &>/dev/null; then
        info "Removing ddcci-driver-linux-dkms (incompatible with current kernel)..."
        sudo pacman -Rns --noconfirm ddcci-driver-linux-dkms || true
    fi
    info "Installing AUR dependencies via $AUR_HELPER..."
    "$AUR_HELPER" -S --needed --noconfirm "${AUR_DEPS[@]}"
else
    warn "No AUR helper (paru/yay) found. Install these manually:"
    warn "  ${AUR_DEPS[*]}"
fi

# rustup ships without a default toolchain — ensure stable is installed
if ! rustup toolchain list | grep -q '^stable'; then
    info "Installing stable Rust toolchain..."
    rustup default stable
fi

info "All dependencies installed."

# --- DDC/CI backlight (opt-in) ---
if [[ "$DDCCI" == yes ]]; then
    # ddcci-driver-linux-dkms creates /sys/class/backlight/ddcciN entries for
    # DDC-capable external monitors so brightnessctl and waybar's backlight
    # widget work.
    if [[ ! -f "$DDCCI_CONF" ]]; then
        info "Enabling i2c-dev + ddcci_backlight at boot..."
        sudo tee "$DDCCI_CONF" >/dev/null <<'EOF'
i2c-dev
ddcci_backlight
EOF
    fi

    # The AUR package's dkms post-install hook does not always build for the
    # running kernel, leaving the module in "added" state. Force a build.
    if dkms status 2>/dev/null | grep -q '^ddcci.*: added$'; then
        info "Building ddcci module for current kernel..."
        sudo dkms autoinstall
    fi

    # Load now so the first-boot user doesn't have to reboot before testing.
    sudo modprobe i2c-dev 2>/dev/null || true
    sudo modprobe ddcci_backlight 2>/dev/null || warn "ddcci_backlight failed to load — check 'dkms status' and 'dmesg'."

    # ddcci does not auto-bind to i2c buses — we must explicitly attach at
    # address 0x37 (standard DDC/CI slave address) on each bus with a monitor.
    # Binding does not persist across reboots, so install a oneshot service.
    info "Installing ddcci attach helper and systemd unit..."
    sudo tee "$DDCCI_ATTACH_BIN" >/dev/null <<'EOF'
#!/bin/sh
# Attach ddcci at 0x37 to every non-SMBus i2c bus and retry until a
# backlight device appears. At early boot the GPU/monitor often has not
# finished bringing up its DDC channel, so the ddcci driver's probe
# fails silently and the i2c-client is left without a driver. Delete +
# re-add on each retry so probe runs again.
attach() {
    for bus in /sys/bus/i2c/devices/i2c-*; do
        name=$(cat "$bus/name" 2>/dev/null) || continue
        case "$name" in
            SMBus*) continue ;;
        esac
        bus_num=$(basename "$bus" | sed 's/^i2c-//')
        if [ -e "/sys/bus/i2c/devices/$bus_num-0037" ]; then
            echo 0x37 > "$bus/delete_device" 2>/dev/null || true
        fi
        echo "ddcci 0x37" > "$bus/new_device" 2>/dev/null || true
    done
}

for attempt in 1 2 3 4 5 6 7 8 9 10; do
    attach
    sleep 2
    if ls /sys/class/backlight/ddcci* >/dev/null 2>&1; then
        exit 0
    fi
done
exit 0
EOF
    sudo chmod +x "$DDCCI_ATTACH_BIN"

    sudo tee "$DDCCI_ATTACH_UNIT" >/dev/null <<EOF
[Unit]
Description=Attach ddcci to i2c buses for DDC/CI monitor brightness
After=multi-user.target
Requires=systemd-modules-load.service

[Service]
Type=oneshot
ExecStart=$DDCCI_ATTACH_BIN
RemainAfterExit=yes

[Install]
WantedBy=multi-user.target
EOF

    sudo systemctl daemon-reload
    sudo systemctl enable --now wraith-ddcci-attach.service 2>&1 | grep -v "Created symlink" || true

    # brightnessctl's udev rule gates /sys/class/backlight writes on group=video.
    if ! id -nG "$USER" | tr ' ' '\n' | grep -qx video; then
        info "Adding $USER to video group (needed for brightness writes)..."
        sudo usermod -aG video "$USER"
        warn "Log out and back in for the video group change to take effect."
    fi
fi

# --- Keyring ---
# gnome-keyring stores secrets for apps that use libsecret. PAM unlocks it
# with the login password, so apps don't prompt for it after login. Most
# display managers already ship these lines; ly, greetd, and a TTY login
# may not. The "-" prefix makes PAM skip the line if the module is missing.
info "Setting up gnome-keyring..."
systemctl --user enable gnome-keyring-daemon.socket 2>&1 | grep -v "Created symlink" || true
pam_file="/etc/pam.d/$(login_pam_service)"
if [[ ! -f "$pam_file" ]]; then
    warn "$pam_file not found. Set up gnome-keyring's PAM unlock by hand."
elif grep -Eq '^[[:space:]]*[^#[:space:]].*pam_gnome_keyring' "$pam_file"; then
    info "  $pam_file already unlocks the keyring"
else
    info "  Adding gnome-keyring unlock to $pam_file"
    # Uninstall matches the markers as whole lines, so the block must not
    # join a last line that has no trailing newline.
    if [[ -s "$pam_file" && -n "$(tail -c1 "$pam_file")" ]]; then
        echo | sudo tee -a "$pam_file" >/dev/null
    fi
    sudo tee -a "$pam_file" >/dev/null <<EOF
$KEYRING_PAM_BEGIN
-auth      optional     pam_gnome_keyring.so
-session   optional     pam_gnome_keyring.so auto_start
$KEYRING_PAM_END
EOF
fi

# --- Unfold links from older installs ---
info "Checking for folded stow links..."
unfold_links

# --- Backup ---
info "Backing up existing configs to $BACKUP_DIR..."
mkdir -p "$BACKUP_DIR"

for rel in "${BACKUP_DIRS[@]}"; do
    src="$HOME/$rel"
    [[ -e "$src" ]] || continue
    dst="$BACKUP_DIR/$rel"
    mkdir -p "$(dirname "$dst")"
    cp -a "$src" "$dst"
    # Links from an earlier wraith install point into the repo and would
    # break once copied, so keep only the files that came from elsewhere.
    while IFS= read -r -d '' link; do
        if [[ "$(readlink -f "$HOME/${link#"$BACKUP_DIR/"}")" == "$WRAITH_DIR/"* ]]; then
            rm "$link"
        fi
    done < <(find "$dst" -type l -print0)
    if [[ -d "$dst" && ! -L "$dst" ]]; then
        find "$dst" -depth -type d -empty -delete
    fi
    if [[ -e "$dst" || -L "$dst" ]]; then
        info "  Backed up $rel"
    fi
done
find "$BACKUP_DIR" -depth -type d -empty -delete
if [[ ! -d "$BACKUP_DIR" ]]; then
    info "  Nothing to back up"
fi

# --- Unlink legacy packages and stale links ---
# Current packages are not unstowed. Stow leaves correct links in place, so
# the configs of running apps never disappear mid-install (Hyprland's
# autoreload would otherwise fall into safe mode). prune_stale_links removes
# links to files the repo no longer has.
info "Removing old stow links..."
cd "$WRAITH_DIR"
for pkg in "${LEGACY_PACKAGES[@]}"; do
    [[ -d "$pkg" ]] || continue
    stow -D "$pkg" -t "$HOME" 2>/dev/null || true
done
prune_stale_links
clear_conflicts

# --- Stow ---
# --no-folding links individual files, so the directories in $HOME stay
# real and files other programs write there stay out of the repo.
info "Stowing packages..."
for pkg in "${STOW_PACKAGES[@]}"; do
    stow -v --no-folding "$pkg" -t "$HOME"
    info "  Stowed $pkg"
done
mkdir -p "$HOME/Pictures/wallpapers"

# --- Seed generated files ---
# colors.lua is generated when a wallpaper is applied. Until then hyprland.lua
# falls back to its built-in colors, so there is nothing to seed.

# cursor.lua is regenerated whenever the cursor is changed from the TUI's
# Settings tab; seed the default so a fresh install gets a themed cursor.
if [[ ! -f "$HOME/.config/hypr/cursor.lua" ]]; then
    cat > "$HOME/.config/hypr/cursor.lua" <<'EOF'
-- Generated by wraith. Change the cursor from the TUI Settings tab.
hl.env("XCURSOR_THEME", "Bibata-Modern-Ice")
hl.env("XCURSOR_SIZE", "24")
EOF
    info "Created cursor.lua (Bibata-Modern-Ice @ 24px)"
fi

# --- Bootstrap user configs ---
# These files are NOT managed by stow. They hold user overrides that persist
# across wraith updates.
for f in user-vars.lua user.lua user-hypridle.conf; do
    if [[ ! -f "$HOME/.config/hypr/$f" ]]; then
        cp "$HOME/.config/hypr/examples/$f" "$HOME/.config/hypr/$f"
        info "Created ~/.config/hypr/$f"
    fi
done
info "Edit ~/.config/hypr/user-vars.lua for apps, user-hypridle.conf for idle timeouts, and user.lua for everything else"

# Hyprland now loads hyprland.lua, so the old hyprlang overrides are ignored.
for f in user-vars.conf user.conf; do
    if [[ -f "$HOME/.config/hypr/$f" ]]; then
        # shellcheck disable=SC2088 # the message shows a literal ~
        warn "~/.config/hypr/$f is no longer loaded. Port its contents to ${f%.conf}.lua"
    fi
done

# --- Icon theme ---
info "Setting Papirus icon theme..."
gsettings set org.gnome.desktop.interface icon-theme 'Papirus'

# --- Build TUI ---
info "Building wraith TUI..."
cd "$WRAITH_DIR/tui"
cargo build --release

# --- Install binary ---
info "Installing wraith binary..."
mkdir -p "$HOME/.local/bin"
cp -f "$WRAITH_DIR/tui/target/release/wraith" "$HOME/.local/bin/wraith"
chmod +x "$HOME/.local/bin/wraith"

# --- Default config ---
if [[ ! -f "$HOME/.config/wraith/config.toml" ]]; then
    info "Creating default config..."
    mkdir -p "$HOME/.config/wraith"
    cat > "$HOME/.config/wraith/config.toml" << 'TOML'
wallpaper_dir = "~/Pictures/wallpapers"
light_mode = false

[awww]
transition_type = "grow"
transition_duration = 3
transition_fps = 60
transition_pos = "center"
TOML
fi

# --- Done ---
echo ""
info "Installation complete!"
info ""

if ! echo "$PATH" | tr ':' '\n' | grep -qx "$HOME/.local/bin"; then
    warn "\$HOME/.local/bin is not in your PATH."
    warn "Add it to your shell profile:"
    # shellcheck disable=SC2016 # print the command for the user to run
    warn '  echo '\''export PATH="$HOME/.local/bin:$PATH"'\'' >> ~/.bashrc'
    warn "Then restart your shell or run: source ~/.bashrc"
    warn ""
fi

info "Next steps:"
info "  1. Edit ~/.config/hypr/user-vars.lua and user.lua to set your apps, monitors, etc."
info "  2. Add wallpapers to ~/Pictures/wallpapers/"
info "  3. Run: wraith --apply ~/Pictures/wallpapers/your-wallpaper.jpg"
info "  4. Or launch the TUI: wraith"
info ""
info "Backup of previous configs: $BACKUP_DIR"
