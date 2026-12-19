# Train prototype (step 1: flat simple oval)

A model railway in WASM: a flat top-down oval track with a locomotive and a
pair of carriages looping around it.

## Controls (in the browser)
- Click / tap: pause or resume.
- Arrow Up / Right (or `+`): faster. Arrow Down / Left (or `-`): slower.
- Space: pause/resume.

## Files
- `renderer.rs` — the WASM renderer. Exports `render(t, cx, cy, speed, paused)`.
  Draws the ground, the oval track (gravel bed, wooden ties, two rails), and the
  train. The train's position is `u = (t*speed) mod 1` around the oval; each car
  is placed on the oval and rotated to the track tangent.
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
- Step 1 is intentionally simple: one flat oval, one loco + two carriages, constant
  speed. Natural next steps: switches/points, more cars, a second track, 3D/perspective,
  or signals.