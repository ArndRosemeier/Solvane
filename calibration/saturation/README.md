# Colour and contrast against the paint-over targets

Arnd (2026-12-10): our frames always look less saturated than their paint-over targets.

## What was measured

40 pairs of Engine frames and their paint-overs (every `calibration/*/reference` that repaints a
frame of ours), in Oklab (`tools/measure.py`, `tools/measure_lib.py`):

- Chroma was not lower (median frame/target about 1.0 to 1.1).
- Contrast was: the spread of lightness was lower in 93% of the pairs (Suncoast and Brambleford
  0.07 to 0.10 against 0.20), blacks were lifted by 0.05 to 0.25 and highlights stopped at about
  0.76 against 0.85. A flat picture reads as a dull one.
- Our frames carry about 3 times the targets' blue chroma (deep blue sky, blue-lit shade) and
  less gold: they read cold.

## Causes

- The thick Suncoast haze (16, 2.5 km deep, also the default air) makes the sky's fill light
  almost as strong as the sun (1.2 to 1; clear air 4.4 to 1). Clearer air for the lighting
  helped only a little in PC shots (branch `claude/saturation-shots-v1`, variants v1 and v2).
- The tone curve (AgX) with contrast 1.22 caps highlights and keeps blacks up.

## The look Arnd picked (Solvane 0.202, Engine 0.253)

Fitted on the PC frames of 10 cameras by inverting AgX and the grade exactly (`tools/pipe.py`)
and recalculating:

- B: grade contrast 1.6, exposure 0.77 (+0.32 stops). Error against the targets 0.050 -> 0.034.
- W2 golden: temperature 0.45, highlights (1.05, 1.015, 0.93), colour mixer (Engine `ColorMix`):
  strengths red 0.9, gold 1.2, yellow-green 0.95, green 1.15, cyan 0.7, blue 0.7; hue shifts gold
  -5, yellow-green -4 degrees.
- Night offsets in `data/looks/light.json` keep the night as it was; the mixer fades out by night.

Sheets: project files `saturation/options-sheet.jpg` (A/B), `saturation/warmth-sheet2.jpg` (W1-W3).

Open: the targets' meadows are deep emerald where our grass colour is pale lime: that is the
grass and clover colours in the region recipes, not the grade.
