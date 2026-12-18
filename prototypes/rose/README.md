# Rose prototype

An animated rose in WASM: a procedural flower whose petals spiral outward. It
breathes open and closes on a slow loop, and you can change its color.

## Controls (in the browser)
- Move the mouse / drag left-right: changes the rose color (hue).
- Click / tap: pushes the bloom open with a pulse (the loop keeps breathing).
- With no pointer for a few seconds the color slowly drifts on its own.

## Files
- `renderer.rs` — the WASM renderer. Exports `render(t, cx, cy, age, hue)`:
  `t` seconds drives the open/close animation, `age` seconds since a click adds
  a pulse, `hue` (0..1) is the flower color.
- `native_harness.rs` — renders the same renderer to PPM frames (offline preview).
- `index.html` — the interactive page (loads `rose.wasm`).
- `build.sh` — rebuilds `rose.wasm`, the GIF/stills, and the self-contained
  `rose.html` (wasm inlined, works from `file://`).

## Build
```
PY=/path/to/python3 ./build.sh
```
Outputs: `rose.wasm`, `rose.html` (self-contained), `rose_preview.gif`,
`rose_open.png` (open), `rose_closed.png` (closed).

## Notes
- Petals are teardrop shapes rasterized per-pixel and alpha-blended; the bloom
  animates a global size/spread factor plus a slight curl, so the flower opens
  and closes as one.
- Color is a hue parameter driven by the page (pointer x) or the harness (time).