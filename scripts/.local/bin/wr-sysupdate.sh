#!/usr/bin/env bash
# wraith: Run a full system update in a terminal window, then tell waybar
# to recount so the update badge clears. Uses paru or yay when one is
# installed so AUR packages update too, and plain pacman otherwise.

updater="sudo pacman -Syu"
for helper in paru yay; do
    if command -v "$helper" &>/dev/null; then
        updater="$helper -Syu"
        break
    fi
done

# The inner script expands $1 itself, so single quotes are intended.
# shellcheck disable=SC2016
ghostty --title='System Update' -e bash -c '
    $1
    pkill -RTMIN+8 waybar
    echo
    read -rp "Press Enter to close"
' _ "$updater"
