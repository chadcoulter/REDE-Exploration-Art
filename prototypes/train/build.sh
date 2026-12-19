#!/usr/bin/env bash
# Rebuild train.wasm, the preview GIF/stills, and the self-contained train.html.
# Needs: rustc with the wasm32-unknown-unknown target, and python3 + pillow.
set -euo pipefail
cd "$(dirname "$0")"
PY="${PY:-python3}"

echo "[1/3] building WASM renderer..."
rustc --target wasm32-unknown-unknown -O --crate-type cdylib renderer.rs -o train.wasm

echo "[2/3] building native harness and rendering preview frames..."
rustc -O native_harness.rs -o native_harness
./native_harness >/dev/null

echo "[3/3] encoding preview GIF/stills and inlining wasm into train.html..."
"$PY" - <<'PY'
from PIL import Image
import glob, os
files = sorted(glob.glob('frames/f_*.ppm'))
imgs = [Image.open(f).convert('RGB') for f in files]
imgs[0].save('train_1.png')
imgs[len(imgs)//2].save('train_2.png')
imgs[-1].save('train_3.png')
imgs[0].save('train_preview.gif', save_all=True, append_images=imgs[1:], duration=110, loop=0, optimize=True)
print('  frames:', len(imgs), 'gif bytes:', os.path.getsize('train_preview.gif'))
PY
rm -rf frames
rm -f native_harness

"$PY" - <<'PY'
import base64
b64 = base64.b64encode(open('train.wasm','rb').read()).decode()
html = open('index.html').read()
inject = '<script>window.TRAIN_WASM_B64="' + b64 + '";</script>\n'
assert '<body>' in html
html = html.replace('<body>', '<body>\n' + inject, 1)
open('train.html','w').write(html)
print('  train.html bytes:', len(html))
PY

echo "Done."
echo "  - Open train.html (double-click; works from file://)"
echo "  - Or serve index.html over http:  python3 -m http.server 8080"