# Bloom prototype (Option 4)

A standalone prototype of the "bloom / geometric reaction" idea: the REDΣ emblem
furniture (hexagon, ribbons, 6 marked tiles, 6 gems, radar grid) is rendered live
by a small WASM module, and a click seeds a bloom that expands / rotates / brightens
then eases back to rest. The REDΣ wordmark is baked into the framebuffer each frame —
stationary, centered, on top — so it shows in the interactive canvas *and* in the
exported GIF/stills.

This is a **prototype, not wired into 100monkeys.app** — the whole site is being
rebuilt anyway (target: a future v5). It is self-contained and sized to swap in as a
single image/box later (square, ~1:1, `object-fit: contain`).

## Files

```
renderer.rs          Rust renderer -> RGBA framebuffer (compiled to WASM); includes the wordmark blit
make_wordmark.py     renders the REDΣ wordmark (transparent PNG + raw RGBA) used by the blit
wordmark.png / .rgba / wordmark_meta.rs   the baked wordmark (raw RGBA8, no header)
native_harness.rs    native test harness: renders frames to PPM (for preview/verification)
bloom.wasm           compiled WASM module (exports: memory, fb_ptr, fb_len, render)
index.html           interactive page; fetches bloom.wasm (serve over http)
bloom.html           self-contained page (wasm inlined); double-click to run
bloom_preview.gif    25-frame preview of idle -> bloom -> settle (includes REDΣ)
frame_*.png          representative stills (include REDΣ)
build.sh             regenerates wordmark + wasm + preview + bloom.html
```

## View it

- Easiest: open `bloom.html` (double-click; the WASM is inlined, no server needed).
- Or serve `index.html`: `python3 -m http.server 8080` and open localhost:8080.

Click anywhere on the emblem: a shockwave rings out from the click point and the
hex/ribbons/tiles/gems scale, rotate, and brighten, then settle back. The REDΣ
wordmark stays fixed and centered in front of everything.

## How it works

- Rust → `wasm32-unknown-unknown`. The renderer writes an 800×800 RGBA buffer into
  WASM linear memory and exports `render(t, clickX, clickY, ageSeconds)`.
- The page runs a `requestAnimationFrame` loop, calls `render`, copies the buffer
  into an `ImageData`, and `putImageData` to a canvas.
- The REDΣ wordmark is a pre-rendered RGBA bitmap blitted alpha-over, centered, at
  the end of every `render()` — so it is stationary and present in every frame,
  including the native preview frames that become the GIF/stills.
- The wordmark sits inside a pulsing neon rounded-rect frame (with a bright comet
  traveling the perimeter); a traveling shine sweep brightens the glyph fill, and
  motes drift inside the logo area behind the glyphs — so the logo animates
  (border pulse, shine sweep, drifting motes) while staying centered and legible.
- Bloom = `exp(-age * 2.2)`; a shockwave ring expands from the click point for ~1.1s.

## Rebuild

```
./build.sh
```
(needs `rustc` + `rustup target add wasm32-unknown-unknown`, and `python3` with
`pillow`. The script uses `PY` overridable, default `python3`. It regenerates the
wordmark first, so edit `make_wordmark.py` to change the wordmark.)

## Verified

- Renderer (native harness from the same `renderer.rs`): 25/25 unique frames across
  idle/bloom/settle; visual check confirms dark HUD background, two nested hexagons,
  cyan+gold ribbons, 6 marked tiles, 6 glowing gems, centered and balanced.
- REDΣ wordmark confirmed legible and correctly oriented (not mirrored/duplicated) in
  both the isolated wordmark and the full frame, via image inspection.
- `bloom.wasm` exports `memory/fb_ptr/fb_len/render`; `fb_len` = 800*800*4; the same
  render path returns distinct frames via wasmtime.

Note: this environment could not run a headless browser screenshot (firefox headless
misbehaved), so the interactive page was verified at the WASM/render level and by
code inspection (JS passes `node --check`) rather than a captured browser session.

## Known simplifications

- The wordmark is a rendered DejaVu Serif "REDΣ" (clean, legible), not the exact
  lettering from the original sigil PNG. Swap in the original asset if pixel-perfect
  fidelity is needed.
- Tile "glyphs" are abstract marks (dot / vertical bar / triangle), not the real
  Greek letters from the sigil (Σ Δ Γ Q Λ μ). Swap in real glyphs before using it
  as the final logo.

> Gotcha hit and fixed: writing the wordmark with PIL's `save(".rgba")` silently
> prepended a ~512-byte format header, which made the WASM blit read shifted pixels
> (mirrored, duplicated rows). The generator now writes raw bytes via `tobytes()` and
> asserts the length matches `w*h*4`. Keep it that way.
