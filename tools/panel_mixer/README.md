# PanelMixer artwork

The 2-Deck mixer (`crates/app/ui/panel_mixer.slint`) is put together from
the design's own pieces (`pieces/`, one PNG per part: knobs, scales,
legends, key bodies, LEDs, fader rails, ticks and caps…; `pieces-sheet.png`
shows them all), placed on the layout of the reference print `ref.png`
(882 × 1332).

- `layout.py`: where each piece goes, in the print's coordinates, how it is
  fitted (by width or height), and whether its place is refined against the
  print.
- `match.py`: finds each refinable piece's exact scale and place on the
  print (masked template match) and writes `placed.json`.
- `assemble.py`: lays every piece that never moves on `plate.png` (openDJ's
  panel colour, #1a1a1c) and writes each piece that moves or lights (knobs,
  fader caps, CLIP, CUE keys and their lettering, A / B, the meter LEDs) as
  its own image, scaled once from the piece to its final size (2x the
  panel's 300 px). `meta.json` says where each sits.
- `gen_slint.py`: writes `crates/app/ui/panel_art.slint` from `meta.json`.

The keys' lettering (GRID … MENU, LOAD A / B, the LEVEL title) is set in
the panel itself, in openDJ's type. EQ / ISO is left off. The blue EQ cut lights (lit and unlit) come from the
reference print (`kill_leds.json` says where; the images are in the
panel folder).

To rebuild:

```sh
cd tools/panel_mixer
pip install opencv-python-headless pillow numpy
python3 match.py
python3 assemble.py ../../crates/app/ui/panel
python3 gen_slint.py meta.json ../../crates/app/ui/panel_art.slint
```
