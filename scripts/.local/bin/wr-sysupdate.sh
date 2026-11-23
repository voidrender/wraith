#!/usr/bin/env bash
# wraith: Run a full system update (pacman + AUR) in a terminal window,
# then tell waybar to recount so the clock badge clears

ghostty --title='System Update' -e bash -c '
    yay -Syu
    pkill -RTMIN+8 waybar
    echo
    read -rp "Press Enter to close"
'
