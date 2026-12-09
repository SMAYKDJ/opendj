#!/usr/bin/env python3
"""Builds the 4-channel mixer's art (and its 2-channel cut) from the Figma
export in grv_source/.

    python3 tools/panel_mixer/gen_grv.py

Reads grv_source/mixer_grv.png (the "Mixer · Canais e Beat FX" frame
exported at 2x, 562.43 x 950.23 pt) and grv_source/jog_wheel.png, writes
crates/app/ui/panel/grv/*.png and crates/app/ui/panel/jog.png.

Positions are the Figma frame's points (grv_source/mixer_nodes.json), the
same numbers panel_mixer.slint uses.

- plate4.png: the mixer without its moving parts (fader caps, crossfader
  cap) and without the model name.
- plate2.png: channels 1 and 2 with the Beat FX column, for a 2-channel
  mixer (see X2 in panel_mixer.slint for how x maps).
- knob_big.png, knob_eq.png, knob_sel.png: the turning part of each kind of
  knob, drawn pointing up (the selector at its drawn angle), cut round.
- cap.png, xfader.png: the fader and crossfader caps, cut out against the
  patched plate so their shadows stay soft.
"""
import os
import sys

from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, "grv_source")
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
OUT = os.path.join(ROOT, "crates", "app", "ui", "panel", "grv")

FRAME_W = 562.4267578125
FRAME_H = 950.2333984375


def main():
    os.makedirs(OUT, exist_ok=True)
    m = Image.open(os.path.join(SRC, "mixer_grv.png")).convert("RGBA")
    s = m.width / FRAME_W

    def box(x0, y0, x1, y1):
        return tuple(round(v * s) for v in (x0, y0, x1, y1))

    plate = m.copy()
    # Fader caps: the scale's ticks repeat every 12 pt, so the band three
    # ticks higher fills the cap's place.
    for x in (26.25, 136.59, 246.93, 357.27):
        src = plate.crop(box(x - 1, 655, x + 74, 691))
        plate.paste(src, box(x - 1, 691, x + 74, 727)[:2])
    # Crossfader cap: the plain track 42 pt to its left.
    src = plate.crop(box(170, 850, 204, 932))
    plate.paste(src, box(212, 850, 246, 932)[:2])
    # The model name: the panel colour under it.
    bg = plate.getpixel((round(470 * s), round(916 * s)))
    ImageDraw.Draw(plate).rectangle(box(472, 905, 538, 928), fill=bg)
    plate.save(os.path.join(OUT, "plate4.png"), optimize=True)

    # 2 channels: the left edge, channels 1 and 2, the Beat FX column.
    cuts = [(0, 8), (116, 337), (446, FRAME_W)]
    parts = [plate.crop(box(a, 0, b, FRAME_H)) for a, b in cuts]
    two = Image.new("RGBA", (sum(p.width for p in parts), plate.height))
    x = 0
    for p in parts:
        two.paste(p, (x, 0))
        x += p.width
    two.save(os.path.join(OUT, "plate2.png"), optimize=True)

    def round_cut(cx, cy, r, name):
        im = m.crop(box(cx - r, cy - r, cx + r, cy + r))
        mask = Image.new("L", (im.width * 4, im.height * 4), 0)
        ImageDraw.Draw(mask).ellipse((0, 0, mask.width - 1, mask.height - 1), fill=255)
        im.putalpha(mask.resize(im.size, Image.LANCZOS))
        im.save(os.path.join(OUT, name), optimize=True)

    round_cut(61.06, 79.28, 26.2, "knob_big.png")
    round_cut(61.06, 176.76, 22.6, "knob_eq.png")
    round_cut(504.5, 466.5, 25.8, "knob_sel.png")

    def lift(b, name):
        # The cap where it differs from the patched plate; soft where its
        # shadow only darkens it.
        a = m.crop(box(*b))
        p = plate.crop(box(*b))
        alpha = Image.new("L", a.size)
        pa, pp, px = a.load(), p.load(), alpha.load()
        for yy in range(a.height):
            for xx in range(a.width):
                d = max(abs(pa[xx, yy][i] - pp[xx, yy][i]) for i in range(3))
                px[xx, yy] = min(255, d * 8)
        a.putalpha(alpha)
        a.save(os.path.join(OUT, name), optimize=True)

    lift((25.25, 690, 100.25, 728), "cap.png")
    lift((211, 852, 247, 931), "xfader.png")

    jog = Image.open(os.path.join(SRC, "jog_wheel.png")).convert("RGBA")
    jog.resize((512, 512), Image.LANCZOS).save(
        os.path.join(ROOT, "crates", "app", "ui", "panel", "jog.png"), optimize=True)
    print("ok:", OUT)


if __name__ == "__main__":
    sys.exit(main())
