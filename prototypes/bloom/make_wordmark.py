import os
from PIL import Image, ImageDraw, ImageFilter, ImageFont

BASE = os.path.dirname(os.path.abspath(__file__))
FONT = os.path.join(BASE, "fonts", "Syne.ttf")  # swap to "Rajdhani-Bold.ttf" for the alternate
TEXT = "RED\u03a3"  # RED + Greek sigma
TARGET_W = 620

NEON = (0, 255, 120)        # green neon outline (the letter stroke)
NEON_HALO = (0, 150, 70)    # softer halo color behind the outline
STROKE = 16                 # crisp neon outline width
GLOW_STROKE = 28            # width used to build the halo

font = ImageFont.truetype(FONT, 240)
try:
    font.set_variation_by_name("Bold")  # variable font: use the bold weight
except Exception:
    pass
probe = ImageDraw.Draw(Image.new("RGBA", (10, 10)))
bb = probe.textbbox((0, 0), TEXT, font=font, stroke_width=GLOW_STROKE)
tw, th = bb[2] - bb[0], bb[3] - bb[1]
pad = 100
W, H = tw + pad * 2, th + pad * 2
ox, oy = 80 - bb[0], 80 - bb[1]

# soft neon halo around the outline (blurred stroke, transparent fill)
glow = Image.new("RGBA", (W, H), (0, 0, 0, 0))
ImageDraw.Draw(glow).text((ox, oy), TEXT, font=font, fill=(0, 0, 0, 0),
                         stroke_width=GLOW_STROKE, stroke_fill=NEON_HALO + (255,))
glow = glow.filter(ImageFilter.GaussianBlur(24))

# crisp wordmark: dark green fill + neon green outline
txt = Image.new("RGBA", (W, H), (0, 0, 0, 0))
ImageDraw.Draw(txt).text((ox, oy), TEXT, font=font, fill=(18, 66, 40, 255),
                        stroke_width=STROKE, stroke_fill=NEON + (255,))

out = Image.alpha_composite(glow, txt)
out = out.crop(out.getbbox())
if out.width > TARGET_W:
    nh = int(out.height * TARGET_W / out.width)
    out = out.resize((TARGET_W, nh), Image.Resampling.LANCZOS)

out.save("wordmark.png")
# write raw RGBA8 tightly (no header) so the WASM blit can read it as a byte slice
with open("wordmark.rgba", "wb") as f:
    f.write(out.tobytes())
assert len(out.tobytes()) == out.width * out.height * 4
with open("wordmark_meta.rs", "w") as f:
    f.write(f"pub static WM_W: usize = {out.width};\n")
    f.write(f"pub static WM_H: usize = {out.height};\n")
print("wordmark:", out.width, "x", out.height)