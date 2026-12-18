# REDE-Exploration-Art

Generative animation work built on the Q-Minsky lattice physics engine and the SVL
language, compiled to WebAssembly. The centerpiece is the REDΣ sigil rendered as a
looping animation driven by lattice field evolution.

## Contents

```
animations/
  red_sigma_animated.gif   60-frame, 800x800, 12fps, looping
  game_physics_executable.wasm / .wat   compiled SVL game physics (WASM)
src/
  build_gif.py             regenerates the GIF from the WASM engine
```

## What it is

The animation composites a neon heatmap of the Q-Minsky 37x73 lattice field (evolving
via STEP gradient descent + CINC power-law, alpha=1, ~17.5 kHz observables) with the
Glowing Neon REDΣ Tech Sigil PNG. Field sources orbit and pulse over 60 frames.

## Regenerating

Requires: Python 3.14+, `pillow`, `numpy`, `wasmtime`, and the WASM module in
`animations/`. From `src/`:

```bash
python3 build_gif.py
```

`build_gif.py` expects `game_physics_executable.wat` (or `.wasm`) and the sigil PNG at
the paths it hardcodes — adjust `WAT_PATH` / `SIGIL_PATH` if you move assets.

## Prototype

`prototypes/bloom/` — Option 4 (bloom / geometric reaction) prototype: a WASM renderer
draws the REDΣ emblem furniture (hex, ribbons, 6 marked tiles, 6 gems, grid) and a
click seeds a bloom that expands and eases back; the REDΣ wordmark stays a stationary
overlay. Open `prototypes/bloom/bloom.html` (double-click) or read
`prototypes/bloom/README.md`.

`prototypes/rose/` — a second WASM prototype: an animated procedural rose that
opens and closes its bloom on a loop (and pulses on click) and is recolorable —
move the pointer to change the hue, click to bloom. A static "To Debra:"
script caption sits above an animated "I LOVE YOU" that writes in with a light
pen, holds, then fades (loops). Open
`prototypes/rose/rose.html` (double-click; self-contained) or read
`prototypes/rose/README.md`.

## Source

The SVL spec and the compiler fixes (primitive types, struct field typing, `sqrt`/
`min`/`max` builtins, f64 load/store, ternary result types, void extern calls) live in
the `svl` / `qmachine_game_physics_package` work. This repo holds the animation output
and the build pipeline.
