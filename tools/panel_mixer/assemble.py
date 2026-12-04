"""Assembles the PanelMixer from the components zip (one piece per part),
placed on the reference print's grid, and writes:
  OUT/plate.png       every static piece on openDJ's panel colour (2x, 600 px wide)
  OUT/<part>.png      each moving or lighting piece, scaled to its final size
  meta.json           where each sits (panel logical px), for gen_slint.py
"""
import json, math, os, sys
import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
COMPS = os.environ.get("COMPS", os.path.join(HERE, "pieces"))
OUT = sys.argv[1] if len(sys.argv) > 1 else "out"
os.makedirs(OUT, exist_ok=True)
P = json.load(open(os.path.join(HERE, "pieces.json")))
placed = json.load(open(os.path.join(HERE, "placed.json")))
REF_W, REF_H = 882, 1332
W_APP = 600                      # 2x the panel's 300 px
K = W_APP / REF_W                # print px -> plate px
H_APP = round(REF_H * K)
PANEL = (0x1a, 0x1a, 0x1c)       # Theme.panel


def piece(name):
    im = Image.open(os.path.join(COMPS, P[name]["file"])).convert("RGBA")
    if name.startswith("Escala EQ LOW"):
        # the EQ / ISO bracket's end tick sits in this piece's left edge: off
        a = np.asarray(im).copy()
        a[:, :8, 3] = 0
        im = Image.fromarray(a, "RGBA")
    x0, y0, x1, y1 = P[name]["bbox"]
    return im.crop((x0, y0, x1, y1))


def scaled(im, w, h):
    """Premultiplied Lanczos resize, so transparent edges don't darken."""
    a = np.asarray(im).astype(np.float32)
    a[..., :3] *= a[..., 3:4] / 255
    ch = [np.asarray(Image.fromarray(np.clip(a[..., c], 0, 255).astype(np.uint8), "L").resize((w, h), Image.LANCZOS)).astype(np.float32) for c in range(4)]
    b = np.dstack(ch)
    al = np.maximum(b[..., 3:4], 1e-3)
    b[..., :3] = np.where(b[..., 3:4] > 0.5, b[..., :3] * 255 / al, 0)
    return Image.fromarray(np.clip(b, 0, 255).astype(np.uint8), "RGBA")


def place(name, x, y, w, h, rotate=0.0):
    """A piece at (x, y) size (w, h) in print px -> (image, plate px x, y),
    on a whole-pixel box of the plate (sub-pixel offset resampled in)."""
    px, py = x * K, y * K
    pw, ph = w * K, h * K
    bx, by = math.floor(px), math.floor(py)
    bw, bh = math.ceil(px + pw) - bx, math.ceil(py + ph) - by
    src = piece(name)
    if rotate:
        src = src.rotate(rotate, resample=Image.BICUBIC, expand=False)
    # resample into the box with the sub-pixel offset: render 4x then reduce
    S = 4
    big = scaled(src, max(1, round(pw * S)), max(1, round(ph * S)))
    canvas = Image.new("RGBA", (bw * S, bh * S), (0, 0, 0, 0))
    canvas.alpha_composite(big, (round((px - bx) * S), round((py - by) * S)))
    return scaled(canvas, bw, bh), bx, by


plate = Image.new("RGBA", (W_APP, H_APP), PANEL + (255,))
meta = {"sprites": {}, "k": K}


def static(e):
    w, h = e["bbox_w"] * e["s"], e["bbox_h"] * e["s"]
    im, bx, by = place(e["piece"], e["x"], e["y"], w, h)
    plate.alpha_composite(im, (bx, by))


def sprite(key, e, extra=None):
    w, h = e["bbox_w"] * e["s"], e["bbox_h"] * e["s"]
    im, bx, by = place(e["piece"], e["x"], e["y"], w, h)
    im.save(f"{OUT}/{key}.png", optimize=True)
    d = {"x": bx / 2, "y": by / 2, "w": im.width / 2, "h": im.height / 2,
         "cx": (e["x"] + w / 2) * K / 2, "cy": (e["y"] + h / 2) * K / 2}
    if extra:
        d.update(extra)
    meta["sprites"][key] = d


for e in placed:
    x0, y0, x1, y1 = P[e["piece"]]["bbox"]
    e["bbox_w"], e["bbox_h"] = x1 - x0, y1 - y0

# Static pieces first (in the layout's order: panels, then print).
for e in placed:
    if e["role"] == "static":
        static(e)

# Beat FX ticks: each piece at its slot, by the sheet's order round the
# dial (01 REVERB … 07 HELIX, 08 PING PONG, 09 ECHO, 10 DELAY; SPIRAL has
# none in the zip).
FXC = (452, 194)
SLOTS = [-120.3, -97.5, -76.2, -54.9, -33.4, -11.2, 9.1, 28.3, 51.4, 74.0, 98.2]
TICK_SLOT = {1: 4, 2: 5, 3: 6, 4: 7, 5: 8, 6: 9, 7: 10, 8: 2, 9: 1, 10: 0}
ticks = {t["piece"]: t for t in json.load(open(os.path.join(HERE, "fxticks.json")))}
for i, slot in TICK_SLOT.items():
    name = f"Divisão seletor FX {i:02d}"
    s = 12 / ticks[name]["len"]
    x0, y0, x1, y1 = P[name]["bbox"]
    w, h = (x1 - x0) * s, (y1 - y0) * s
    a = math.radians(SLOTS[slot])
    cx, cy = FXC[0] + 46 * math.sin(a), FXC[1] - 46 * math.cos(a)
    im, bx, by = place(name, cx - w / 2, cy - h / 2, w, h)
    plate.alpha_composite(im, (bx, by))

# Moving and lighting pieces.
roles = {}
for e in placed:
    if e["role"] == "static":
        continue
    n = e["piece"]
    key = (n.replace("Potenciômetro ", "knob_").replace("Botão CUE sem legenda", "cuebtn").replace("Serigrafia CUE", "cuetext")
            .replace("Puxador do fader", "cap").replace("LED CLIP", "clip").replace("Seletor de efeitos", "fx_knob")
            .replace("Seletor BROWSE metálico", "browser").replace("Canal ", "letter_").replace("LED ", "vu_")
            .replace(" • ", "_").replace(" ", "_").lower())
    sprite(key, e)

meta["plate"] = {"w": W_APP / 2, "h": H_APP / 2}
meta["fx_slots"] = SLOTS
meta["fader"] = {"top": 1050 * K / 2, "bottom": 1283 * K / 2, "rest": 1166 * K / 2}
plate.convert("RGB").save(f"{OUT}/plate.png", optimize=True)
json.dump(meta, open(os.path.join(HERE, "meta.json"), "w"), indent=1, ensure_ascii=False)
print("plate", plate.size, "sprites", len(meta["sprites"]))
