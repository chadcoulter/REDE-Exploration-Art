# Train prototype (step 2: animatronic Christmas village)

A model railway in WASM: a flat top-down oval track with a locomotive and a
pair of carriages looping around it, now set in an animatronic Christmas village.

The train circles a village: a spinning carousel, a clock tower with moving
hands, and a fountain with a spinning water wheel sit inside the loop, while
four lit houses, pine trees, and glowing street lamps frame the track outside.
Snow falls on a snowy ground. Carriages are blue so they read against the snow
(the locomotive stays red).

## Controls (in the browser)
- Click / tap: pause or resume (the train only; the village keeps animating).
- Arrow Up / Right (or `+`): faster. Arrow Down / Left (or `-`): slower.
- Space: pause/resume.

## Files
- `renderer.rs` — the WASM renderer. Exports `render(t, cx, cy, speed, paused)`.
  Draws the snowy ground, the oval track (gravel bed, wooden ties, two rails),
  the village (carousel, clock hands, and water wheel animate with `t`; houses,
  trees, and lamps are warm-lit), the train, and falling snow. The train's
  position is `u = (t*speed) mod 1` around the oval; each car is placed on the
  oval and rotated to the track tangent.
- `native_harness.rs` — renders the same renderer to PPM frames (offline preview).
- `index.html` — the interactive page (loads `train.wasm`).
- `build.sh` — rebuilds `train.wasm`, the GIF/stills, and the self-contained
  `train.html` (wasm inlined, works from `file://`).

## Build
```
PY=/path/to/python3 ./build.sh
```
Outputs: `train.wasm`, `train.html` (self-contained), `train_preview.gif`,
`train_1.png`, `train_2.png`, `train_3.png` (train at different points on the oval).

## Notes
- Step 2 adds the Christmas village around the train; the train, track, and
  controls are unchanged from step 1. Natural next steps: switches/points,
  more animatronic figures (e.g., a dancing figure or more carousel gondolas),
  more carriages, a second track, 3D/perspective, or signals.