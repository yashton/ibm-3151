import monobit
from monobit.renderer.sixel import bits_to_sixel

import monobit.renderer.blocks
font, *_ = monobit.load("./unifont-18.0.02.pcf")
def glyph_to_sixels(g):
    m = g.as_matrix()
    for i in range(0, g.height, 6):
        for j in range(0, g.width):
            bits = [m[b-1][j] for b in range(min(i+6, g.height), i, -1)]
            yield bytes(bits_to_sixel(bits), encoding="ascii")
        yield b'/'

def to_drcs(font, char):
    glyph = font.get_glyph(char)
    cropped = glyph.crop(0, 0, 0, 1)
    sixels = b''.join(glyph_to_sixels(cropped))
    return sixels

chars = [chr(i+0x3040) for i in range(0x20, 0x74)]
prefix = b'\x1bP1;1;1{ @'
suffix = b'\x1b\\'
sixels = b';'.join(to_drcs(font, c) for c in chars)
drcs = prefix + sixels + suffix
for i, c in enumerate(chars):
    print(i+1, c)
with open("sixel", "wb") as f:
    f.write(drcs)
