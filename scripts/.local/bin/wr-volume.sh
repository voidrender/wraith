#!/usr/bin/env bash
# wraith — Volume control helper (wpctl + notify-send)

STEP=5

get_volume() {
    wpctl get-volume @DEFAULT_AUDIO_SINK@ | awk '{printf "%.0f", $2 * 100}'
}

get_mute() {
    wpctl get-volume @DEFAULT_AUDIO_SINK@ | grep -q MUTED && echo "yes" || echo "no"
}

send_notification() {
    local vol muted
    vol=$(get_volume)
    muted=$(get_mute)
    local icon="audio-volume-medium"

    if [[ "$muted" == "yes" ]]; then
        icon="audio-volume-muted"
        notify-send -h string:x-canonical-private-synchronous:volume \
            -h int:value:0 -i "$icon" "Volume: Muted"
    else
        if (( vol >= 70 )); then icon="audio-volume-high"
        elif (( vol >= 30 )); then icon="audio-volume-medium"
        else icon="audio-volume-low"; fi
        notify-send -h string:x-canonical-private-synchronous:volume \
            -h int:value:"$vol" -i "$icon" "Volume: ${vol}%"
    fi
}

case "${1:-}" in
    up)
        wpctl set-volume -l 1.0 @DEFAULT_AUDIO_SINK@ "${STEP}%+"
        send_notification
        ;;
    down)
        wpctl set-volume @DEFAULT_AUDIO_SINK@ "${STEP}%-"
        send_notification
        ;;
    mute)
        wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle
        send_notification
        ;;
    mic-mute)
        wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle
        mic_muted=$(wpctl get-volume @DEFAULT_AUDIO_SOURCE@ | grep -q MUTED && echo "Muted" || echo "Active")
        notify-send -h string:x-canonical-private-synchronous:mic \
            -i "microphone-sensitivity-muted" "Microphone: $mic_muted"
        ;;
    *)
        echo "Usage: wr-volume.sh [up|down|mute|mic-mute]"
        exit 1
        ;;
esac
