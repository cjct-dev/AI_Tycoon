"""Build the embedded Adwaita Sans mask atlas, requires Pillow and the variable font."""
from pathlib import Path
from sys import argv
from PIL import ImageFont

data = bytearray()
for size, weight in [(13, 700), (15, 500), (16, 650), (17, 500), (19, 700),
                     (22, 730), (28, 780), (36, 830), (46, 850), (12, 650)]:
    font = ImageFont.truetype(argv[1], size)
    font.set_variation_by_axes([min(30, max(size, 14)), weight])
    for code in range(32, 127):
        char = chr(code)
        glyph, (x, y) = font.getmask2(char, "L", anchor="ls")
        data.extend([round(font.getlength(char)), x+10, y+size, *glyph.size])
        data.extend(bytes(glyph))
Path("assets/glyphs.bin").write_bytes(data)
