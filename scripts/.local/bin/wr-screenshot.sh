#!/usr/bin/env bash
# wraith — Screenshot helper (grim + slurp)

SAVE_DIR="${XDG_PICTURES_DIR:-$HOME/Pictures}/screenshots"
mkdir -p "$SAVE_DIR"
FILENAME="$SAVE_DIR/screenshot_$(date +%Y%m%d_%H%M%S).png"

case "${1:-area}" in
    area)
        grim -g "$(slurp)" "$FILENAME"
        ;;
    monitor)
        grim -o "$(hyprctl monitors -j | jq -r '.[] | select(.focused) | .name')" "$FILENAME"
        ;;
    all)
        grim "$FILENAME"
        ;;
    *)
        echo "Usage: wr-screenshot.sh [area|monitor|all]"
        exit 1
        ;;
esac

if [[ -f "$FILENAME" ]]; then
    wl-copy < "$FILENAME"
    notify-send -i "$FILENAME" "Screenshot saved" "$FILENAME"
fi
