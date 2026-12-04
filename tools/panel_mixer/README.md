# PanelMixer artwork

The 2-Deck mixer (`crates/app/ui/panel_mixer.slint`) shows `ref.png`, the
reference print of the panel (882 × 1332), with three changes: the
faceplate takes openDJ's panel colour (`Theme.panel`, #1a1a1c; the print's
grain, lettering and shadows ride on it), EQ / ISO is taken off both
channels, and LOAD A / LOAD B are set over the arrow keys. `build.py` cuts
it into what the Slint panel shows:

- `plate.png`: the panel with every control at rest and unlit: knob
  pointers and fader caps taken off, the kill lights, ON, A / B and the
  meter cells turned off.
- One image per part that moves or lights up, cut to exactly where it sits
  on the plate: knob pointers and caps (turned about the knob's centre),
  fader caps (slid along the travel), the lights and keys lit, the lit
  meter columns, CLIP lit.

The print shows the lit state only; the unlit lights, keys and meter cells
on the plate are made from it (darkened, glow taken off).

Everything is made at 2x the panel's 300 px width. `meta.json` lists each
image's place, the knobs' centres, the faders' travel, the meter cells and
the Beat FX slots; `gen_slint.py` writes them into
`crates/app/ui/panel_art.slint`, which `panel_mixer.slint` reads.

To rebuild after changing the print or the script:

```sh
cd tools/panel_mixer
pip install opencv-python-headless pillow numpy
python3 build.py ../../crates/app/ui/panel
python3 gen_slint.py meta.json ../../crates/app/ui/panel_art.slint
python3 compose.py ref check.png   # prints how close it is to ref.png
python3 compose.py off moved.png   # knobs turned, lights off, to look at
```

The control positions in `build.py` and `gen_slint.py` are measured on this
print; a different print needs them measured again.
