# PanelMixer artwork

The 2-Deck mixer (`crates/app/ui/panel_mixer.slint`) is drawn from `ref.png`,
a 920 × 1378 reference of a two-channel hardware panel. `build.py` cuts it
into what the Slint panel shows:

- `plate.png`: the panel with every control at rest and unlit. Knob
  pointers and fader caps are taken off; the lights (EQ kills, ON, A / B,
  meter cells) are turned off; the EQ / ISO bracket is removed; GRID and the
  Beat FX names the engine has are set in Roboto, matched to the drawing's
  lettering.
- One image per part that moves or lights up, cut to exactly where it sits
  on the plate: knob pointers and caps (turned about the knob's centre),
  fader caps (slid along the travel), lit lights and keys, lit meter
  columns, CLIP lit.

Everything is made at 2x the panel's 300 px width. `meta.json` lists each
image's place, the knobs' centres, the faders' travel and the meter cells;
`panel_mixer.slint` uses those numbers.

To rebuild after changing the reference or the script:

```sh
cd tools/panel_mixer
pip install opencv-python-headless pillow numpy
python3 build.py ../../crates/app/ui/panel
python3 compose.py ref check.png   # prints how close it is to ref.png
python3 compose.py off moved.png   # knobs turned, lights off, to look at
```

`build.py` needs the Roboto variable font
(`Roboto[wdth,wght].ttf`, Google Fonts); set `FONT` in the script to where
it is.
