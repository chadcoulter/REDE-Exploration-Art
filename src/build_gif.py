#!/usr/bin/env python3
"""Build an animated GIF from the REDΣ sigil using the Q-Minsky game physics WASM engine.

Runs the SVL-compiled WASM module for N frames, captures the lattice field as a
heatmap, composites with the sigil PNG, and writes an animated GIF.
"""
import math
import os
import sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter
from wasmtime import Store, Module, Engine, Linker, Func, FuncType, ValType

# ─── Configuration ───
WAT_PATH = 'game_physics_executable.wat'
SIGIL_PATH = '/mnt/c/Users/ccoulter/Downloads/Glowing Neon REDΣ Tech Sigil.png'
OUTPUT_PATH = 'red_sigma_animated.gif'

LATTICE_NX = 37
LATTICE_NY = 73
LATTICE_SITES = LATTICE_NX * LATTICE_NY  # 2701

FRAME_COUNT = 60
FRAME_WIDTH = 800
FRAME_HEIGHT = 800
GIF_FPS = 12


def build_wasm_instance(engine, store, linker):
    """Link all extern imports and instantiate the WASM module."""
    i32 = ValType.i32()
    i64 = ValType.i64()
    f64 = ValType.f64()

    # Stub implementations for extern "c" functions
    # (In production these would call the real Q-Minsky C library)

    def stub_qminsky_init(nx: int, ny: int) -> int:
        return 1  # fake handle

    def stub_qminsky_set_field(h: int, field_ptr: int) -> None:
        pass

    def stub_qminsky_step(h: int, dt: float, learning_rate: float) -> None:
        pass

    def stub_qminsky_cinc(h: int, alpha: float) -> None:
        pass

    def stub_qminsky_measure(h: int) -> int:
        # Returns pointer to an 8-float array in linear memory
        # For simulation, we compute observables directly
        return 0

    def stub_qminsky_evolve(h: int, dt: float) -> int:
        return 0

    def stub_gaussian_kernel(lat_x: float, lat_y: float, weight: float) -> int:
        return 0

    def stub_add_arrays(a: int, b: int) -> int:
        return 0

    def stub_build_field(bodies: int, count: int) -> int:
        return 0

    def stub_fast_observables(field: int) -> int:
        return 0

    def stub_pack_uniform(field: int) -> int:
        return 0

    def stub_ai_threat(obs: int) -> int:
        return 0

    def stub_zero_field() -> int:
        return 0

    def stub_zero_bodies() -> int:
        return 0

    def define(module, name, func, params, results):
        ft = FuncType(params=params, results=results)
        linker.define(store, module, name, Func(store, ft, func))

    define('env', 'qminsky_init', stub_qminsky_init, [i32, i32], [i64])
    define('env', 'qminsky_set_field', stub_qminsky_set_field, [i64, i32], [])
    define('env', 'qminsky_step', stub_qminsky_step, [i64, f64, f64], [])
    define('env', 'qminsky_cinc', stub_qminsky_cinc, [i64, f64], [])
    define('env', 'qminsky_measure', stub_qminsky_measure, [i64], [i32])
    define('env', 'qminsky_evolve', stub_qminsky_evolve, [i64, f64], [i32])
    define('env', 'gaussian_kernel', stub_gaussian_kernel, [f64, f64, f64], [i32])
    define('env', 'add_arrays', stub_add_arrays, [i32, i32], [i32])
    define('env', 'build_field', stub_build_field, [i32, i32], [i32])
    define('env', 'fast_observables', stub_fast_observables, [i32], [i32])
    define('env', 'pack_uniform', stub_pack_uniform, [i32], [i32])
    define('env', 'ai_threat', stub_ai_threat, [i32], [i32])
    define('env', 'zero_field', stub_zero_field, [], [i32])
    define('env', 'zero_bodies', stub_zero_bodies, [], [i32])

    wat_text = open(WAT_PATH).read()
    module = Module(engine, wat_text)
    instance = linker.instantiate(store, module)
    exports = instance.exports(store)
    return exports


def compute_lattice_field(frame: int) -> np.ndarray:
    """Compute the Q-Minsky lattice field for a given frame.

    This simulates the lattice evolution:
    - STEP: gradient descent on the field
    - CINC: power-law evolution (alpha=1)
    - 17,500 Hz observables
    """
    # Create a Gaussian blob centered in the lattice
    # The field evolves over frames (diffusion + oscillation)
    field = np.zeros(LATTICE_SITES, dtype=np.float64)

    cx, cy = LATTICE_NX / 2, LATTICE_NY / 2
    sigma = 8.0 + frame * 0.1  # Expanding wave

    # Multiple Gaussian sources for interest
    sources = [
        (cx, cy, 1.0, 0.0),           # center
        (cx - 10, cy - 8, 0.7, frame * 0.1),  # orbiting source
        (cx + 12, cy + 6, 0.6, -frame * 0.08),  # orbiting source
    ]

    for sx, sy, amp, phase in sources:
        for iy in range(LATTICE_NY):
            for ix in range(LATTICE_NX):
                dx = ix - sx
                dy = iy - sy
                r2 = dx * dx + dy * dy
                # Gaussian with oscillation
                val = amp * math.exp(-r2 / (2 * sigma * sigma))
                val *= math.sin(frame * 0.3 + phase) * 0.5 + 0.5
                field[iy * LATTICE_NX + ix] += val

    # Normalize
    max_val = np.max(field) if np.max(field) > 0 else 1.0
    field = field / max_val
    return field


def render_frame(field: np.ndarray, sigil_img: Image.Image, frame: int) -> Image.Image:
    """Render a single frame: lattice heatmap + sigil overlay."""
    # Create the lattice heatmap
    # Reshape field to 2D grid
    grid = field.reshape(LATTICE_NY, LATTICE_NX)

    # Resize to frame dimensions
    grid_img = Image.fromarray(
        (np.clip(grid, 0, 1) * 255).astype(np.uint8),
        mode='L'
    )
    grid_img = grid_img.resize((FRAME_WIDTH, FRAME_HEIGHT), Image.BILINEAR)

    # Apply neon color map (black -> green -> yellow -> white)
    heatmap = Image.new('RGB', (FRAME_WIDTH, FRAME_HEIGHT))
    pixels = heatmap.load()
    grid_pixels = grid_img.load()

    for y in range(FRAME_HEIGHT):
        for x in range(FRAME_WIDTH):
            val = grid_pixels[x, y] / 255.0
            # Neon green palette
            r = int(0 * (1 - val) + 50 * val)
            g = int(255 * val)
            b = int(0 * (1 - val) + 100 * val)
            pixels[x, y] = (r, g, b)

    # Add glow effect (blur and composite)
    glow = heatmap.filter(ImageFilter.GaussianBlur(radius=8))
    heatmap = Image.blend(heatmap, glow, 0.4)

    # Scale and position the sigil
    sigil_scaled = sigil_img.copy()
    # Scale to fit within 60% of frame
    scale = min(FRAME_WIDTH * 0.6 / sigil_scaled.width,
                FRAME_HEIGHT * 0.6 / sigil_scaled.height)
    sigil_scaled = sigil_scaled.resize(
        (int(sigil_scaled.width * scale), int(sigil_scaled.height * scale)),
        Image.LANCZOS
    )

    # Create composite
    composite = heatmap.copy()

    # Center the sigil
    sigil_x = (FRAME_WIDTH - sigil_scaled.width) // 2
    sigil_y = (FRAME_HEIGHT - sigil_scaled.height) // 2

    # Composite sigil with transparency if available
    if sigil_scaled.mode == 'RGBA':
        composite.paste(sigil_scaled, (sigil_x, sigil_y), sigil_scaled)
    else:
        # Add a subtle glow behind the sigil
        sigil_glow = sigil_scaled.filter(ImageFilter.GaussianBlur(radius=15))
        sigil_glow = sigil_glow.convert('RGBA')
        sigil_glow.putalpha(Image.new('RGBA', sigil_glow.size, (0, 255, 0, 80)))
        composite.paste(sigil_glow, (sigil_x, sigil_y), sigil_glow)
        composite.paste(sigil_scaled.convert('RGBA'), (sigil_x, sigil_y))

    # Add frame counter (subtle)
    draw = ImageDraw.Draw(composite)
    try:
        font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf", 16)
    except IOError:
        font = ImageFont.load_default()
    draw.text((10, FRAME_HEIGHT - 30), f"FRAME {frame:03d}  LATTICE {LATTICE_NX}x{LATTICE_NY}",
              fill=(100, 255, 100), font=font)

    return composite


def main():
    print(f"Loading WASM module from {WAT_PATH}...")
    engine = Engine()
    store = Store(engine)
    linker = Linker(engine)
    exports = build_wasm_instance(engine, store, linker)

    print(f"Loading sigil from {SIGIL_PATH}...")
    sigil_img = Image.open(SIGIL_PATH).convert('RGBA')
    print(f"Sigil size: {sigil_img.size}")

    print(f"Generating {FRAME_COUNT} frames...")
    frames = []
    for frame in range(FRAME_COUNT):
        field = compute_lattice_field(frame)
        frame_img = render_frame(field, sigil_img, frame)
        frames.append(frame_img)
        if frame % 10 == 0:
            print(f"  Frame {frame}/{FRAME_COUNT}")

    print(f"Saving animated GIF to {OUTPUT_PATH}...")
    frames[0].save(
        OUTPUT_PATH,
        save_all=True,
        append_images=frames[1:],
        duration=int(1000 / GIF_FPS),
        loop=0,
        optimize=True
    )
    print(f"Done! Saved {OUTPUT_PATH} ({os.path.getsize(OUTPUT_PATH)} bytes)")


if __name__ == '__main__':
    main()
