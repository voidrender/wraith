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
    stow
    python-pywal
    rustup
    # Runtime — themed apps
    waybar
    kitty
    # Runtime — script dependencies
    brightnessctl
    grim
    slurp
    wl-clipboard
    jq
    playerctl
    libnotify        # notify-send
)

AUR_DEPS=(
    swww
    rofi-wayland
    swaync
    wlogout
    hyprpicker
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

# --- Remove existing (stow needs clean targets) ---
info "Removing existing config directories for stow..."
for rel in .config/hypr .config/waybar .config/kitty .config/rofi .config/swaync .config/wlogout .config/wal/templates; do
    target="$HOME/$rel"
    if [[ -d "$target" ]]; then
        rm -rf "$target"
        info "  Removed $target"
    fi
done

# Remove individual script files that stow will manage
for script in wr-screenshot.sh wr-volume.sh wr-brightness.sh wr-dontkillsteam.sh; do
    target="$HOME/.local/bin/$script"
    if [[ -f "$target" ]]; then
        rm -f "$target"
    fi
done

# --- Stow ---
info "Stowing packages..."
cd "$WRAITH_DIR"
for pkg in "${STOW_PACKAGES[@]}"; do
    stow -v "$pkg" -t "$HOME"
    info "  Stowed $pkg"
done

# --- Seed generated files ---
# colors.conf is generated when a wallpaper is applied; create a stub so
# hyprland.conf's source directive doesn't error on first boot.
if [[ ! -f "$HOME/.config/hypr/colors.conf" ]]; then
    cat > "$HOME/.config/hypr/colors.conf" << 'CONF'
$background = rgb(1e1e2e)
$foreground = rgb(cdd6f4)
$cursor = rgb(f5e0dc)
$color0 = rgb(45475a)
$color1 = rgb(f38ba8)
$color2 = rgb(a6e3a1)
$color3 = rgb(f9e2af)
$color4 = rgb(89b4fa)
$color5 = rgb(f5c2e7)
$color6 = rgb(94e2d5)
$color7 = rgb(bac2de)
$color8 = rgb(585b70)
$color9 = rgb(f38ba8)
$color10 = rgb(a6e3a1)
$color11 = rgb(f9e2af)
$color12 = rgb(89b4fa)
$color13 = rgb(f5c2e7)
$color14 = rgb(94e2d5)
$color15 = rgb(a6adc8)
CONF
    info "Created fallback colors.conf"
fi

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

[swww]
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
info "  1. Add wallpapers to ~/Pictures/wallpapers/"
info "  2. Run: wraith --apply ~/Pictures/wallpapers/your-wallpaper.jpg"
info "  3. Or launch the TUI: wraith"
info ""
info "Backup of previous configs: $BACKUP_DIR"
