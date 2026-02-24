#!/usr/bin/env bash
# wraith — Brightness control helper (brightnessctl + notify-send)

STEP=5

get_brightness() {
    brightnessctl -m | awk -F, '{print substr($4, 0, length($4)-1)}'
}

send_notification() {
    local bright=$(get_brightness)
    notify-send -h string:x-canonical-private-synchronous:brightness \
        -h int:value:"$bright" -i "display-brightness" "Brightness: ${bright}%"
}

case "${1:-}" in
    up)
        brightnessctl set "${STEP}%+"
        send_notification
        ;;
    down)
        brightnessctl set "${STEP}%-"
        send_notification
        ;;
    *)
        echo "Usage: wr-brightness.sh [up|down]"
        exit 1
        ;;
esac
