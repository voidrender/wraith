-- wraith: User overrides
-- This file is NOT managed by wraith and survives updates.
-- It is loaded AFTER all wraith modules, so settings here take priority.
-- The `wraith` table (wraith.mainMod, wraith.apps, wraith.colors) is available.

-- ── Monitors ──────────────────────────────────────────────────────────
-- See https://wiki.hypr.land/Configuring/Basics/Monitors/
-- hl.monitor({ output = "DP-1",     mode = "2560x1440@144", position = "0x0",    scale = 1 })
-- hl.monitor({ output = "HDMI-A-1", mode = "1920x1080@60",  position = "2560x0", scale = 1 })

-- ── Startup ───────────────────────────────────────────────────────────
-- hl.on("hyprland.start", function()
--     hl.exec_cmd("1password --silent")
--     hl.exec_cmd("discord --start-minimized")
-- end)

-- ── Keybindings ───────────────────────────────────────────────────────
-- New bindings are added alongside wraith defaults.
-- To replace a wraith default, unbind first (the key string must match exactly):
--   hl.unbind(wraith.mainMod .. " + T")
--   hl.bind(wraith.mainMod .. " + T", hl.dsp.exec_cmd("foot"))

-- ── Window Rules ──────────────────────────────────────────────────────
-- hl.window_rule({
--     name  = "my-app-float",
--     match = { class = "^(my-app)$" },
--     float = true,
-- })

-- ── Settings ──────────────────────────────────────────────────────────
-- hl.config({
--     general = { gaps_in = 8 },
--     input   = { kb_layout = "us" },
-- })
