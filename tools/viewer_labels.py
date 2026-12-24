"""Regenerate the viewer's grayscale coverage masks with Pillow and Cantarell Regular.

Run manually after changing MASKS. The font is Cantarell Regular (OFL-1.1). Pillow and the font
are needed only to regenerate the atlas. The icons use the same coordinate system as the text.
"""
from ast import literal_eval
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

BIN = Path(__file__).resolve().parents[1] / "src" / "bin"
source = (BIN / "standpoint-viewer.rs").read_text()
rows = literal_eval(source.split("const MASKS: &[(&str, u16)] = &", 1)[1].split(";", 1)[0])
sizes = (16, 20, 32, 64)
atlas = Image.new("L", (4 * max(w for _, w in rows), sum(sizes) * len(rows)))


def icon(draw, name, scale):
    def line(points):
        draw.line([(round(x * scale), round(y * scale)) for x, y in points],
                  fill=255, width=round(1.2 * scale), joint="curve")

    def box(*coords):
        return tuple(round(n * scale) for n in coords)

    if name == "@eye":
        line([(2, 8), (4.5, 5), (6.2, 3.9), (8, 3.5), (9.8, 3.9), (11.5, 5),
              (14, 8), (11.5, 11), (9.8, 12.1), (8, 12.5), (6.2, 12.1), (4.5, 11), (2, 8)])
        draw.ellipse(box(6, 6, 10, 10), outline=255, width=round(1.1 * scale))
    elif name == "@pointer":
        line([(6.5, 13), (3.5, 13), (3, 12.5), (3, 3.5), (3.5, 3), (12.5, 3),
              (13, 3.5), (13, 6)])
        line([(7.2, 7.3), (14, 9.2), (11, 10.8), (9.4, 14), (7.2, 7.3)])
    else:
        raise ValueError(name)


top = 0
for height in sizes:
    scale = height / 2
    for label, width in rows:
        mask = Image.new("L", (int(width * scale), 8 * height))
        draw = ImageDraw.Draw(mask)
        if label.startswith("@"):
            icon(draw, label, scale)
        else:
            hint = label.startswith("Ctrl")
            font = ImageFont.truetype("/usr/share/fonts/opentype/cantarell/Cantarell-Regular.otf", round((11.5 if hint else 14) * scale))
            draw.text((mask.width // 2, round((12 if hint else 11.5) * scale)),
                      label, fill=255, font=font, anchor="ms")
        left, upper, right, lower = mask.getbbox()
        assert 0 < left < right < mask.width and 0 < upper < lower < mask.height, label
        atlas.paste(mask.resize((width * height // 16, height), Image.Resampling.LANCZOS), (0, top))
        top += height
atlas.save(BIN / "viewer-labels.png", optimize=True)
