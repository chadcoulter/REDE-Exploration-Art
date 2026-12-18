from PIL import Image, ImageDraw, ImageFilter, ImageFont

FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
TEXT = "RED\u03a3"  # RED + Greek sigma
TARGET_W = 620

font = ImageFont.truetype(FONT, 240)
probe = ImageDraw.Draw(Image.new("RGBA", (10, 10)))
bb = probe.textbbox((0, 0), TEXT, font=font, stroke_width=12)
tw, th = bb[2] - bb[0], bb[3] - bb[1]
pad = 70
W, H = tw + pad * 2 + 60, th + pad * 2 + 60
ox, oy = 60 - bb[0], 60 - bb[1]

# soft green glow behind
glow = Image.new("RGBA", (W, H), (0, 0, 0, 0))
ImageDraw.Draw(glow).text((ox, oy), TEXT, font=font, fill=(90, 255, 150, 255),
                         stroke_width=12, stroke_fill=(90, 255, 150, 255))
glow = glow.filter(ImageFilter.GaussianBlur(22))

# crisp wordmark: dark outline + bright neon fill
txt = Image.new("RGBA", (W, H), (0, 0, 0, 0))
ImageDraw.Draw(txt).text((ox, oy), TEXT, font=font, fill=(185, 255, 95, 255),
                        stroke_width=12, stroke_fill=(6, 10, 6, 255))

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
