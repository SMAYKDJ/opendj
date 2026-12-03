"""Puts the plate and sprites together as the app will, for a given state,
and compares with the reference drawing.

Usage (from this folder, after build.py): compose.py STATE OUT.png
STATE: ref (the drawing's own state) or off (everything unlit, knobs moved)."""
import json, sys, math
import numpy as np
from PIL import Image

meta = json.load(open("meta.json"))
S = 2  # assets are 2x the logical size
state = sys.argv[1] if len(sys.argv) > 1 else "ref"
ASSETS = "../../crates/app/ui/panel"
plate = Image.open(f"{ASSETS}/plate.png").convert("RGBA")
canvas = plate.copy()


def put(name, angle=0.0, dy=0.0):
    """angle turns a knob sprite; dy slides a fader cap."""
    d = meta["sprites"][name]
    im = Image.open(f"{ASSETS}/{name}.png").convert("RGBA")
    if angle:
        # PIL rotates counter-clockwise; ours is clockwise from 12 o'clock,
        # about the knob's centre.
        c = ((d["cx"] - d["x"]) * S, (d["cy"] - d["y"]) * S)
        im = im.rotate(-angle, resample=Image.BICUBIC, center=c)
    canvas.alpha_composite(im, (round(d["x"] * S), round((d["y"] + dy) * S)))


ref_state = state == "ref"
for n in ["level_a", "level_b", "hi_a", "mid_a", "low_a", "hi_b", "mid_b", "low_b"]:
    put(f"ptr_{n}", 0 if ref_state else 100)
put("filter_a", -8.6 if ref_state else 120)
put("filter_b", -11.7 if ref_state else -90)
put("fx_knob", -80.5 if ref_state else meta["fx_slots"][9])
put("browser_cap", 0 if ref_state else 40)
fa = meta["sprites"]["fader_a"]
put("fader_a", dy=0 if ref_state else (fa["travel_top"] - fa["rest"]))
put("fader_b", dy=0 if ref_state else (fa["travel_bottom"] - fa["rest"]))
if ref_state:
    for n in ["kill_hi_a", "kill_mid_a", "kill_low_a", "kill_hi_b", "kill_mid_b", "kill_low_b", "on_a", "on_b", "cue_a", "cue_b", "meter_l", "meter_r"]:
        put(n)
else:
    put("clip_b")
    put("grid_lit")
canvas.convert("RGB").save(sys.argv[2])

if ref_state:
    ref = Image.open("ref.png").convert("RGB").resize(plate.size, Image.LANCZOS)
    a = np.asarray(ref).astype(float)
    b = np.asarray(canvas.convert("RGB")).astype(float)
    k = plate.size[0] / meta["ref_w"]
    mask = np.ones(a.shape[:2], bool)
    # what was changed on purpose: GRID, the Beat FX names, EQ / ISO
    for (x0, y0, x1, y1) in [(40, 30, 165, 86), (318, 102, 625, 246), (60, 330, 124, 740), (796, 330, 892, 740)]:
        mask[int(y0 * k):int(y1 * k), int(x0 * k):int(x1 * k)] = False
    err = np.abs(a - b).mean(2)
    mse = ((a - b) ** 2)[mask].mean()
    print("PSNR %.1f dB, mean abs %.2f, pixels off by >24: %.3f%%" % (10 * math.log10(255 ** 2 / mse), err[mask].mean(), (err[mask] > 24).mean() * 100))
    heat = np.clip(err * 4, 0, 255).astype(np.uint8)
    Image.fromarray(heat).save("/tmp/panel_diff.png")
