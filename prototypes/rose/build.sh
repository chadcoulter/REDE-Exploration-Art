#!/usr/bin/env bash
# Rebuild rose.wasm, the preview GIF/stills, and the self-contained rose.html.
# Needs: rustc with the wasm32-unknown-unknown target, and python3 + pillow.
set -euo pipefail
cd "$(dirname "$0")"
PY="${PY:-python3}"

echo "[1/4] generating text sprite + building WASM renderer..."
"$PY" make_text.py
rustc --target wasm32-unknown-unknown -O --crate-type cdylib renderer.rs -o rose.wasm

echo "[2/4] building native harness and rendering preview frames..."
rustc -O native_harness.rs -o native_harness
./native_harness >/dev/null

echo "[3/4] encoding preview GIF and stills..."
"$PY" - <<'PY'
from PIL import Image
import glob, os
files = sorted(glob.glob('frames/f_*.ppm'))
imgs = [Image.open(f).convert('RGB') for f in files]
imgs[34].save('rose_written.png')   # "I LOVE YOU" fully written (t ~3.7s)
imgs[51].save('rose_fading.png')    # mid-fade (t ~5.6s)
imgs[0].save('rose_preview.gif', save_all=True, append_images=imgs[::2], duration=220, loop=0, optimize=True)
print('  frames:', len(imgs), 'gif bytes:', os.path.getsize('rose_preview.gif'))
PY
rm -rf frames
rm -f native_harness

echo "[4/4] inlining wasm into self-contained rose.html..."
"$PY" - <<'PY'
import base64
b64 = base64.b64encode(open('rose.wasm','rb').read()).decode()
html = open('index.html').read()
inject = '<script>window.ROSE_WASM_B64="' + b64 + '";</script>\n'
assert '<body>' in html
html = html.replace('<body>', '<body>\n' + inject, 1)
open('rose.html','w').write(html)
print('  rose.html bytes:', len(html))
PY

echo "Done."
echo "  - Open rose.html (double-click; works from file://)"
echo "  - Or serve index.html over http:  python3 -m http.server 8080"