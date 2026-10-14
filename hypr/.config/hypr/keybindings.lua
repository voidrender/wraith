-- wraith: Keybindings

local mod  = wraith.mainMod
local apps = wraith.apps
local dsp  = hl.dsp

local function exec(cmd)
    return dsp.exec_cmd(cmd)
end

-- Floating windows move by pixel offset, tiled windows swap in a direction.
local function nudge(direction, x, y)
    return function()
        local win = hl.get_active_window()
        if not win then
            return
        end
        if win.floating then
            hl.dispatch(dsp.window.move({ x = x, y = y, relative = true }))
        else
            hl.dispatch(dsp.window.move({ direction = direction }))
        end
    end
end

local repeating = { repeating = true }
local locked    = { locked = true }
local lockedRep = { locked = true, repeating = true }
local mouse     = { mouse = true }

-- Window management
hl.bind(mod .. " + Q",      dsp.window.close())
hl.bind("ALT + F4",         dsp.window.close())
hl.bind(mod .. " + W",      dsp.window.float())
hl.bind(mod .. " + G",      dsp.group.toggle())
hl.bind(mod .. " + F",      dsp.window.fullscreen())
hl.bind(mod .. " + J",      dsp.layout("togglesplit"))

-- Group navigation
hl.bind(mod .. " + CTRL + H", dsp.group.prev())
hl.bind(mod .. " + CTRL + L", dsp.group.next())

-- Focus
hl.bind(mod .. " + Left",  dsp.focus({ direction = "left" }))
hl.bind(mod .. " + Right", dsp.focus({ direction = "right" }))
hl.bind(mod .. " + Up",    dsp.focus({ direction = "up" }))
hl.bind(mod .. " + Down",  dsp.focus({ direction = "down" }))

-- Resize
hl.bind(mod .. " + SHIFT + Right", dsp.window.resize({ x = 30,  y = 0,   relative = true }), repeating)
hl.bind(mod .. " + SHIFT + Left",  dsp.window.resize({ x = -30, y = 0,   relative = true }), repeating)
hl.bind(mod .. " + SHIFT + Up",    dsp.window.resize({ x = 0,   y = -30, relative = true }), repeating)
hl.bind(mod .. " + SHIFT + Down",  dsp.window.resize({ x = 0,   y = 30,  relative = true }), repeating)

-- Move window in workspace
hl.bind(mod .. " + SHIFT + CTRL + Left",  nudge("left",  -30, 0),   repeating)
hl.bind(mod .. " + SHIFT + CTRL + Right", nudge("right", 30,  0),   repeating)
hl.bind(mod .. " + SHIFT + CTRL + Up",    nudge("up",    0,   -30), repeating)
hl.bind(mod .. " + SHIFT + CTRL + Down",  nudge("down",  0,   30),  repeating)

-- Mouse
hl.bind(mod .. " + mouse:272", dsp.window.drag(),   mouse)
hl.bind(mod .. " + mouse:273", dsp.window.resize(), mouse)
hl.bind(mod .. " + Z",         dsp.window.drag(),   mouse)
hl.bind(mod .. " + X",         dsp.window.resize(), mouse)

-- App launchers
hl.bind(mod .. " + T",         exec("warp-terminal"))
hl.bind(mod .. " + SHIFT + T", exec("kitty"))
hl.bind(mod .. " + E",      exec(apps.explorer))
hl.bind(mod .. " + C",      exec(apps.editor))
hl.bind(mod .. " + B",      exec(apps.browser))
hl.bind(mod .. " + Space",  exec("pkill -x rofi || rofi -show drun"))
hl.bind(mod .. " + Tab",    exec("pkill -x rofi || rofi -show window"))
hl.bind(mod .. " + V",      exec("pkill -x rofi || cliphist list | rofi -dmenu -theme clipboard | cliphist decode | wl-copy"))
hl.bind(mod .. " + period", exec("pkill -x rofi || ~/.local/bin/wr-emoji.sh"))

-- Wraith
hl.bind(mod .. " + R",           exec("kitty --class wraith -e ~/.local/bin/wraith"))
hl.bind(mod .. " + ALT + Right", exec("~/.local/bin/wraith --next-wallpaper"))
hl.bind(mod .. " + ALT + Left",  exec("~/.local/bin/wraith --prev-wallpaper"))

-- Lock & logout
hl.bind(mod .. " + L",         exec("hyprlock"))
hl.bind("CTRL + ALT + Delete", exec("wlogout"))

-- Screenshots
hl.bind(mod .. " + P",         exec("~/.local/bin/wr-screenshot.sh area"))
hl.bind(mod .. " + ALT + P",   exec("~/.local/bin/wr-screenshot.sh monitor"))
hl.bind("Print",               exec("~/.local/bin/wr-screenshot.sh all"))
hl.bind(mod .. " + SHIFT + P", exec("hyprpicker -an"))

-- Hardware controls
hl.bind("XF86AudioRaiseVolume",  exec("~/.local/bin/wr-volume.sh up"),         lockedRep)
hl.bind("XF86AudioLowerVolume",  exec("~/.local/bin/wr-volume.sh down"),       lockedRep)
hl.bind("XF86AudioMute",         exec("~/.local/bin/wr-volume.sh mute"),       locked)
hl.bind("XF86AudioMicMute",      exec("~/.local/bin/wr-volume.sh mic-mute"),   locked)
hl.bind("XF86MonBrightnessUp",   exec("~/.local/bin/wr-brightness.sh up"),     lockedRep)
hl.bind("XF86MonBrightnessDown", exec("~/.local/bin/wr-brightness.sh down"),   lockedRep)

-- Media
hl.bind("XF86AudioPlay",  exec("playerctl play-pause"), locked)
hl.bind("XF86AudioPause", exec("playerctl play-pause"), locked)
hl.bind("XF86AudioNext",  exec("playerctl next"),       locked)
hl.bind("XF86AudioPrev",  exec("playerctl previous"),   locked)

-- Workspaces: switch, move (follow), move silently
for i = 1, 10 do
    local key = tostring(i % 10)
    hl.bind(mod .. " + " .. key,           dsp.focus({ workspace = i }))
    hl.bind(mod .. " + SHIFT + " .. key,   dsp.window.move({ workspace = i }))
    hl.bind(mod .. " + ALT + " .. key,     dsp.window.move({ workspace = i, follow = false }))
end

-- Relative workspace navigation
hl.bind(mod .. " + CTRL + Right",       dsp.focus({ workspace = "r+1" }))
hl.bind(mod .. " + CTRL + Left",        dsp.focus({ workspace = "r-1" }))
hl.bind(mod .. " + CTRL + Down",        dsp.focus({ workspace = "empty" }))
hl.bind(mod .. " + CTRL + ALT + Right", dsp.window.move({ workspace = "r+1" }))
hl.bind(mod .. " + CTRL + ALT + Left",  dsp.window.move({ workspace = "r-1" }))

-- Scroll through workspaces
hl.bind(mod .. " + mouse_down", dsp.focus({ workspace = "e+1" }))
hl.bind(mod .. " + mouse_up",   dsp.focus({ workspace = "e-1" }))

-- Scratchpad
hl.bind(mod .. " + SHIFT + S", dsp.window.move({ workspace = "special:scratchpad" }))
hl.bind(mod .. " + ALT + S",   dsp.window.move({ workspace = "special:scratchpad", follow = false }))
hl.bind(mod .. " + S",         dsp.workspace.toggle_special("scratchpad"))
