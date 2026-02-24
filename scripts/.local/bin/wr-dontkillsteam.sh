#!/usr/bin/env bash
# wraith — Close focused window, but minimize Steam instead of killing it

if hyprctl activewindow -j | jq -r '.class' | grep -qi steam; then
    xdg-open steam://close/friends
    xdg-open steam://close/settings
    hyprctl dispatch movetoworkspacesilent special
else
    hyprctl dispatch killactive
fi
