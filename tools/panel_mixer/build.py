"""Builds the PanelMixer artwork from the reference print (ref.png, 882x1332).

Splits it into a static plate (the panel surface, print and every control in
its resting or "off" state) and sprites for the parts that move or light up:
knob pointers and caps that rotate, fader caps that slide, lights that turn
on. The faceplate takes openDJ's panel colour; EQ / ISO is taken off both
channels; LOAD A and LOAD B are added over the arrow keys in the print's
lettering. Every other label is the print's own.

Everything is cut at the drawing's size, then scaled by K for the app
(the mixer is 300 px wide; assets at 2x = 600 px).
"""
import json, math, os, sys
import numpy as np
import cv2
from PIL import Image, ImageDraw, ImageFont, ImageFilter

REF = "ref.png"
OUT = sys.argv[1] if len(sys.argv) > 1 else "out"
os.makedirs(OUT, exist_ok=True)
W_APP = 600  # 2x the mixer's 300 px
ref = np.asarray(Image.open(REF).convert("RGB")).astype(np.float32)
H, W = ref.shape[:2]
K = W_APP / W
plate = ref.copy()
meta = {"k": K, "ref_w": W, "ref_h": H, "sprites": {}}
FONT = "/usr/share/fonts/truetype/google-fonts/ofl/roboto/Roboto[wdth,wght].ttf"
yy, xx = np.mgrid[0:H, 0:W]


def luma(a):
    return a[..., 0] * 0.299 + a[..., 1] * 0.587 + a[..., 2] * 0.114


# ---------------------------------------------------------------- plate colour
# The faceplate (where the print's lettering sits) takes openDJ's own panel
# colour (Theme.panel, #1a1a1c). Its tone is flattened to that colour and the
# print's grain, lettering, ticks and shadows ride on it unchanged. The
# panels set into it (Beat FX, LEVEL, the fader wells, the BROWSER dish) and
# the controls keep the print's colours. Done on the print itself, so every
# image cut from it below matches.
PLATE = np.array([0x1a, 0x1a, 0x1c], np.float32)


def faceplate_mask():
    keep = np.zeros((H, W), np.uint8)
    rects = [(303, 98, 600, 242), (295, 252, 600, 832), (103, 1027, 264, 1308), (635, 1027, 797, 1308),
             (288, 947, 406, 1012), (494, 947, 613, 1012), (131, 956, 233, 1008), (664, 956, 765, 1008),
             (150, 243, 204, 265), (682, 243, 736, 265)]
    rects += [(x - 2, 32, x + 120, 88) for x in (40, 178, 316, 453, 589, 726)]
    for x0, y0, x1, y1 in rects:
        cv2.rectangle(keep, (x0, y0), (x1, y1), 1, -1)
    for cx, cy, r in [(177, 178, 32), (710, 178, 32), (177, 361, 47), (177, 522, 47), (177, 688, 47),
                      (711, 361, 47), (711, 522, 47), (711, 688, 47), (183, 853, 50), (716, 853, 50),
                      (448, 1156, 99), (261.5, 358.5, 15), (261.5, 519, 15), (261.5, 679, 15),
                      (632, 358.5, 15), (631.5, 519, 15), (633, 679, 15)]:
        cv2.circle(keep, (int(round(cx)), int(round(cy))), r, 1, -1)
    face = 1.0 - cv2.GaussianBlur(keep.astype(np.float32), (0, 0), 1.2)
    return np.clip(face, 0, 1), keep > 0


_face, _kept = faceplate_mask()
_L = luma(ref)
_bright = cv2.dilate((_L > 40).astype(np.uint8), np.ones((7, 7), np.uint8)) > 0
_known = (~_kept & ~_bright).astype(np.float32)
_bg = cv2.GaussianBlur(ref * _known[..., None], (0, 0), 24) / np.maximum(cv2.GaussianBlur(_known, (0, 0), 24)[..., None], 1e-3)
ref = ref + (PLATE - _bg) * _face[..., None]
plate = ref.copy()


def inpaint(img, mask, r=4):
    u8 = np.clip(img, 0, 255).astype(np.uint8)
    out = cv2.inpaint(u8, (mask > 0).astype(np.uint8) * 255, r, cv2.INPAINT_TELEA)
    return out.astype(np.float32)


# The panel's grain, for filling where something is taken off: the
# drawing's fine texture from a clean patch, over a smooth fill.
_clean = ref[760:1000, 20:84]
GRAIN = _clean - cv2.GaussianBlur(_clean, (0, 0), 4)


def fill_bg(img, mask, blur=10, protect=None):
    """The masked area filled with the panel's mean around it (from what is
    neither masked nor protected) plus the drawing's grain."""
    known = (~mask).astype(np.float32)
    if protect is not None:
        known *= (~protect).astype(np.float32)
    num = cv2.GaussianBlur(img * known[..., None], (0, 0), blur)
    den = cv2.GaussianBlur(known, (0, 0), blur)[..., None]
    sm = num / np.maximum(den, 1e-3)
    gh, gw = GRAIN.shape[:2]
    tile = np.tile(GRAIN, (H // gh + 1, W // gw + 1, 1))[:H, :W]
    out = sm + tile
    m = cv2.GaussianBlur(mask.astype(np.float32), (0, 0), 1.5)[..., None]
    return img * (1 - m) + out * m

APP_H = round(H * K)


def save_sprite(name, rgba, x0, y0, extra=None, keep_box=False):
    """rgba at drawing scale, top-left at (x0, y0) in the drawing (may be
    fractional). Placed on the whole drawing, scaled the same way as the
    plate, then cut to its pixels: so it lands exactly where the drawing
    has it."""
    h, w = rgba.shape[:2]
    full = np.zeros((H, W, 4), np.float32)
    prem = rgba.astype(np.float32).copy()
    prem[..., :3] *= prem[..., 3:4] / 255
    M = np.float32([[1, 0, x0], [0, 1, y0]])
    full = cv2.warpAffine(prem, M, (W, H), flags=cv2.INTER_LINEAR, borderMode=cv2.BORDER_CONSTANT, borderValue=0)
    big = Image.fromarray(np.clip(full, 0, 255).astype(np.uint8), "RGBA")
    # PIL treats RGBA as straight alpha when resizing; we pass premultiplied
    # data channel by channel so nothing bleeds.
    chans = [np.asarray(Image.fromarray(np.clip(full[..., c], 0, 255).astype(np.uint8), "L").resize((W_APP, APP_H), Image.LANCZOS)).astype(np.float32) for c in range(4)]
    b = np.dstack(chans)
    if keep_box:
        bx0, by0 = int(math.floor(x0 * K)), int(math.floor(y0 * K))
        bx1, by1 = int(math.ceil((x0 + w) * K)), int(math.ceil((y0 + h) * K))
    else:
        ys, xs = np.where(b[..., 3] > 1)
        bx0, by0, bx1, by1 = xs.min(), ys.min(), xs.max() + 1, ys.max() + 1
    b = b[by0:by1, bx0:bx1]
    al = np.maximum(b[..., 3:4], 1e-3)
    b[..., :3] = np.where(b[..., 3:4] > 0, b[..., :3] * 255 / al, 0)
    Image.fromarray(np.clip(b, 0, 255).astype(np.uint8), "RGBA").save(f"{OUT}/{name}.png", optimize=True)
    d = {"x": bx0 / 2, "y": by0 / 2, "w": (bx1 - bx0) / 2, "h": (by1 - by0) / 2}
    if extra:
        d.update(extra)
    meta["sprites"][name] = d

def disc_alpha(size, r, feather=1.2):
    c = (size - 1) / 2
    y, x = np.mgrid[0:size, 0:size]
    d = np.hypot(x - c, y - c)
    return np.clip((r - d) / feather + 0.5, 0, 1)


def crop_disc(src, cx, cy, r, angle=0.0):
    """A disc of radius r centred on (cx, cy), rotated by -angle (so a
    pointer at `angle` comes out pointing up), as RGBA."""
    s = int(math.ceil(r)) * 2 + 4
    M = cv2.getRotationMatrix2D((cx, cy), -angle * -1, 1.0)  # cv2: +ccw
    # cv2 positive angle rotates counter-clockwise; our angles are clockwise
    # from 12 o'clock, so rotating by +angle (ccw) brings it back to 0.
    M = cv2.getRotationMatrix2D((cx, cy), angle, 1.0)
    M[0, 2] += -(cx - (s - 1) / 2)
    M[1, 2] += -(cy - (s - 1) / 2)
    rot = cv2.warpAffine(src, M, (s, s), flags=cv2.INTER_CUBIC, borderMode=cv2.BORDER_REFLECT)
    a = disc_alpha(s, r) * 255
    return np.dstack([rot, a]), cx - (s - 1) / 2, cy - (s - 1) / 2, s


# ---------------------------------------------------------------- knobs
# Dark-cap knobs: the pointer comes off as its own sprite (it turns); the
# knob under it stays on the plate.
KNOBS = {
    # name: centre x, y, ring radius, pointer reach
    "level_a": (177, 178, 30, 30), "level_b": (710, 178, 30, 30),
    "hi_a": (177, 361, 45, 42), "mid_a": (177, 522, 45, 42), "low_a": (177, 688, 45, 42),
    "hi_b": (711, 361, 45, 42), "mid_b": (711, 522, 45, 42), "low_b": (711, 688, 45, 42),
}
for name, (cx, cy, R, reach) in KNOBS.items():
    band = (np.abs(xx - cx) <= 5) & (yy <= cy + 5) & (yy >= cy - reach)
    L = luma(ref)
    m = band & (L > 120)
    # grow a little to take the pointer's soft edge and shadow
    m = cv2.dilate(m.astype(np.uint8), np.ones((3, 3), np.uint8), iterations=2) > 0
    m &= np.hypot(xx - cx, yy - cy) <= reach + 2
    region = np.zeros_like(m)
    region[cy - R - 6:cy + R + 6, cx - R - 6:cx + R + 6] = True
    clean = inpaint(ref, m & region, 3)
    plate = np.where((m & region)[..., None], clean, plate)
    # The pointer: what the drawing adds over the cleaned knob.
    s = 2 * R + 4
    x0, y0 = cx - (s - 1) / 2, cy - (s - 1) / 2
    xi, yi = int(round(x0)), int(round(y0))
    A = ref[yi:yi + s, xi:xi + s]
    B = clean[yi:yi + s, xi:xi + s]
    mm = m[yi:yi + s, xi:xi + s]
    alpha = np.clip(np.max((A - B) / np.maximum(255 - B, 1), axis=2), 0, 1)
    alpha = np.where(mm, alpha, 0)
    alpha = cv2.GaussianBlur(alpha, (0, 0), 0.4)
    col = np.where(alpha[..., None] > 0.02, B + (A - B) / np.maximum(alpha[..., None], 0.02), 255)
    save_sprite(f"ptr_{name}", np.dstack([np.clip(col, 0, 255), alpha * 255]), xi, yi,
                {"cx": round((cx + 0.5) * K / 2, 3), "cy": round((cy + 0.5) * K / 2, 3)}, keep_box=True)

# FILTER | FX: the whole knurled cap turns.
for name, (cx, cy, r, ang) in {"filter_a": (183, 853, 47, -9.0), "filter_b": (716, 853, 47, -7.5)}.items():
    rgba, x0, y0, s = crop_disc(ref, cx, cy, r, ang)
    save_sprite(name, rgba, x0, y0, {"cx": round((cx + 0.5) * K / 2, 3), "cy": round((cy + 0.5) * K / 2, 3)}, keep_box=True)

# The Beat FX selector knob turns whole, from its slot.
FXC = (452, 194)
rgba, x0, y0, s = crop_disc(ref, FXC[0], FXC[1], 38, -74.0)
save_sprite("fx_knob", rgba, x0, y0, {"cx": round((FXC[0] + 0.5) * K / 2, 3), "cy": round((FXC[1] + 0.5) * K / 2, 3)}, keep_box=True)
meta["fx_slots"] = [-120.3, -97.5, -76.2, -54.9, -33.4, -11.2, 9.1, 28.3, 51.4, 74.0, 98.2]
meta["fx_drawn"] = -74.0

# The BROWSER wheel's metal cap turns as it steps.
rgba, x0, y0, s = crop_disc(ref, 448, 1156, 33, 0)
save_sprite("browser_cap", rgba, x0, y0, {"cx": round((448 + 0.5) * K / 2, 3), "cy": round((1156 + 0.5) * K / 2, 3)}, keep_box=True)

# ---------------------------------------------------------------- faders
# Caps slide; under them the plate shows the slot and the scale's lines,
# copied from three lines higher up.
for name, (x0, x1) in {"fader_a": (124, 241), "fader_b": (657, 774)}.items():
    y0, y1 = 1136, 1196
    cap = ref[y0:y1, x0:x1]
    save_sprite(name, np.dstack([cap, np.full(cap.shape[:2], 255.0)]), x0, y0,
                {"travel_top": round(1050 * K / 2, 3), "travel_bottom": round(1283 * K / 2, 3),
                 "rest": round(1166.5 * K / 2, 3)})
    plate[y0:y1, x0 - 4:x1 + 4] = ref[y0 - 70:y1 - 70, x0 - 4:x1 + 4]

# ---------------------------------------------------------------- lights
def hsv_scale(rgb, v, s):
    hsv = cv2.cvtColor(np.clip(rgb, 0, 255).astype(np.uint8), cv2.COLOR_RGB2HSV).astype(np.float32)
    hsv[..., 1] *= s
    hsv[..., 2] *= v
    return cv2.cvtColor(np.clip(hsv, 0, 255).astype(np.uint8), cv2.COLOR_HSV2RGB).astype(np.float32)


def lens(size, r, lit):
    """An unlit blue lens, drawn 4x and scaled down."""
    S = size * 4
    c = (S - 1) / 2
    y, x = np.mgrid[0:S, 0:S]
    d = np.hypot(x - c, y - c) / (r * 4)
    base = np.array([16, 24, 42], np.float32)
    hi = np.array([46, 62, 96], np.float32)
    t = np.clip(1 - d, 0, 1)[..., None]
    col = base + (hi - base) * t ** 1.5
    rim = (np.abs(d - 1) < 0.12)[..., None]
    col = np.where(rim, np.array([8, 10, 16], np.float32), col)
    spec = np.exp(-(((x - c + r * 1.4) ** 2 + (y - c + r * 1.4) ** 2) / (2 * (r * 0.7) ** 2)))[..., None]
    col = col + spec * 60
    a = np.clip((1.06 - d) * 12, 0, 1)
    img = np.dstack([col, a * 255])
    return cv2.resize(img, (size, size), interpolation=cv2.INTER_AREA)


LEDS = {"kill_hi_a": (261.5, 358.5), "kill_mid_a": (261.5, 519), "kill_low_a": (261.5, 679),
        "kill_hi_b": (632, 358.5), "kill_mid_b": (631.5, 519), "kill_low_b": (633, 679)}
for name, (cx, cy) in LEDS.items():
    R = 34
    xi, yi = int(cx - R), int(cy - R)
    s = 2 * R + 1
    on = ref[yi:yi + s, xi:xi + s]
    a = disc_alpha(s, R - 1, 5) * 255
    save_sprite(name, np.dstack([on, a]), xi, yi)
    # Off on the plate: the glow gone, a dark lens.
    d = np.hypot(xx - cx, yy - cy)
    blu = (ref[..., 2] > ref[..., 0] + 3) & (ref[..., 2] > 18)
    m = (d <= 14) | ((d <= 34) & blu)
    m = cv2.dilate(m.astype(np.uint8), np.ones((7, 7), np.uint8)) > 0
    m &= d <= 36
    bg = fill_bg(ref, m)
    m = d <= 36
    l = lens(s, 11, False)
    plate = np.where(m[..., None], bg, plate)
    patch = plate[yi:yi + s, xi:xi + s]
    al = l[..., 3:4] / 255
    plate[yi:yi + s, xi:xi + s] = patch * (1 - al) + l[..., :3] * al

# ON: lit in the drawing; the plate gets it off.
for name, (x0, y0, x1, y1) in {"on_a": (133, 958, 231, 1006), "on_b": (666, 958, 763, 1006)}.items():
    p = 28
    X0, Y0, X1, Y1 = x0 - p, y0 - p, x1 + p, y1 + p
    lit = ref[Y0:Y1, X0:X1]
    a = np.ones(lit.shape[:2], np.float32)
    # soften the outer edge of the glow
    e = np.minimum.reduce([np.arange(lit.shape[1])[None, :] + 0 * lit[..., 0], (lit.shape[1] - 1 - np.arange(lit.shape[1]))[None, :] + 0 * lit[..., 0],
                           np.arange(lit.shape[0])[:, None] + 0 * lit[..., 0], (lit.shape[0] - 1 - np.arange(lit.shape[0]))[:, None] + 0 * lit[..., 0]])
    a = np.clip(e / 10, 0, 1)
    save_sprite(name, np.dstack([lit, a * 255]), X0, Y0)
    face = np.zeros((H, W), bool)
    face[y0:y1, x0:x1] = True
    ring = np.zeros((H, W), bool)
    ring[y0 - 30:y1 + 18, x0 - 40:x1 + 40] = True
    ring &= ~face
    ring &= (ref[..., 2] > ref[..., 0] + 3) & (ref[..., 2] > 18)
    ring = cv2.dilate(ring.astype(np.uint8), np.ones((9, 9), np.uint8)) > 0
    ring &= ~face
    bg = fill_bg(ref, ring, 10, face)
    off = hsv_scale(ref, 0.30, 0.55)
    text = face & (luma(ref) > 215)
    text = cv2.dilate(text.astype(np.uint8), np.ones((2, 2), np.uint8)) > 0
    off = np.where(text[..., None], np.array([120, 136, 170], np.float32), off)
    plate = np.where(ring[..., None], bg, plate)
    plate = np.where(face[..., None], off, plate)

# Headphone A / B.
for name, (cx, cy) in {"cue_a": (330, 794), "cue_b": (565, 794)}.items():
    R = 36
    xi, yi = int(cx - R), int(cy - R)
    s = 2 * R + 1
    lit = ref[yi:yi + s, xi:xi + s]
    save_sprite(name, np.dstack([lit, disc_alpha(s, R - 1, 3) * 255]), xi, yi)
    d = np.hypot(xx - cx, yy - cy)
    face = d <= 23
    ring = (d > 23) & (d <= 36) & (ref[..., 2] > ref[..., 0] + 10) & (ref[..., 2] > 30)
    ring = cv2.dilate(ring.astype(np.uint8), np.ones((3, 3), np.uint8)) > 0
    ring &= ~face
    bg = fill_bg(ref, ring, 10, face)
    L = luma(ref)
    letter = face & (d < 12) & (L < 120)
    off = hsv_scale(ref, 0.26, 0.6)
    off = np.where(letter[..., None], np.array([150, 166, 200], np.float32), off)
    plate = np.where(ring[..., None], bg, plate)
    plate = np.where(face[..., None], off, plate)

# CLIP: unlit in the drawing; the sprite is it lit.
for name, cx in {"clip_a": 177, "clip_b": 709}.items():
    x0, x1, y0, y1 = cx - 29, cx + 30, 242, 266
    c = ref[y0:y1, x0:x1].copy()
    hsv = cv2.cvtColor(c.astype(np.uint8), cv2.COLOR_RGB2HSV).astype(np.float32)
    red = ((hsv[..., 0] < 10) | (hsv[..., 0] > 170)) & (hsv[..., 1] > 90)
    txt = red & (hsv[..., 2] > 150)
    body = red & ~txt
    lit = c.copy()
    lit = np.where(body[..., None], np.array([235, 52, 40], np.float32), lit)
    lit = np.where(txt[..., None], np.array([255, 245, 240], np.float32), lit)
    save_sprite(name, np.dstack([lit, np.full(lit.shape[:2], 255.0)]), x0, y0)

# LEVEL meter: lit in the drawing; the plate gets it dark, and each cell
# lights from its own sprite.
cells = {}
for side, (x0, x1) in {"l": (404, 419), "r": (470, 485)}.items():
    col = ref[340:716, x0:x1]
    hsv = cv2.cvtColor(col.astype(np.uint8), cv2.COLOR_RGB2HSV).astype(np.float32)
    seg = (hsv[..., 1] > 90) & (hsv[..., 2] > 70)
    # Cells: runs of bright rows down the column's middle (the gaps between
    # the cells of a pair are thin dips).
    mid = luma(col)[:, 2:-2].mean(1)
    rows = mid > 50
    runs = []
    y = 0
    while y < len(rows):
        if rows[y]:
            s0 = y
            while y < len(rows) and rows[y]:
                y += 1
            if y - s0 >= 4:
                runs.append((340 + s0, 340 + y))
        y += 1
    dark = col.copy()
    dark = np.where(seg[..., None], hsv_scale(col, 0.22, 0.8), col)
    plate[340:716, x0:x1] = dark
    save_sprite(f"meter_{side}", np.dstack([col, np.full(col.shape[:2], 255.0)]), x0, 340)
    cells[side] = runs
meta["meter_cells"] = {k: [[round(a * K / 2, 2), round(b * K / 2, 2), (a + b) / 2] for a, b in v] for k, v in cells.items()}

# ---------------------------------------------------------------- print
def set_text(img, text, size, anchor_x, cy, align, wght=600, wdth=100, color=(236, 236, 240)):
    """Sets `text` on img (drawing scale), 4x supersampled."""
    f = ImageFont.truetype(FONT, size * 4)
    f.set_variation_by_axes([wght, wdth])
    l, t, r, b = f.getbbox(text)
    tw, th = (r - l) / 4, (b - t) / 4
    x = anchor_x - (tw if align == "right" else tw / 2 if align == "center" else 0)
    # cap height centring: use the H box
    hl, ht, hr, hb = f.getbbox("H")
    capc = (ht + hb) / 2 / 4
    pad = 6
    w = int(tw + 2 * pad + 2)
    h = int(size * 1.6 + 2 * pad)
    X0, Y0 = int(math.floor(x - pad)), int(math.floor(cy - h / 2))
    m = Image.new("L", (w * 4, h * 4), 0)
    ImageDraw.Draw(m).text(((x - X0) * 4 - l, (cy - Y0) * 4 - capc * 4), text, font=f, fill=255)
    m = np.asarray(m.resize((w, h), Image.LANCZOS)).astype(np.float32) / 255
    # the drawing's print has a soft edge
    m = cv2.GaussianBlur(m, (0, 0), 0.35)
    sub = img[Y0:Y0 + h, X0:X0 + w]
    img[Y0:Y0 + h, X0:X0 + w] = sub * (1 - m[..., None]) + np.array(color, np.float32) * m[..., None]


# EQ / ISO: taken off both channels, the faceplate laid where it was.
for (x0, x1) in [(66, 117), (771, 826)]:
    m = np.zeros((H, W), bool)
    m[338:706, x0:x1] = True
    bright = cv2.dilate((luma(ref) > 70).astype(np.uint8), np.ones((9, 9), np.uint8)) > 0
    plate = fill_bg(plate, m, 40, bright & ~m)

# LOAD A and LOAD B over the arrow keys, in the print's lettering (Roboto
# matched to its BROWSER label: cap height 17 px).
set_text(plate, "LOAD A", 23.9, 347, 926, "center", wght=600, wdth=100)
set_text(plate, "LOAD B", 23.9, 553.5, 926, "center", wght=600, wdth=100)

out = Image.fromarray(np.clip(plate, 0, 255).astype(np.uint8), "RGB")
# out.save("plate_full.png")  # the plate at the drawing's size, to look at
out.resize((W_APP, round(H * K)), Image.LANCZOS).save(f"{OUT}/plate.png", optimize=True)
meta["plate"] = {"w": W_APP / 2, "h": round(H * K) / 2}
json.dump(meta, open("meta.json", "w"), indent=1)
print("ok", len(meta["sprites"]), "sprites")
