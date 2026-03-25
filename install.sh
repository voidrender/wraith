#!/usr/bin/env bash
set -euo pipefail

WRAITH_DIR="$(cd "$(dirname "$0")" && pwd)"
BACKUP_DIR="$HOME/.config/wraith-backup-$(date +%Y%m%d-%H%M%S)"

STOW_PACKAGES=(hypr waybar kitty rofi swaync wlogout scripts wal wallpapers)
BACKUP_DIRS=(.config/hypr .config/waybar .config/kitty .config/rofi .config/swaync .config/wlogout .local/bin/wr-screenshot.sh .local/bin/wr-volume.sh .local/bin/wr-brightness.sh .local/bin/wr-dontkillsteam.sh .config/wal/templates)

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
NC='\033[0m'

info()  { echo -e "${GREEN}[wraith]${NC} $*"; }
warn()  { echo -e "${YELLOW}[wraith]${NC} $*"; }
error() { echo -e "${RED}[wraith]${NC} $*"; exit 1; }

# --- Prerequisites ---
command -v pacman >/dev/null 2>&1 || error "pacman not found — wraith requires an Arch-based distro."

PACMAN_DEPS=(
    # Build
    base-devel
    stow
    python-pywal
    rustup
    # Runtime — themed apps
    waybar
    kitty
    hyprlock
    # Runtime — audio
    pipewire
    wireplumber
    pipewire-pulse
    pavucontrol
    # Runtime — bluetooth
    blueman
    # Runtime — network
    network-manager-applet
    # Runtime — portals (bridges gsettings to GTK apps on Wayland)
    xdg-desktop-portal-gtk
    # Runtime — file manager
    nautilus
    # Runtime — core tools
    less
    fastfetch
    pacman-contrib       # checkupdates
    # Runtime — script dependencies
    brightnessctl
    grim
    slurp
    wl-clipboard
    jq
    playerctl
    libnotify        # notify-send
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
    rofi-wayland
    swaync
    wlogout
    hyprpicker
    cliphist
    rofimoji
)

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

# --- Backup ---
info "Backing up existing configs to $BACKUP_DIR..."
mkdir -p "$BACKUP_DIR"

for rel in "${BACKUP_DIRS[@]}"; do
    src="$HOME/$rel"
    if [[ -e "$src" ]]; then
        dst="$BACKUP_DIR/$rel"
        mkdir -p "$(dirname "$dst")"
        cp -a "$src" "$dst"
        info "  Backed up $rel"
    fi
done

# --- Unstow previous install (safe symlink removal) ---
info "Removing previous stow links..."
cd "$WRAITH_DIR"
for pkg in "${STOW_PACKAGES[@]}"; do
    stow -D "$pkg" -t "$HOME" 2>/dev/null || true
done

# Remove non-stow managed conflicts (preserve user config directories)
for rel in .config/hypr .config/waybar .config/kitty .config/rofi .config/swaync .config/wlogout .config/wal/templates; do
    target="$HOME/$rel"
    # Only remove real directories, never follow symlinks into the repo
    if [[ -d "$target" && ! -L "$target" ]]; then
        # Preserve user config files before removing
        tmp_dir="$(mktemp -d)"
        for uf in user.conf user-vars.conf; do
            [[ -f "$target/$uf" ]] && cp -a "$target/$uf" "$tmp_dir/$uf"
        done
        rm -rf "$target"
        if ls "$tmp_dir"/*.conf &>/dev/null; then
            mkdir -p "$target"
            mv "$tmp_dir"/*.conf "$target/"
            info "  Removed $target (preserved user configs)"
        else
            info "  Removed $target"
        fi
        rm -rf "$tmp_dir"
    fi
done

# --- Stow ---
info "Stowing packages..."
for pkg in "${STOW_PACKAGES[@]}"; do
    stow -v "$pkg" -t "$HOME"
    info "  Stowed $pkg"
done

# --- Seed generated files ---
# colors.conf is generated when a wallpaper is applied; create a stub so
# hyprland.conf's source directive doesn't error on first boot.
if [[ ! -f "$HOME/.config/hypr/colors.conf" ]]; then
    touch "$HOME/.config/hypr/colors.conf"
    info "Created empty colors.conf (fallback colors are in hyprland.conf)"
fi

# --- Bootstrap user configs ---
# These files are NOT managed by stow — they hold user overrides
# that persist across wraith updates.
for f in user-vars.conf user.conf; do
    if [[ ! -f "$HOME/.config/hypr/$f" ]]; then
        cp "$HOME/.config/hypr/examples/$f" "$HOME/.config/hypr/$f"
        info "Created ~/.config/hypr/$f"
    fi
done
info "Edit ~/.config/hypr/user-vars.conf for apps, ~/.config/hypr/user.conf for everything else"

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
    warn '  echo '\''export PATH="$HOME/.local/bin:$PATH"'\'' >> ~/.bashrc'
    warn "Then restart your shell or run: source ~/.bashrc"
    warn ""
fi

info "Next steps:"
info "  1. Edit files in ~/.config/hypr/user/ to set your apps, monitors, etc."
info "  2. Add wallpapers to ~/Pictures/wallpapers/"
info "  3. Run: wraith --apply ~/Pictures/wallpapers/your-wallpaper.jpg"
info "  4. Or launch the TUI: wraith"
info ""
info "Backup of previous configs: $BACKUP_DIR"
