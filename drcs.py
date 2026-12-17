import monobit

font, *_ = monobit.load("./unifont-18.0.02.pcf")

def glyph_to_sixels(g):
    m = g.as_matrix()
    def sixel_slice(i, j):
        bits = [m[b-1][j] for b in range(min(i+6, g.height), i, -1)]
        bin = ''.join(str(int(bit)) for bit in bits)
        return ord('?') + int(bin, base=2)
    def sixel_row(i):
        return bytes(sixel_slice(i, j) for j in range(0, g.width))
    return b'/'.join(sixel_row(i) for i in range(0, g.height, 6))

def to_drcs(font, char):
    glyph = font.get_glyph(char)
    if glyph.width == 16:
        cropped = glyph.crop(4, 0, 4, glyph.height - 15)
    else:
        cropped = glyph.crop(0, 0, 0, glyph.height - 15)
    sixels = glyph_to_sixels(cropped)
    return sixels

chars = [chr(i + 0x0160) for i in range(0, 54)]
font_id = b' @'
prefix = b'\x1bP1;1;1{'
suffix = b'\x1b\\'
sixels = b';'.join(to_drcs(font, c) for c in chars)
drcs = prefix + font_id + sixels + suffix
for i, c in enumerate(chars):
    glyph = font.get_glyph(c)
    print(i+1, c, hex(ord(c)), glyph.width, glyph.height)
with open("sixel", "wb") as f:
    f.write(drcs)
