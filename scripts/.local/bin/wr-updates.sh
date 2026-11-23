#!/usr/bin/env bash
# wraith — System update checker for waybar (pacman + AUR)

official=0
aur=0

# Official repo updates (pacman-contrib)
if command -v checkupdates &>/dev/null; then
    official_list=$(checkupdates 2>/dev/null)
    if [[ -n "$official_list" ]]; then
        official=$(echo "$official_list" | wc -l)
    fi
fi

# AUR updates
if command -v yay &>/dev/null; then
    aur_list=$(yay -Qua 2>/dev/null)
    if [[ -n "$aur_list" ]]; then
        aur=$(echo "$aur_list" | wc -l)
    fi
fi

total=$((official + aur))

# Cache the count so the swaync update button can light up without
# re-querying the mirrors every time the panel opens
cache_dir="${XDG_CACHE_HOME:-$HOME/.cache}/wraith"
mkdir -p "$cache_dir"
echo "$total" > "$cache_dir/updates"

if (( total > 0 )); then
    tooltip="System Updates\n${official} Official\n${aur} AUR"
    class="available"
else
    tooltip="System up to date"
    class="uptodate"
fi

# Empty text hides the waybar pill when there's nothing to update
text=""
(( total > 0 )) && text="$total"

printf '{"text": "%s", "tooltip": "%s", "class": "%s"}\n' "$text" "$tooltip" "$class"
