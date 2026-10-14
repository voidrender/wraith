-- wraith: Animations (Fast preset)
-- Credit: https://github.com/mylinuxforwork/dotfiles

hl.config({ animations = { enabled = true } })

local function bezier(name, x0, y0, x1, y1)
    hl.curve(name, { type = "bezier", points = { { x0, y0 }, { x1, y1 } } })
end

bezier("linear",        0,    0,    1,    1)
bezier("md3_standard",  0.2,  0,    0,    1)
bezier("md3_decel",     0.05, 0.7,  0.1,  1)
bezier("md3_accel",     0.3,  0,    0.8,  0.15)
bezier("overshot",      0.05, 0.9,  0.1,  1.1)
bezier("crazyshot",     0.1,  1.5,  0.76, 0.92)
bezier("hyprnostretch", 0.05, 0.9,  0.1,  1.0)
bezier("fluent_decel",  0.1,  1,    0,    1)
bezier("easeInOutCirc", 0.85, 0,    0.15, 1)
bezier("easeOutCirc",   0,    0.55, 0.45, 1)
bezier("easeOutExpo",   0.16, 1,    0.3,  1)

hl.animation({ leaf = "windows",          enabled = true, speed = 3,   bezier = "md3_decel",   style = "popin 60%" })
hl.animation({ leaf = "border",           enabled = true, speed = 10,  bezier = "default" })
hl.animation({ leaf = "fade",             enabled = true, speed = 2.5, bezier = "md3_decel" })
hl.animation({ leaf = "workspaces",       enabled = true, speed = 3.5, bezier = "easeOutExpo", style = "slide" })
hl.animation({ leaf = "specialWorkspace", enabled = true, speed = 3,   bezier = "md3_decel",   style = "slidevert" })
