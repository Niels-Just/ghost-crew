"""Colour the grey renders in ink blue, trim them, and write them to assets/. Needs Pillow.

    python3 art/colour.py

Also writes src/bosun/art.rs: how large the bosun is and where his hand sits, so that he hangs exactly by it.
"""

from pathlib import Path

from PIL import Image, ImageChops, ImageFilter, ImageOps

HERE = Path(__file__).resolve().parent
RAW, ASSETS = HERE / 'raw', HERE.parent / 'assets'
NIGHT, INK, PALE = (
    '#0b0e1a',
    '#1f56aa',
    '#a9d6ff',
)  # darkest, middle and lightest; nothing is whiter than PALE
BOSUN_POINTS = 75  # width on screen of the bosun hanging quietly


def ink(name, gain=0.88):
    """A render in blue."""
    im = Image.open(RAW / f'{name}.png').convert('RGBA')
    grey = im.convert('L').point(lambda v: min(255, int(v * gain)))
    blue = ImageOps.colorize(grey, NIGHT, PALE, mid=INK, midpoint=125).convert('RGBA')
    blue.putalpha(im.getchannel('A'))
    return blue


def glow(im, radius, strength):
    """A soft light around the picture: a tight one and a wide, weaker one."""
    alpha = im.getchannel('A')
    near = alpha.filter(ImageFilter.GaussianBlur(radius)).point(lambda v: int(v * strength))
    far = alpha.filter(ImageFilter.GaussianBlur(radius * 2.6)).point(lambda v: int(v * strength * 0.55))
    out = Image.new('RGBA', im.size, INK)
    out.putalpha(ImageChops.lighter(near, far))
    out.alpha_composite(im)
    return out


def save(im, name):
    im.save(ASSETS / f'{name}.png')


def middle_of_hand(im):
    """The centre of his raised, closed hand: the top left part of the picture."""
    left, top, _, _ = im.getchannel('A').getbbox()
    solid = im.getchannel('A').crop((0, top, left + 90, top + 72)).point(lambda v: 255 if v > 128 else 0)
    px = solid.load()
    inside = [(x, y) for y in range(solid.height) for x in range(solid.width) if px[x, y]]
    return sum(x for x, _ in inside) / len(inside), top + sum(y for _, y in inside) / len(inside)


def bosun():
    """All five pictures share one frame, so that he does not jump when they change."""
    names = dict(hang='hanger', kick_0='kick_0', kick_1='kick_1', kick_2='kick_2', kick_3='kick_3')
    pictures = {new: ink(raw) for raw, new in names.items()}
    boxes = [p.getchannel('A').getbbox() for p in pictures.values()]
    hx, hy = middle_of_hand(pictures['hanger'])
    x0, y0 = min(min(b[0] for b in boxes), int(hx) - 4), min(min(b[1] for b in boxes), int(hy) - 4)
    x1, y1 = max(b[2] for b in boxes), max(b[3] for b in boxes)
    quiet = 300
    margin = 15
    k = quiet / (boxes[0][2] - boxes[0][0])  # four pixels to the point
    size = (round((x1 - x0) * k), round((y1 - y0) * k))
    w, h = size[0] + 2 * margin, size[1] + 2 * margin
    for name, p in pictures.items():
        out = Image.new('RGBA', (w, h))
        out.paste(p.crop((x0, y0, x1, y1)).resize(size, Image.LANCZOS), (margin, margin))
        save(glow(out, 5, 0.45), name)
    width = w * BOSUN_POINTS / quiet
    grip = ((margin + (hx - x0) * k) / w, 1 - (margin + (hy - y0) * k) / h)
    (
        HERE.parent / 'src/bosun/art.rs'
    ).write_text(f"""//! Written by art/colour.py together with the pictures; do not edit by hand.

/// Size of the bosun's pictures, in points.
pub const SIZE: (f64, f64) = ({width:.3f}, {width * h / w:.3f});
/// The middle of his gripping hand, as a share of the picture from its bottom left corner.
pub const GRIP: (f64, f64) = ({grip[0]:.3f}, {grip[1]:.3f});
""")


def captain():
    for name in [f'head_{n}' for n in ('calm', 'busy', 'storm', 'closed', 'left', 'right')] + [
        f'hands_{i}' for i in range(3)
    ]:
        save(glow(ink(name), 7, 0.3).resize((496, 434), Image.LANCZOS), name)


def ship():
    """Cropped to a square with her keel on the bottom edge."""
    im = glow(ink('ship', 0.8), 9, 0.6)
    box = im.getchannel('A').point(lambda v: 255 if v > 90 else 0).getbbox()
    im = im.crop(box)
    side = max(im.size)
    out = Image.new('RGBA', (side, side))
    out.paste(im, ((side - im.width) // 2, side - im.height))
    save(out.resize((256, 256), Image.LANCZOS), 'ship')


if __name__ == '__main__':
    bosun()
    captain()
    ship()
