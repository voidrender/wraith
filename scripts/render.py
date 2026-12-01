"""Render pywal vs wail contact sheets and a markdown summary from results.json.

Usage: python3 -I render.py <out_dir>
"""
import json
import statistics
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

out = Path(sys.argv[1])
rows_dir = out / "rows"
rows_dir.mkdir(exist_ok=True)
sheets = out / "sheets"
sheets.mkdir(exist_ok=True)
results = json.loads((out / "results.json").read_text())

FONT = "/usr/share/fonts/TTF/JetBrainsMonoNerdFont-Regular.ttf"
BOLD = "/usr/share/fonts/TTF/JetBrainsMonoNerdFont-Bold.ttf"
W, H = 1500, 236
PYWAL_FAIL = "ImageMagick couldn't generate a suitable palette"
NAMES = ["blk", "red", "grn", "yel", "blu", "mag", "cyn", "wht"]


def esc(s):
    return s.replace("\\", "\\\\").replace("'", "\\'")


def text(x, y, s, color, size=16, font=FONT):
    return f"font '{font}' font-size {size} fill '{color}' text {x},{y} '{esc(s)}'\n"


def panel(y, label, pal, st):
    x0 = 390
    mvg = ""
    if "error" in pal:
        mvg += text(x0, y + 18, label, "#ffffff", 17, BOLD)
        mvg += text(x0 + 170, y + 18, "FAILED: " + PYWAL_FAIL, "#ff6b6b", 16, BOLD)
        mvg += "fill '#2a2a2a' rectangle %d,%d %d,%d\n" % (x0, y + 28, W - 10, y + 104)
        mvg += text(x0 + 20, y + 72, "no palette: wraith stops before deploying templates", "#ff6b6b", 16)
        return mvg
    ok = 6 - st["accents_below_4_5"]
    color = "#7ee787" if ok == 6 else ("#f2cc60" if ok >= 4 else "#ff6b6b")
    mvg += text(x0, y + 18, label, "#ffffff", 17, BOLD)
    summary = (f"accents >= 4.5:1: {ok}/6   min {st['accent_min']:.1f}:1   "
               f"brights min {st['bright_min']:.1f}:1   fg {st['fg']:.1f}:1")
    if st["bright_copies_normal"]:
        summary += "   color9-14 = color1-6"
    mvg += text(x0 + 170, y + 18, summary, color, 15)
    c = pal["colors"]
    for i in range(16):
        sx = x0 + (i % 8) * 34
        sy = y + 28 + (i // 8) * 38
        mvg += "stroke '#555555' stroke-width 1 fill '%s' rectangle %d,%d %d,%d\nstroke none\n" % (
            c[f"color{i}"], sx, sy, sx + 30, sy + 34)
    bg, fg = pal["special"]["background"], pal["special"]["foreground"]
    bx = x0 + 290
    mvg += "fill '%s' rectangle %d,%d %d,%d\n" % (bg, bx, y + 28, W - 10, y + 104)
    line1 = [("$ fg", fg)] + [(NAMES[i], c[f"color{i}"]) for i in range(1, 7)] + [("dim8", c["color8"])]
    line2 = [("  bright", c["color15"])] + [(NAMES[i], c[f"color{i + 8}"]) for i in range(1, 7)] + [("wht7", c["color7"])]
    for row, items in ((0, line1), (1, line2)):
        tx = bx + 14
        for word, col in items:
            mvg += text(tx, y + 58 + row * 34, word, col, 22, BOLD)
            tx += 22 * 0.6 * (len(word) + 1) + 6
    return mvg


def render_row(r):
    name = f"{r['mode']}-{Path(r['name']).stem}.png"
    dest = rows_dir / name
    mvg = text(10, 228, r["name"][:44], "#cccccc", 14)
    mvg += panel(4, "pywal (main)", r["pywal"], r["pywal_stats"])
    mvg += panel(120, "wail (branch)", r["wail"], r["wail_stats"])
    mvgf = rows_dir / (name + ".mvg")
    mvgf.write_text(mvg)
    subprocess.run([
        "magick", "-size", f"{W}x{H}", "xc:#161616",
        "(", r["image"] + "[0]", "-resize", "360x203^", "-gravity", "center",
        "-extent", "360x203", ")", "-gravity", "northwest", "-geometry", "+10+8",
        "-composite", "+gravity", "-draw", f"@{mvgf}", str(dest)], check=True)
    mvgf.unlink()
    return dest


def sheet(name, rows, title):
    hdr = rows_dir / f"hdr-{name}.png"
    subprocess.run(["magick", "-size", f"{W}x44", "xc:#0d0d0d", "-font", BOLD,
                    "-pointsize", "22", "-fill", "#ffffff", "-annotate", "+12+30",
                    title, str(hdr)], check=True)
    dest = sheets / f"{name}.jpg"
    subprocess.run(["magick", str(hdr), *map(str, rows), "-append", "-quality", "88",
                    str(dest)], check=True)
    return dest


with ThreadPoolExecutor(16) as ex:
    paths = list(ex.map(render_row, results))
by_key = {(r["mode"], r["name"]): p for r, p in zip(results, paths)}

made = []
for mode in ("dark", "light"):
    rs = [r for r in results if r["mode"] == mode]
    for i in range(0, len(rs), 13):
        chunk = rs[i:i + 13]
        n = i // 13 + 1
        made.append(sheet(f"{mode}-{n}", [by_key[(mode, r["name"])] for r in chunk],
                          f"{mode} mode, sheet {n}: pywal 3.3.0 (main) vs wail 10e00a9 (branch)"))


def badness(r):
    s = r["pywal_stats"]
    return (0, 0) if s is None else (1, s["accent_min"])


dark = [r for r in results if r["mode"] == "dark"]
worst = sorted(dark, key=badness)[:10]
made.append(sheet("highlights", [by_key[("dark", r["name"])] for r in worst],
                  "Highlights (dark): pywal failures, then lowest pywal accent contrast"))


def gray_accents(pal):
    """True when every accent is close to neutral (HSV saturation under 0.15)."""
    def sat(h):
        h = h.lstrip("#")
        rgb = [int(h[i:i + 2], 16) for i in (0, 2, 4)]
        return 0 if max(rgb) == 0 else (max(rgb) - min(rgb)) / max(rgb)
    return all(sat(pal["colors"][f"color{i}"]) < 0.15 for i in range(1, 7))


def summarize(mode):
    rs = [r for r in results if r["mode"] == mode]
    out = {}
    for tool in ("pywal", "wail"):
        st = [r[f"{tool}_stats"] for r in rs if r[f"{tool}_stats"]]
        secs = [r[tool]["seconds"] for r in rs]
        out[tool] = {
            "ok": len(st), "total": len(rs),
            "all6": sum(s["accents_below_4_5"] == 0 for s in st),
            "median_min": statistics.median(s["accent_min"] for s in st),
            "worst_min": min(s["accent_min"] for s in st),
            "below_total": sum(s["accents_below_4_5"] for s in st),
            "copies": sum(s["bright_copies_normal"] for s in st),
            "median_fg": statistics.median(s["fg"] for s in st),
            "median_s": statistics.median(secs),
            "gray": sum(gray_accents(r[tool]) for r in rs if r[f"{tool}_stats"]),
        }
    return out


lines = []
for mode in ("dark", "light"):
    s = summarize(mode)
    p, w = s["pywal"], s["wail"]
    lines += [
        f"### {mode.title()} mode ({p['total']} wallpapers)", "",
        "| | pywal 3.3.0 (main) | wail (branch) |", "|---|---|---|",
        f"| Palette generated | {p['ok']}/{p['total']} | {w['ok']}/{w['total']} |",
        f"| All six accents (`color1`-`color6`) at 4.5:1 or better | {p['all6']}/{p['ok']} | {w['all6']}/{w['ok']} |",
        f"| Accent slots under 4.5:1 | {p['below_total']} of {6 * p['ok']} | {w['below_total']} of {6 * w['ok']} |",
        f"| Median lowest accent contrast | {p['median_min']:.2f}:1 | {w['median_min']:.2f}:1 |",
        f"| Worst accent contrast | {p['worst_min']:.2f}:1 | {w['worst_min']:.2f}:1 |",
        f"| `color9`-`color14` identical to `color1`-`color6` | {p['copies']}/{p['ok']} | {w['copies']}/{w['ok']} |",
        f"| Every accent near-gray (HSV saturation under 0.15) | {p['gray']}/{p['ok']} | {w['gray']}/{w['ok']} |",
        f"| Median foreground contrast | {p['median_fg']:.1f}:1 | {w['median_fg']:.1f}:1 |",
        f"| Median wall time per run | {p['median_s'] * 1000:.0f} ms | {w['median_s'] * 1000:.0f} ms |",
        "",
    ]
failed = sorted({r["name"] for r in results if r["pywal_stats"] is None})
lines += ["pywal failed on: " + ", ".join(f"`{n}`" for n in failed), ""]
(out / "summary.md").write_text("\n".join(lines))
print("\n".join(lines))
print("\n".join(map(str, made)))
