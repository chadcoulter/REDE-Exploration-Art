#!/usr/bin/env bash
# Rebuild bloom.wasm, the preview GIF/stills, and the self-contained bloom.html.
# Needs: rustc with the wasm32-unknown-unknown target, and python3 + pillow.
set -euo pipefail
cd "$(dirname "$0")"
PY="${PY:-python3}"

echo "[1/4] generating wordmark + building WASM renderer..."
"$PY" make_wordmark.py
rustc --target wasm32-unknown-unknown -O --crate-type cdylib renderer.rs -o bloom.wasm

echo "[2/4] building native harness and rendering preview frames..."
rustc -O native_harness.rs -o native_harness
./native_harness >/dev/null

echo "[3/4] encoding preview GIF and stills..."
"$PY" - <<'PY'
from PIL import Image
import glob, os
files = sorted(glob.glob('frames/f_*.ppm'))
imgs = [Image.open(f).convert('RGB') for f in files]
imgs[0].save('frame_idle.png')
imgs[len(imgs)//2].save('frame_bloom.png')
imgs[-1].save('frame_settled.png')
imgs[0].save('bloom_preview.gif', save_all=True, append_images=imgs[1:], duration=110, loop=0)
print('  frames:', len(imgs), 'gif bytes:', os.path.getsize('bloom_preview.gif'))
PY
rm -rf frames
rm -f native_harness

echo "[4/4] inlining wasm into self-contained bloom.html..."
"$PY" - <<'PY'
import base64
b64 = base64.b64encode(open('bloom.wasm','rb').read()).decode()
html = open('index.html').read()
inject = '<script>window.BLOOM_WASM_B64="' + b64 + '";</script>\n'
assert '<body>' in html
html = html.replace('<body>', '<body>\n' + inject, 1)
open('bloom.html','w').write(html)
print('  bloom.html bytes:', len(html))
PY

echo "Done."
echo "  - Open bloom.html (double-click; works from file://)"
echo "  - Or serve index.html over http:  python3 -m http.server 8080"
