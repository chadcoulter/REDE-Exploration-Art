# Renders script sprites (Great Vibes) as glowing light-pen images:
#   text.rgba  / text_meta.rs   -> "I LOVE YOU" (animated: write / hold / fade / loop)
#   text2.rgba / text2_meta.rs  -> "To Debra:" (static caption, always visible)
# Build-time only (not shipped to the web).
from PIL import Image, ImageDraw, ImageFont, ImageFilter
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FONT = os.path.join(HERE, "fonts", "GreatVibes-Regular.ttf")


def render(msg, target_w):
    font_big = ImageFont.truetype(FONT, 220)
    probe = Image.new("L", (10, 10))
    d = ImageDraw.Draw(probe)
    bb = d.textbbox((0, 0), msg, font=font_big)
    w, h = bb[2] - bb[0], bb[3] - bb[1]
    scale = target_w / w
    size = max(1, int(220 * scale))
    font = ImageFont.truetype(FONT, size)

    # text mask (white on black), cropped to ink + a little padding
    pad = 24
    tmp = Image.new("L", (w + pad * 2, h + pad * 2), 0)
    dr = ImageDraw.Draw(tmp)
    dr.text((pad - bb[0], pad - bb[1]), msg, font=font, fill=255)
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
    return rgba, mw, mh


def save(tag, rgba, mw, mh, cw, ch):
    with open(os.path.join(HERE, tag + ".rgba"), "wb") as f:
        f.write(rgba.tobytes())  # raw RGBA bytes (no header)
    with open(os.path.join(HERE, tag + "_meta.rs"), "w") as f:
        f.write(f"pub const {cw}: usize = {mw};\npub const {ch}: usize = {mh};\n")
    print(f"{tag} sprite: {mw}x{mh}")


def main():
    rgba, mw, mh = render("I LOVE YOU", 560)
    save("text", rgba, mw, mh, "TW", "TH")
    rgba2, mw2, mh2 = render("To Debra:", 420)
    save("text2", rgba2, mw2, mh2, "TW2", "TH2")


if __name__ == "__main__":
    main()