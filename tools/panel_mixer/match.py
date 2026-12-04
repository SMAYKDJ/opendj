"""Finds each piece's scale and place on the print (masked template match)."""
import json, os, sys, numpy as np, cv2
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE); import layout
P = json.load(open(os.path.join(HERE, 'pieces.json')))
ref = cv2.cvtColor(cv2.imread(os.path.join(HERE, 'ref.png'), cv2.IMREAD_COLOR), cv2.COLOR_BGR2RGB).astype(np.float32)
H, W = ref.shape[:2]
res = []
def load(p):
    im = cv2.imread(os.path.join(HERE, 'pieces', P[p]['file']), cv2.IMREAD_UNCHANGED)
    im = cv2.cvtColor(im, cv2.COLOR_BGRA2RGBA).astype(np.float32)
    x0, y0, x1, y1 = P[p]['bbox']
    return im[y0:y1, x0:x1]
for e in layout.L:
    im = load(e['piece'])
    h, w = im.shape[:2]
    tick = e['name'].startswith('fx_tick')
    s0 = (e['size'] / (w if e['fit'] == 'w' else h)) if e['size'] else None
    if not (e['match'] or tick):
        e.update(s=s0, x=e['cx'] - w * s0 / 2, y=e['cy'] - h * s0 / 2, score=None); res.append(e); continue
    best = None
    scales = np.arange(0.85, 1.16, 0.015) * s0 if s0 else np.arange(0.35, 1.0, 0.02)
    win = 70 if tick else 16
    for s in scales:
        tw, th = max(2, int(round(w * s))), max(2, int(round(h * s)))
        t = cv2.resize(im, (tw, th), interpolation=cv2.INTER_AREA)
        mask = t[..., 3:4] / 255
        if mask.sum() < 4: continue
        rgb = t[..., :3]
        x0 = int(e['cx'] - tw / 2 - win); y0 = int(e['cy'] - th / 2 - win)
        x0, y0 = max(0, x0), max(0, y0)
        x1, y1 = min(W, x0 + tw + 2 * win), min(H, y0 + th + 2 * win)
        area = ref[y0:y1, x0:x1]
        if area.shape[0] < th or area.shape[1] < tw: continue
        m3 = np.repeat(mask, 3, axis=2).astype(np.float32)
        r = cv2.matchTemplate(area, rgb.astype(np.float32), cv2.TM_SQDIFF, mask=m3)
        r = r / mask.sum()
        _, _, mn, _ = cv2.minMaxLoc(r)
        v = r[mn[1], mn[0]]
        if best is None or v < best[0]:
            best = (v, s, x0 + mn[0], y0 + mn[1], tw, th)
    v, s, x, y, tw, th = best
    e.update(s=float(s), x=float(x), y=float(y), score=float(np.sqrt(v)))
    res.append(e)
    print(f"{e['name'][:34]:34s} s={s:.3f} at ({x},{y}) rms={np.sqrt(v):.1f}")
json.dump(res, open(os.path.join(HERE, 'placed.json'), 'w'), ensure_ascii=False, indent=0)
