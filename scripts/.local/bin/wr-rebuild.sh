#!/usr/bin/env bash
# wraith — Rebuild the TUI and install it to ~/.local/bin (no deps, no stow)
set -euo pipefail

# This script lives at <repo>/scripts/.local/bin and is reached via a stow
# symlink, so resolve the real path before walking up to the repo root.
WRAITH_DIR="$(cd "$(dirname "$(readlink -f "$0")")/../../.." && pwd)"

GREEN='\033[0;32m'
RED='\033[0;31m'
NC='\033[0m'

info()  { echo -e "${GREEN}[wraith]${NC} $*"; }
error() { echo -e "${RED}[wraith]${NC} $*"; exit 1; }

[[ -f "$WRAITH_DIR/tui/Cargo.toml" ]] || error "wraith repo not found at $WRAITH_DIR"
command -v cargo >/dev/null 2>&1 || error "cargo not found. Run install.sh first."

info "Building wraith TUI..."
cargo build --release --manifest-path "$WRAITH_DIR/tui/Cargo.toml"

info "Installing wraith binary..."
mkdir -p "$HOME/.local/bin"
cp -f "$WRAITH_DIR/tui/target/release/wraith" "$HOME/.local/bin/wraith"
chmod +x "$HOME/.local/bin/wraith"

info "Installed $HOME/.local/bin/wraith"
