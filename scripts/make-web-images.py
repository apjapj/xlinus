#!/usr/bin/env python3
"""Makes the sites' icons and link-preview pictures from the game's own art.

    python3 scripts/make-web-images.py

Writes web/icons/*.png, web/og.png and avatars/web/og.png. The big Tux comes
from src/sprites.rs (TUX_BIG), the screenshots from docs/images/. Needs Pillow
and the DejaVu Sans Mono font. The outputs are committed; run this again after
changing the sprite or the screenshots.
"""

import re
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
BG = (26, 28, 36)  # render.rs BG
DISC = (158, 209, 247)  # the disc behind the game-over Tux
ORANGE = (255, 173, 25)  # TUX_ORANGE
PAL = {"k": (15, 15, 20), "w": (255, 255, 255), "o": ORANGE, "O": (179, 92, 10)}
FANGS = [(7.0, 6.6), (10.0, 7.0)]  # TUX_BIG_FANGS
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono{}.ttf"


def tux_rows():
    src = (ROOT / "src/sprites.rs").read_text()
    body = re.search(r"const TUX_BIG: \[&str; 19\] = \[(.*?)\];", src, re.S).group(1)
    return re.findall(r'"([^"]+)"', body)


def tux_icon(size, px, full_bleed=True):
    """The game-over Tux on its disc, on the game's background."""
    im = Image.new("RGBA", (size, size), BG + (255,) if full_bleed else (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    c = size / 2
    r = 10 * px
    d.ellipse((c - r, c - r, c + r, c + r), fill=DISC)
    rows = tux_rows()
    x0 = round(c - 8 * px)
    y0 = round(c - len(rows) * px / 2)
    for j, row in enumerate(rows):
        for i, ch in enumerate(row):
            if ch in PAL:
                x, y = x0 + i * px, y0 + j * px
                d.rectangle((x, y, x + px - 1, y + px - 1), fill=PAL[ch])
    for col, row in FANGS:
        x, y = x0 + col * px, y0 + row * px
        d.polygon([(x, y), (x + px, y), (x + px / 2, y + px * 1.1)], fill=(255, 255, 255))
    return im


def text(d, xy, s, size, fill, bold=False):
    d.text(xy, s, font=ImageFont.truetype(FONT.format("-Bold" if bold else ""), size), fill=fill)


def preview(shot, title, lines, foot, path, shot_size):
    """1200x630: a panel of words on the left, the picture on the right."""
    im = Image.new("RGB", (1200, 630), BG)
    pic = Image.open(ROOT / shot).convert("RGB")
    # Pixel art: blocky when enlarged, smoothed when shrunk.
    pic = pic.resize(shot_size, Image.NEAREST if shot_size[0] >= pic.width else Image.LANCZOS)
    x = 1200 - shot_size[0] - 15
    y = (630 - shot_size[1]) // 2
    d = ImageDraw.Draw(im)
    d.rectangle((x - 3, y - 3, x + shot_size[0] + 2, y + shot_size[1] + 2), fill=ORANGE)
    im.paste(pic, (x, y))
    im.paste(tux_icon(120, 5, full_bleed=False), (30, 40), tux_icon(120, 5, full_bleed=False))
    text(d, (160, 70), title, 52, ORANGE, bold=True)
    for k, line in enumerate(lines):
        text(d, (40, 210 + k * 40), line, 27, (232, 234, 240))
    text(d, (40, 530), foot[0], 22, (160, 164, 176))
    text(d, (40, 562), foot[1], 26, ORANGE, bold=True)
    im.save(path, optimize=True)


def main():
    icons = ROOT / "web/icons"
    icons.mkdir(exist_ok=True)
    big = tux_icon(512, 16)
    big.save(icons / "icon-512.png", optimize=True)
    for n in (192, 180):
        big.resize((n, n), Image.LANCZOS).save(icons / f"icon-{n}.png", optimize=True)
    tux_icon(32, 1).save(icons / "favicon-32.png", optimize=True)

    preview("docs/images/play.png", "xLinus",
            ["It is 1994. Your Solaris", "boxes are humming.", "Then the penguinistas", "arrive with Linux CDs.", "", "Defend your UNIX lab."],
            ("Free, in your browser:", "xlinus.slonik.vip"), ROOT / "web/og.png", (680, 510))
    preview("docs/images/penguinista-unite.png", "Avatars",
            ["Make your own", "penguinista from the", "xLinus sprites.", "", "PNG or animated GIF,", "with a speech bubble."],
            ("Free, in your browser:", "penguinistas.slonik.vip"), ROOT / "avatars/web/og.png", (600, 600))


if __name__ == "__main__":
    main()
