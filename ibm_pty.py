import os
import sys
import pty

unicode_to_ibm = {
    0x00A5:     0xA3, #         YEN SIGN
    0x25A1:     0xA4, #         WHITE SQUARE
    0x25A3:     0xA5, #         WHITE SQUARE CONTAINING BLACK SMALL SQUARE
    0x274C:     0xA6, #         CROSS MARK
    0x2070:     0xB0, #         SUPERSCRIPT ZERO
    0x00B9:     0xB1, #         SUPERSCRIPT ONE
    0x00B2:     0xB2, #         SUPERSCRIPT TWO
    0x00B3:     0xB3, #         SUPERSCRIPT THREE
    0x2074:     0xB4, #         SUPERSCRIPT FOUR
    0x2075:     0xB5, #         SUPERSCRIPT FIVE
    0x2076:     0xB6, #         SUPERSCRIPT SIX
    0x2077:     0xB7, #         SUPERSCRIPT SEVEN
    0x2078:     0xB8, #         SUPERSCRIPT EIGHT
    0x2079:     0xB9, #         SUPERSCRIPT NINE
    0x25B8:     0xBC, #         BLACK RIGHT-POINTING SMALL TRIANGLE
    0x25C2:     0xBD, #         BLACK LEFT-POINTING SMALL TRIANGLE
    0x25B2:     0xBE, #         BLACK UP-POINTING TRIANGLE
    0x25BC:     0xBF, #         BLACK DOWN-POINTING TRIANGLE
    0x2508:     0xC0, #         BOX DRAWINGS LIGHT QUADRUPLE DASH HORIZONTAL
    0x21E5:     0xC1, #         RIGHTWARDS ARROW TO BAR
    0xE0C2:     0xC2, #
    0x25B4:     0xC3, #         BLACK UP-POINTING SMALL TRIANGLE
    0xE0C4:     0xC4, #
    0x21B5:     0xC5, #         DOWNWARDS ARROW WITH CORNER LEFTWARDS
    0x27E6:     0xC6, #         MATHEMATICAL LEFT WHITE SQUARE BRACKET
    0x27E7:     0xC7, #         MATHEMATICAL RIGHT WHITE SQUARE BRACKET
    0x237F:     0xC8, #         VERTICAL LINE WITH MIDDLE DOT
    0xE0C9:     0xC9, #
    0x2973:     0xCA, #         LEFTWARDS ARROW ABOVE TILDE OPERATOR
    0x21B4:     0xCB, #         RIGHTWARDS ARROW WITH CORNER DOWNWARDS
    0xE0CC:     0xCC, #
    0xE0CD:     0xCD, #
    0x2022:     0xCE, #         BULLET
    0x27EA:     0xCF, #         MATHEMATICAL LEFT DOUBLE ANGLE BRACKET
    0x27EB:     0xD0, #         MATHEMATICAL RIGHT DOUBLE ANGLE BRACKET
    0x2B07:     0xD1, #         DOWNWARDS BLACK ARROW
    0x2B06:     0xD2, #         UPWARDS BLACK ARROW
    0x25BE:     0xD3, #         BLACK DOWN-POINTING SMALL TRIANGLE
    0x0E3F:     0xD4, #         THAI CURRENCY SYMBOL BAHT
    0x20AC:     0xD5, #         EURO SIGN
    0x25B6:     0xD7, #         BLACK RIGHT-POINTING TRIANGLE
    0x25E2:     0xD8, #         BLACK LOWER RIGHT TRIANGLE
    0x2021:     0xD9, #         DOUBLE DAGGER
    0x00A4:     0xDA, #         CURRENCY SIGN
    0x00B1:     0xDB, #         PLUS-MINUS SIGN
    0x2B95:     0xDC, #         RIGHTWARDS BLACK ARROW
    0x2B05:     0xDE, #         LEFTWARDS BLACK ARROW
    0x25AE:     0xDF, #         BLACK VERTICAL RECTANGLE
    0x2080:     0xE0, #         SUBSCRIPT ZERO
    0x2081:     0xE1, #         SUBSCRIPT ONE
    0x2082:     0xE2, #         SUBSCRIPT TWO
    0x2083:     0xE3, #         SUBSCRIPT THREE
    0x2084:     0xE4, #         SUBSCRIPT FOUR
    0x2085:     0xE5, #         SUBSCRIPT FIVE
    0x2086:     0xE6, #         SUBSCRIPT SIX
    0x2087:     0xE7, #         SUBSCRIPT SEVEN
    0x2088:     0xE8, #         SUBSCRIPT EIGHT
    0x2089:     0xE9, #         SUBSCRIPT NINE
    0x2518:     0xEA, #         BOX DRAWINGS LIGHT UP AND LEFT
    0x2510:     0xEB, #         BOX DRAWINGS LIGHT DOWN AND LEFT
    0x250C:     0xEC, #         BOX DRAWINGS LIGHT DOWN AND RIGHT
    0x2514:     0xED, #         BOX DRAWINGS LIGHT UP AND RIGHT
    0x253C:     0xEE, #         BOX DRAWINGS LIGHT VERTICAL AND HORIZONTAL
    0x258C:     0xEF, #         LEFT HALF BLOCK
    0x2590:     0xF0, #         RIGHT HALF BLOCK
    0x2500:     0xF1, #         BOX DRAWINGS LIGHT HORIZONTAL
    0x2584:     0xF2, #         LOWER HALF BLOCK
    0x2580:     0xF3, #         UPPER HALF BLOCK
    0x251C:     0xF4, #         BOX DRAWINGS LIGHT VERTICAL AND RIGHT
    0x2524:     0xF5, #         BOX DRAWINGS LIGHT VERTICAL AND LEFT
    0x2534:     0xF6, #         BOX DRAWINGS LIGHT UP AND HORIZONTAL
    0x252C:     0xF7, #         BOX DRAWINGS LIGHT DOWN AND HORIZONTAL
    0x2502:     0xF8, #         BOX DRAWINGS LIGHT VERTICAL
    0x256E:     0xFA, #         BOX DRAWINGS LIGHT ARC DOWN AND LEFT
    0x256F:     0xFB, #         BOX DRAWINGS LIGHT ARC UP AND LEFT
    0x2570:     0xFC, #         BOX DRAWINGS LIGHT ARC UP AND RIGHT
    0x256D:     0xFD, #         BOX DRAWINGS LIGHT ARC DOWN AND RIGHT
    0x2588:     0xFE, #         FULL BLOCK
}

ibm_to_unicode = {
    0xA3:     0x00A5, #         YEN SIGN
    0xA4:     0x25A1, #         WHITE SQUARE
    0xA5:     0x25A3, #         WHITE SQUARE CONTAINING BLACK SMALL SQUARE
    0xA6:     0x274C, #         MULTIPLICATION SIGN
    0xB0:     0x2070, #         SUPERSCRIPT ZERO
    0xB1:     0x00B9, #         SUPERSCRIPT ONE
    0xB2:     0x00B2, #         SUPERSCRIPT TWO
    0xB3:     0x00B3, #         SUPERSCRIPT THREE
    0xB4:     0x2074, #         SUPERSCRIPT FOUR
    0xB5:     0x2075, #         SUPERSCRIPT FIVE
    0xB6:     0x2076, #         SUPERSCRIPT SIX
    0xB7:     0x2077, #         SUPERSCRIPT SEVEN
    0xB8:     0x2078, #         SUPERSCRIPT EIGHT
    0xB9:     0x2079, #         SUPERSCRIPT NINE
    0xBC:     0x25B8, #         BLACK RIGHT-POINTING SMALL TRIANGLE
    0xBD:     0x25C2, #         BLACK LEFT-POINTING SMALL TRIANGLE
    0xBE:     0x25B2, #         BLACK UP-POINTING TRIANGLE
    0xBF:     0x25BC, #         BLACK DOWN-POINTING TRIANGLE
    0xC0:     0x2508, #         BOX DRAWINGS LIGHT QUADRUPLE DASH HORIZONTAL
    0xC1:     0x21E5, #         RIGHTWARDS ARROW TO BAR
    0xC2:     0xE0C2, #
    0xC3:     0x25B4, #         BLACK UP-POINTING SMALL TRIANGLE
    0xC4:     0xE0C4, #
    0xC5:     0x21B5, #         DOWNWARDS ARROW WITH CORNER LEFTWARDS
    0xC6:     0x27E6, #         MATHEMATICAL LEFT WHITE SQUARE BRACKET
    0xC7:     0x27E7, #         MATHEMATICAL RIGHT WHITE SQUARE BRACKET
    0xC8:     0x237F, #         VERTICAL LINE WITH MIDDLE DOT
    0xC9:     0xE0C9, #
    0xCA:     0x2973, #         LEFTWARDS ARROW ABOVE TILDE OPERATOR
    0xCB:     0x21B4, #         RIGHTWARDS ARROW WITH CORNER DOWNWARDS
    0xCC:     0xE0CC, #
    0xCD:     0xE0CD, #
    0xCE:     0x2022, #         BULLET
    0xCF:     0x27EA, #         MATHEMATICAL LEFT DOUBLE ANGLE BRACKET
    0xD0:     0x27EB, #         MATHEMATICAL RIGHT DOUBLE ANGLE BRACKET
    0xD1:     0x2B07, #         DOWNWARDS BLACK ARROW
    0xD2:     0x2B06, #         UPWARDS BLACK ARROW
    0xD3:     0x25BE, #         BLACK DOWN-POINTING SMALL TRIANGLE
    0xD4:     0x0E3F, #         THAI CURRENCY SYMBOL BAHT
    0xD5:     0x20AC, #         EURO SIGN
    0xD7:     0x25B6, #         BLACK RIGHT-POINTING TRIANGLE
    0xD8:     0x25E2, #         BLACK LOWER RIGHT TRIANGLE
    0xD9:     0x2021, #         DOUBLE DAGGER
    0xDA:     0x00A4, #         CURRENCY SIGN
    0xDB:     0x00B1, #         PLUS-MINUS SIGN
    0xDC:     0x2B95, #         RIGHTWARDS BLACK ARROW
    0xDE:     0x2B05, #         LEFTWARDS BLACK ARROW
    0xDF:     0x25AE, #         BLACK VERTICAL RECTANGLE
    0xE0:     0x2080, #         SUBSCRIPT ZERO
    0xE1:     0x2081, #         SUBSCRIPT ONE
    0xE2:     0x2082, #         SUBSCRIPT TWO
    0xE3:     0x2083, #         SUBSCRIPT THREE
    0xE4:     0x2084, #         SUBSCRIPT FOUR
    0xE5:     0x2085, #         SUBSCRIPT FIVE
    0xE6:     0x2086, #         SUBSCRIPT SIX
    0xE7:     0x2087, #         SUBSCRIPT SEVEN
    0xE8:     0x2088, #         SUBSCRIPT EIGHT
    0xE9:     0x2089, #         SUBSCRIPT NINE
    0xEA:     0x2518, #         BOX DRAWINGS LIGHT UP AND LEFT
    0xEB:     0x2510, #         BOX DRAWINGS LIGHT DOWN AND LEFT
    0xEC:     0x250C, #         BOX DRAWINGS LIGHT DOWN AND RIGHT
    0xED:     0x2514, #         BOX DRAWINGS LIGHT UP AND RIGHT
    0xEE:     0x253C, #         BOX DRAWINGS LIGHT VERTICAL AND HORIZONTAL
    0xEF:     0x258C, #         LEFT HALF BLOCK
    0xF0:     0x2590, #         RIGHT HALF BLOCK
    0xF1:     0x2500, #         BOX DRAWINGS LIGHT HORIZONTAL
    0xF2:     0x2584, #         LOWER HALF BLOCK
    0xF3:     0x2580, #         UPPER HALF BLOCK
    0xF4:     0x251C, #         BOX DRAWINGS LIGHT VERTICAL AND RIGHT
    0xF5:     0x2524, #         BOX DRAWINGS LIGHT VERTICAL AND LEFT
    0xF6:     0x2534, #         BOX DRAWINGS LIGHT UP AND HORIZONTAL
    0xF7:     0x252C, #         BOX DRAWINGS LIGHT DOWN AND HORIZONTAL
    0xF8:     0x2502, #         BOX DRAWINGS LIGHT VERTICAL
    0xFA:     0x256E, #         BOX DRAWINGS LIGHT ARC DOWN AND LEFT
    0xFB:     0x256F, #         BOX DRAWINGS LIGHT ARC UP AND LEFT
    0xFC:     0x2570, #         BOX DRAWINGS LIGHT ARC UP AND RIGHT
    0xFD:     0x256D, #         BOX DRAWINGS LIGHT ARC DOWN AND RIGHT
    0xFE:     0x2588, #         FULL BLOCK
}

alternate = False
def convert_to_ibm(unicode):
    global alternate
    for char in unicode:
        point = ord(char)
        # C0, ASCII, and C1
        if point < 0xA0 or point == 0xFF:
            yield point
        elif point in unicode_to_ibm:
            if alternate:
                alternate = False
                yield from b'\x1b>A'
            yield unicode_to_ibm[point]
        elif point < 0xFF:
            if not alternate:
                alternate = True
                yield from b'\x1b>B'
            yield point
        else:
            yield 0x1a

def convert_to_unicode(byte):
    if byte < 0xA0 or byte == 0xFF:
        return chr(byte)
    else:
        return chr(ibm_to_unicode.get(byte, 0xFFFD))

debug = True
if debug:
    input = open("in.log", "w")
    output = open("out.log", "wb")
        
def to_terminal(fd):
    with os.fdopen(fd, encoding="utf-8", closefd=False, newline='') as f:
        data = f.read(1024)
        converted = bytes(convert_to_ibm(data))
        if debug:
            output.write(converted)
            output.flush()
        return converted

def from_terminal(fd):
    data = os.read(fd, 1024)
    stream = ''.join(convert_to_unicode(byte) for byte in data)
    if debug:
        input.write(stream)
        input.flush()
    return stream.encode("utf-8")

pty.spawn(sys.argv[1:], to_terminal, from_terminal)

