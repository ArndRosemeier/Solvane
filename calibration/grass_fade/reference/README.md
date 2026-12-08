# Grass that fades into the distance: reference

`near-paintover.jpg` repaints `../shots/before-near.jpg` (same camera) into the target:
grass dense near the camera, thinning and merging into one green on the far ground, no
line where the blades end.

- Model: `meta/muse-image` (OpenRouter), `--ref before-near.jpg`, `--aspect 16:9`.
- Prompt: "Repaint this same frame: same camera, same horizon, keep every shape (hills, trees,
  bushes, the ruined aqueduct, the yellow fields) exactly where they are. Only change the
  grass: a lush, natural meadow sward of short green grass blades that is dense and detailed
  near the camera and gradually thins and softens with distance, so that the individual
  blades merge smoothly into a continuous grassy texture and colour on the far ground. There
  is no visible line or edge where the grass blades end; the distant meadow has the same green
  hue and brightness as the near grass, with soft tufts and colour variation. Realistic
  high-end game graphics, just below the uncanny valley, warm afternoon light."

## Shots (`../shots/`)

`calibration/continent`, `CONT_VIEW=place CONT_HOUR=15.5`, 40 frames, 1280x720, lavapipe:

- near: `CONT_EYE=-400,250,5 CONT_LOOK=-400,215,0` (game-like camera over the Suncoast downs)
- high: `CONT_EYE=-400,250,30 CONT_LOOK=-400,-150,0` (checks that far slopes keep their own colours)

`before-*` on Engine 94a0abc, `after-*` on Engine 0.205 (grass fade band, sward colour on the
ground, grass map made ahead of the camera).

Still different from the reference: the near blades are paler and sparser than the painted
sward (rows of tufts show), and the far meadow is smoother than the painted one.

`after-tufts-near.jpg` (Engine 0.208): the same near view with the tufts off the chess grid
(irregular tuft cells on a turned, noise-bent lattice; some blades loose between tufts).
