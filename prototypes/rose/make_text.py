# Renders "I LOVE YOU" in a script font (Great Vibes) as a glowing light-pen
# sprite: text.rgba (raw RGBA) + text_meta.rs (TW, TH). The glow is baked in as
# a soft halo in the alpha channel; the renderer reveals it left-to-right and
# fades it out. Build-time only (not shipped to the web).
from PIL import Image, ImageDraw, ImageFont, ImageFilter
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FONT = os.path.join(HERE, "fonts", "GreatVibes-Regular.ttf")
MSG = "I LOVE YOU"
TARGET_W = 560  # display width in the 800px frame


def main():
    font_big = ImageFont.truetype(FONT, 220)
    probe = Image.new("L", (10, 10))
    d = ImageDraw.Draw(probe)
    bb = d.textbbox((0, 0), MSG, font=font_big)
    w, h = bb[2] - bb[0], bb[3] - bb[1]
    scale = TARGET_W / w
    size = max(1, int(220 * scale))
    font = ImageFont.truetype(FONT, size)

    # text mask (white on black), cropped to ink + a little padding
    pad = 24
    tmp = Image.new("L", (w + pad * 2, h + pad * 2), 0)
    dr = ImageDraw.Draw(tmp)
    dr.text((pad - bb[0], pad - bb[1]), MSG, font=font, fill=255)
    bbox = tmp.getbbox()
    mask = tmp.crop(bbox) if bbox else tmp
    mw, mh = mask.size

    # glow: blurred copy added to alpha -> soft white halo (light-pen look)
    glow = mask.filter(ImageFilter.GaussianBlur(16))
    alpha = Image.new("L", (mw, mh), 0)
    ap, mp, gp = alpha.load(), mask.load(), glow.load()
    for y in range(mh):
        for x in range(mw):
            ap[x, y] = min(255, mp[x, y] + int(gp[x, y] * 0.55))

    rgba = Image.new("RGBA", (mw, mh), (0, 0, 0, 0))
    rp = rgba.load()
    for y in range(mh):
        for x in range(mw):
            rp[x, y] = (255, 252, 238, ap[x, y])  # warm-white light pen

    with open(os.path.join(HERE, "text.rgba"), "wb") as f:
        f.write(rgba.tobytes())  # raw RGBA bytes (no header)
    with open(os.path.join(HERE, "text_meta.rs"), "w") as f:
        f.write(f"pub const TW: usize = {mw};\npub const TH: usize = {mh};\n")
    print(f"text sprite: {mw}x{mh} (target width {TARGET_W})")


if __name__ == "__main__":
    main()