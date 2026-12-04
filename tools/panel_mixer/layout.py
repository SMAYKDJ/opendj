"""Where each piece of the components zip goes on the panel, in the
reference print's coordinates (882 x 1332): (piece, centre x, centre y,
fit, size, match). `fit` is "w" or "h": the piece's visible box is scaled so
its width / height is `size`. `match` refines scale and place against the
print where the print has the same artwork."""
L = []
def add(p, cx, cy, fit, size, match=True, role="static", name=None):
    L.append(dict(piece=p, cx=cx, cy=cy, fit=fit, size=size, match=match, role=role, name=name or p))

# keys and their bodies
for i, x in enumerate([40, 178, 316, 453, 589, 726]):
    nm = ["SOUCE", "BROWSE", "TAG LIST", "PLAY LIST", "BUSCAR", "MENU"][i]
    add(f"Botão {nm} sem legenda", x + 59, 60, "w", 118, False)
# centre panel, textured COLOR panels
add("Painel de cue", 447.5, 542, "w", 305, False)
for s, cx in (("A", 182), ("B", 715)):
    add(f"Painel texturizado COLOR • {s}", cx, 851, "w", 132, False)
# scales and legends
for s, cx in (("A", 177), ("B", 710)):
    add(f"Escala LEVEL • {s}", cx, 186, "w", 88)
    add(f"Legenda LEVEL • {s}", cx + 0.5, 131.5, "h", 13, False)
for s, cx, lx in (("A", 177, 177), ("B", 711, 709.5)):
    for band, cy, ly, lw in (("HI", 361, 292.5, 24), ("MID", 522, 455.5, 39), ("LOW", 688, 619.5, 46)):
        add(f"Escala EQ {band} • {s}", cx, cy + 12, "w", 108)
        add(f"Legenda EQ {band} • {s}", lx, ly, "h", 15, False)
for s, cx in (("A", 183), ("B", 716)):
    add(f"Escala COLOR • {s}", cx, 858, "w", 118)
    add(f"Legenda COLOR • {s}", cx - 4, 786, "h", 16, False)
# Beat FX
for p, cx, cy, w in (("TRANS", 415, 121, 52), ("FLANGER", 488, 121.5, 70), ("REVERB", 394, 141, 66), ("PITCH", 497.5, 141.5, 44),
                     ("SPIRAL", 375.5, 160.5, 55), ("ROLL", 519, 160.5, 40), ("PING PONG", 354, 184, 80), ("VINYL BRAKE", 531.5, 181, 89),
                     ("ECHO", 372.5, 203.5, 43), ("HELIX", 528, 203.5, 44), ("DELAY", 375.5, 223.5, 49)):
    if p == "PITCH":
        add(f"FX {p}", cx, cy, "h", 12.5, False)
    else:
        add(f"FX {p}", cx, cy, "w", w)
add("Parafuso esquerdo", 331, 135, "w", 26, False)
add("Parafuso direito", 575, 212, "w", 26, False)
# meter
add("Moldura VU L", 411, 529, "h", 384, False)
add("Moldura VU R", 477, 529, "h", 384, False)
for lab, y in (("15", 358.3), ("12", 391.3), ("9", 425.0), ("6", 458.6), ("3", 493.4), ("0", 527.4), ("−3", 561.2), ("−6", 595.5), ("−9", 628.5), ("−15", 664.0), ("−24", 697.1)):
    add(f"VU {lab} dB", 444, y, "h", 12)
add("VU L", 412, 738, "h", 12); add("VU dB", 444.5, 738, "h", 12); add("VU R", 477, 738, "h", 12)
add("Ícone de fone", 448, 794, "w", 27)
# load keys
for s, cx in (("A", 347), ("B", 553.5)):
    add(f"Botão LOAD sem seta • {s}", cx, 979.5, "h", 66, False)
    add(f"Seta LOAD • {s}", cx, 979.5, "w", 22)
# fader rails and ticks
ticks = [1050, 1073, 1096, 1119, 1143, 1166, 1190, 1212, 1237, 1260, 1283]
for s, cx, lx, rx in (("A", 182, 141.5, 223.5), ("B", 715, 674.5, 757)):
    add(f"Trilho do fader • {s}", cx, 1167, "h", 266)
    for i, y in enumerate(ticks):
        add(f"Divisão fader esquerda {i + 1:02d} • {s}", lx, y, "w", 65, False)
        add(f"Divisão fader direita {i + 1:02d} • {s}", rx, y, "w", 65, False)
# moving and lighting parts
for s, cx in (("A", 177), ("B", 710)):
    add(f"Potenciômetro LEVEL • {s}", cx, 178, "w", 60, role="knob")
    add(f"LED CLIP • {s}", cx, 254, "w", 54, role="light")
for s, cx in (("A", 177), ("B", 711)):
    for band, cy in (("HI", 361), ("MID", 522), ("LOW", 688)):
        add(f"Potenciômetro EQ {band} • {s}", cx, cy, "w", 90, role="knob")
for s, cx in (("A", 183), ("B", 716)):
    add(f"Potenciômetro COLOR • {s}", cx, 856, "w", 84, False, role="knob")
    add(f"Botão CUE sem legenda • {s}", cx - 1, 982, "w", 98, False, role="light")
    add(f"Serigrafia CUE • {s}", cx - 1, 982, "w", 36, False, role="label")
add("Seletor de efeitos", 452, 194, "w", 80, role="knob")
add("Seletor BROWSE metálico", 448, 1156, "w", 196, False, role="knob")
for s, cx in (("A", 182), ("B", 715)):
    add(f"Puxador do fader • {s}", cx, 1166, "w", 112, role="cap")
add("Canal A", 330, 794, "h", 20, False, role="light")
add("Canal B", 565, 794, "h", 20, False, role="light")
cells = [(345, 357), (359, 372), (377, 391), (393, 406), (412, 425), (426, 440), (446, 459), (460, 473), (480, 494), (495, 507), (514, 527),
         (529, 542), (547, 561), (562, 576), (581, 595), (596, 610), (615, 629), (630, 644), (649, 663), (664, 678), (683, 697), (698, 712)]
for i, (t, b) in enumerate(cells):
    add(f"LED {i + 1:02d} • L", 411, (t + b) / 2, "h", b - t + 1, False, role="vu")
    add(f"LED {i + 1:02d} • R", 477, (t + b) / 2, "h", b - t + 1, False, role="vu")
