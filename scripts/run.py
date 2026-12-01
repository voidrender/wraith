"""Run pywal (main) and wail (branch) on every wallpaper and collect palettes.

Usage: python3 -I run.py <wallpaper_dir> <wail_bin> <out_dir>
"""
import json
import os
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

wall_dir, wail_bin, out = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])
out.mkdir(parents=True, exist_ok=True)
images = sorted(
    p for p in wall_dir.iterdir()
    if p.suffix.lower() in (".png", ".jpg", ".jpeg") and p.is_file()
)


def lum(hexcolor):
    h = hexcolor.lstrip("#")
    rgb = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    lin = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in rgb]
    return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]


def contrast(a, b):
    la, lb = sorted((lum(a), lum(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


def pywal(img, light):
    cache = out / "pywal-cache" / ("light" if light else "dark") / img.stem
    env = dict(os.environ, PYWAL_CACHE_DIR=str(cache))
    cmd = ["wal", "-i", str(img), "-n", "-q", "-e", "-s", "-t"] + (["-l"] if light else [])
    t = time.perf_counter()
    r = subprocess.run(cmd, env=env, capture_output=True, text=True)
    dt = time.perf_counter() - t
    if r.returncode != 0:
        return {"error": (r.stderr or r.stdout).strip()[-300:], "seconds": dt}
    return {**json.loads((cache / "colors.json").read_text()), "seconds": dt}


def wail(img, light):
    cmd = [wail_bin, "--json", "-i", str(img)] + (["-l"] if light else [])
    t = time.perf_counter()
    r = subprocess.run(cmd, capture_output=True, text=True)
    dt = time.perf_counter() - t
    if r.returncode != 0:
        return {"error": r.stderr.strip(), "seconds": dt}
    return {**json.loads(r.stdout), "seconds": dt}


def stats(pal):
    if "error" in pal:
        return None
    bg = pal["special"]["background"]
    c = pal["colors"]
    acc = [contrast(c[f"color{i}"], bg) for i in (1, 2, 3, 4, 5, 6)]
    bright = [contrast(c[f"color{i}"], bg) for i in (9, 10, 11, 12, 13, 14)]
    return {
        "accent_min": min(acc),
        "accents_below_4_5": sum(x < 4.5 for x in acc),
        "bright_min": min(bright),
        "fg": contrast(pal["special"]["foreground"], bg),
        "bright_copies_normal": all(
            c[f"color{i}"].lower() == c[f"color{i + 8}"].lower() for i in range(1, 7)
        ),
    }


def job(args):
    img, light = args
    p, w = pywal(img, light), wail(img, light)
    return {
        "image": str(img), "name": img.name, "mode": "light" if light else "dark",
        "pywal": p, "wail": w, "pywal_stats": stats(p), "wail_stats": stats(w),
    }


jobs = [(img, light) for light in (False, True) for img in images]
with ThreadPoolExecutor(max_workers=os.cpu_count()) as ex:
    results = list(ex.map(job, jobs))
(out / "results.json").write_text(json.dumps(results, indent=1))
print(f"{len(images)} images, {len(results)} runs -> {out / 'results.json'}")
