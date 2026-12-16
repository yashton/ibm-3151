use std::char;
use std::collections::BTreeMap;
use std::io::Error;
use tokio_util::codec::{Decoder, Encoder, FramedWrite, FramedRead};
use tokio_util::bytes::{Buf, BufMut, BytesMut};

pub struct IbmCodec {
    ibm_to_unicode: BTreeMap<u8, char>,
    unicode_to_ibm: BTreeMap<char, u8>,
    latin_mode: bool
}

impl Decoder for IbmCodec {
    type Item = char;
    type Error = Error;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        let chr = src.first().copied().map ( |byte|
            if byte < 0xA0u8 || byte == 0xFFu8 {
                byte as char
            } else {
                match self.ibm_to_unicode.get(&byte).copied() {
                    Some(lookup) => lookup,
                    None => '\u{FFFD}'
                }
            }
        );
        if chr.is_some() {
            src.advance(1);
        }
        src.reserve(1);
        return Ok(chr);
    }
}

impl Encoder<char> for IbmCodec {
    type Error = Error;

    fn encode(&mut self, point: char, buf: &mut BytesMut) -> Result<(), Self::Error> {
        if point.is_ascii() {
            buf.reserve(1);
            buf.put_u8(point as u8);
        } else {
            match self.unicode_to_ibm.get(&point).copied() {
                Some(byte) => {
                    if self.latin_mode {
                        self.latin_mode = false;
                        buf.reserve(4);
                        buf.put(&IbmCodec::TO_SYMBOL[..]);
                        buf.put_u8(byte);
                    } else {
                        buf.reserve(1);
                        buf.put_u8(byte);
                    }
                },
                None => match u8::try_from(point) {
                    Ok(byte) => {
                        if !self.latin_mode {
                            self.latin_mode = true;
                            buf.reserve(4);
                            buf.put(&IbmCodec::TO_LATIN[..]);
                            buf.put_u8(byte);
                        } else {
                            buf.reserve(1);
                            buf.put_u8(byte);
                        }
                    },
                    Err(_) => {
                        buf.reserve(1);
                        buf.put_u8(0x1Au8);
                    }
                }
            }
        }
        Ok(())
    }
}

impl Encoder<&char> for IbmCodec {
    type Error = Error;

    fn encode(&mut self, ch: &char, buf: &mut BytesMut) -> Result<(), Self::Error> {
        self.encode(*ch, buf)
    }
}

impl IbmCodec {
    const TO_LATIN: [u8; 3] = [0x1b, b'>', b'B'];
    const TO_SYMBOL: [u8; 3] = [0x1b, b'>', b'A'];

    pub fn new() -> Self {
        let unicode_to_ibm = BTreeMap::from([
            ('\u{00A5}',     0xA3), //         YEN SIGN
            ('\u{25A1}',     0xA4), //         WHITE SQUARE
            ('\u{25A3}',     0xA5), //         WHITE SQUARE CONTAINING BLACK SMALL SQUARE
            ('\u{274C}',     0xA6), //         CROSS MARK
            ('\u{2070}',     0xB0), //         SUPERSCRIPT ZERO
            ('\u{00B9}',     0xB1), //         SUPERSCRIPT ONE
            ('\u{00B2}',     0xB2), //         SUPERSCRIPT TWO
            ('\u{00B3}',     0xB3), //         SUPERSCRIPT THREE
            ('\u{2074}',     0xB4), //         SUPERSCRIPT FOUR
            ('\u{2075}',     0xB5), //         SUPERSCRIPT FIVE
            ('\u{2076}',     0xB6), //         SUPERSCRIPT SIX
            ('\u{2077}',     0xB7), //         SUPERSCRIPT SEVEN
            ('\u{2078}',     0xB8), //         SUPERSCRIPT EIGHT
            ('\u{2079}',     0xB9), //         SUPERSCRIPT NINE
            ('\u{25B6}',     0xBC), //         BLACK RIGHT-POINTING TRIANGLE
            ('\u{25C0}',     0xBD), //         BLACK LEFT-POINTING TRIANGLE
            ('\u{25B2}',     0xBE), //         BLACK UP-POINTING TRIANGLE
            ('\u{25BC}',     0xBF), //         BLACK DOWN-POINTING TRIANGLE
            ('\u{2508}',     0xC0), //         BOX DRAWINGS LIGHT QUADRUPLE DASH HORIZONTAL
            ('\u{21E5}',     0xC1), //         RIGHTWARDS ARROW TO BAR
            ('\u{E0C2}',     0xC2), //
            ('\u{25B4}',     0xC3), //         BLACK UP-POINTING SMALL TRIANGLE
            ('\u{E0C4}',     0xC4), //
            ('\u{21B5}',     0xC5), //         DOWNWARDS ARROW WITH CORNER LEFTWARDS
            ('\u{27E6}',     0xC6), //         MATHEMATICAL LEFT WHITE SQUARE BRACKET
            ('\u{27E7}',     0xC7), //         MATHEMATICAL RIGHT WHITE SQUARE BRACKET
            ('\u{237F}',     0xC8), //         VERTICAL LINE WITH MIDDLE DOT
            ('\u{E0C9}',     0xC9), //
            ('\u{2B73}',     0xCA), //         LEFTWARDS ARROW ABOVE TILDE OPERATOR
            ('\u{21B4}',     0xCB), //         RIGHTWARDS ARROW WITH CORNER DOWNWARDS
            ('\u{E0CC}',     0xCC), //
            ('\u{E0CD}',     0xCD), //
            ('\u{2022}',     0xCE), //         BULLET
            ('\u{27EA}',     0xCF), //         MATHEMATICAL LEFT DOUBLE ANGLE BRACKET
            ('\u{27EB}',     0xD0), //         MATHEMATICAL RIGHT DOUBLE ANGLE BRACKET
            ('\u{2B07}',     0xD1), //         DOWNWARDS BLACK ARROW
            ('\u{2B06}',     0xD2), //         UPWARDS BLACK ARROW
            ('\u{25BE}',     0xD3), //         BLACK DOWN-POINTING SMALL TRIANGLE
            ('\u{0E3F}',     0xD4), //         THAI CURRENCY SYMBOL BAHT
            ('\u{20AC}',     0xD5), //         EURO SIGN
            ('\u{2017}',     0xD6), //         DOUBLE LOW LINE
            ('\u{25BA}',     0xD7), //         BLACK RIGHT-POINTING POINTER
            ('\u{25E2}',     0xD8), //         BLACK LOWER RIGHT TRIANGLE
            ('\u{2021}',     0xD9), //         DOUBLE DAGGER
            ('\u{00A4}',     0xDA), //         CURRENCY SIGN
            ('\u{00B1}',     0xDB), //         PLUS-MINUS SIGN
            ('\u{2B95}',     0xDC), //         RIGHTWARDS BLACK ARROW
            ('\u{E0DD}',     0xDD), //
            ('\u{2B05}',     0xDE), //         LEFTWARDS BLACK ARROW
            ('\u{25AE}',     0xDF), //         BLACK VERTICAL RECTANGLE
            ('\u{2080}',     0xE0), //         SUBSCRIPT ZERO
            ('\u{2081}',     0xE1), //         SUBSCRIPT ONE
            ('\u{2082}',     0xE2), //         SUBSCRIPT TWO
            ('\u{2083}',     0xE3), //         SUBSCRIPT THREE
            ('\u{2084}',     0xE4), //         SUBSCRIPT FOUR
            ('\u{2085}',     0xE5), //         SUBSCRIPT FIVE
            ('\u{2086}',     0xE6), //         SUBSCRIPT SIX
            ('\u{2087}',     0xE7), //         SUBSCRIPT SEVEN
            ('\u{2088}',     0xE8), //         SUBSCRIPT EIGHT
            ('\u{2089}',     0xE9), //         SUBSCRIPT NINE
            ('\u{2518}',     0xEA), //         BOX DRAWINGS LIGHT UP AND LEFT
            ('\u{2510}',     0xEB), //         BOX DRAWINGS LIGHT DOWN AND LEFT
            ('\u{250C}',     0xEC), //         BOX DRAWINGS LIGHT DOWN AND RIGHT
            ('\u{2514}',     0xED), //         BOX DRAWINGS LIGHT UP AND RIGHT
            ('\u{253C}',     0xEE), //         BOX DRAWINGS LIGHT VERTICAL AND HORIZONTAL
            ('\u{258C}',     0xEF), //         LEFT HALF BLOCK
            ('\u{2590}',     0xF0), //         RIGHT HALF BLOCK
            ('\u{2500}',     0xF1), //         BOX DRAWINGS LIGHT HORIZONTAL
            ('\u{2584}',     0xF2), //         LOWER HALF BLOCK
            ('\u{2580}',     0xF3), //         UPPER HALF BLOCK
            ('\u{251C}',     0xF4), //         BOX DRAWINGS LIGHT VERTICAL AND RIGHT
            ('\u{2524}',     0xF5), //         BOX DRAWINGS LIGHT VERTICAL AND LEFT
            ('\u{2534}',     0xF6), //         BOX DRAWINGS LIGHT UP AND HORIZONTAL
            ('\u{252C}',     0xF7), //         BOX DRAWINGS LIGHT DOWN AND HORIZONTAL
            ('\u{2502}',     0xF8), //         BOX DRAWINGS LIGHT VERTICAL
            ('\u{256E}',     0xFA), //         BOX DRAWINGS LIGHT ARC DOWN AND LEFT
            ('\u{256F}',     0xFB), //         BOX DRAWINGS LIGHT ARC UP AND LEFT
            ('\u{2570}',     0xFC), //         BOX DRAWINGS LIGHT ARC UP AND RIGHT
            ('\u{256D}',     0xFD), //         BOX DRAWINGS LIGHT ARC DOWN AND RIGHT
            ('\u{2588}',     0xFE), //         FULL BLOCK
        ]);

        let ibm_to_unicode = BTreeMap::from([
            (0xA3u8,     '\u{00A5}'), //         YEN SIGN
            (0xA4u8,     '\u{25A1}'), //         WHITE SQUARE
            (0xA5u8,     '\u{25A3}'), //         WHITE SQUARE CONTAINING BLACK SMALL SQUARE
            (0xA6u8,     '\u{274C}'), //         MULTIPLICATION SIGN
            (0xB0u8,     '\u{2070}'), //         SUPERSCRIPT ZERO
            (0xB1u8,     '\u{00B9}'), //         SUPERSCRIPT ONE
            (0xB2u8,     '\u{00B2}'), //         SUPERSCRIPT TWO
            (0xB3u8,     '\u{00B3}'), //         SUPERSCRIPT THREE
            (0xB4u8,     '\u{2074}'), //         SUPERSCRIPT FOUR
            (0xB5u8,     '\u{2075}'), //         SUPERSCRIPT FIVE
            (0xB6u8,     '\u{2076}'), //         SUPERSCRIPT SIX
            (0xB7u8,     '\u{2077}'), //         SUPERSCRIPT SEVEN
            (0xB8u8,     '\u{2078}'), //         SUPERSCRIPT EIGHT
            (0xB9u8,     '\u{2079}'), //         SUPERSCRIPT NINE
            (0xBCu8,     '\u{25B6}'), //         BLACK RIGHT-POINTING TRIANGLE
            (0xBDu8,     '\u{25C0}'), //         BLACK LEFT-POINTING TRIANGLE
            (0xBEu8,     '\u{25B2}'), //         BLACK UP-POINTING TRIANGLE
            (0xBFu8,     '\u{25BC}'), //         BLACK DOWN-POINTING TRIANGLE
            (0xC0u8,     '\u{2508}'), //         BOX DRAWINGS LIGHT QUADRUPLE DASH HORIZONTAL
            (0xC1u8,     '\u{21E5}'), //         RIGHTWARDS ARROW TO BAR
            (0xC2u8,     '\u{E0C2}'), //
            (0xC3u8,     '\u{25B4}'), //         BLACK UP-POINTING SMALL TRIANGLE
            (0xC4u8,     '\u{E0C4}'), //
            (0xC5u8,     '\u{21B5}'), //         DOWNWARDS ARROW WITH CORNER LEFTWARDS
            (0xC6u8,     '\u{27E6}'), //         MATHEMATICAL LEFT WHITE SQUARE BRACKET
            (0xC7u8,     '\u{27E7}'), //         MATHEMATICAL RIGHT WHITE SQUARE BRACKET
            (0xC8u8,     '\u{237F}'), //         VERTICAL LINE WITH MIDDLE DOT
            (0xC9u8,     '\u{E0C9}'), //
            (0xCAu8,     '\u{2B73}'), //         LEFTWARDS ARROW ABOVE TILDE OPERATOR
            (0xCBu8,     '\u{21B4}'), //         RIGHTWARDS ARROW WITH CORNER DOWNWARDS
            (0xCCu8,     '\u{E0CC}'), //
            (0xCDu8,     '\u{E0CD}'), //
            (0xCEu8,     '\u{2022}'), //         BULLET
            (0xCFu8,     '\u{27EA}'), //         MATHEMATICAL LEFT DOUBLE ANGLE BRACKET
            (0xD0u8,     '\u{27EB}'), //         MATHEMATICAL RIGHT DOUBLE ANGLE BRACKET
            (0xD1u8,     '\u{2B07}'), //         DOWNWARDS BLACK ARROW
            (0xD2u8,     '\u{2B06}'), //         UPWARDS BLACK ARROW
            (0xD3u8,     '\u{25BE}'), //         BLACK DOWN-POINTING SMALL TRIANGLE
            (0xD4u8,     '\u{0E3F}'), //         THAI CURRENCY SYMBOL BAHT
            (0xD5u8,     '\u{20AC}'), //         EURO SIGN
            (0xD6u8,     '\u{2017}'), //         DOUBLE LOW LINE
            (0xD7u8,     '\u{25BA}'), //         BLACK RIGHT-POINTING POINTER
            (0xD8u8,     '\u{25E2}'), //         BLACK LOWER RIGHT TRIANGLE
            (0xD9u8,     '\u{2021}'), //         DOUBLE DAGGER
            (0xDAu8,     '\u{00A4}'), //         CURRENCY SIGN
            (0xDBu8,     '\u{00B1}'), //         PLUS-MINUS SIGN
            (0xDCu8,     '\u{2B95}'), //         RIGHTWARDS BLACK ARROW
            (0xDDu8,     '\u{E0DD}'), //
            (0xDEu8,     '\u{2B05}'), //         LEFTWARDS BLACK ARROW
            (0xDFu8,     '\u{25AE}'), //         BLACK VERTICAL RECTANGLE
            (0xE0u8,     '\u{2080}'), //         SUBSCRIPT ZERO
            (0xE1u8,     '\u{2081}'), //         SUBSCRIPT ONE
            (0xE2u8,     '\u{2082}'), //         SUBSCRIPT TWO
            (0xE3u8,     '\u{2083}'), //         SUBSCRIPT THREE
            (0xE4u8,     '\u{2084}'), //         SUBSCRIPT FOUR
            (0xE5u8,     '\u{2085}'), //         SUBSCRIPT FIVE
            (0xE6u8,     '\u{2086}'), //         SUBSCRIPT SIX
            (0xE7u8,     '\u{2087}'), //         SUBSCRIPT SEVEN
            (0xE8u8,     '\u{2088}'), //         SUBSCRIPT EIGHT
            (0xE9u8,     '\u{2089}'), //         SUBSCRIPT NINE
            (0xEAu8,     '\u{2518}'), //         BOX DRAWINGS LIGHT UP AND LEFT
            (0xEBu8,     '\u{2510}'), //         BOX DRAWINGS LIGHT DOWN AND LEFT
            (0xECu8,     '\u{250C}'), //         BOX DRAWINGS LIGHT DOWN AND RIGHT
            (0xEDu8,     '\u{2514}'), //         BOX DRAWINGS LIGHT UP AND RIGHT
            (0xEEu8,     '\u{253C}'), //         BOX DRAWINGS LIGHT VERTICAL AND HORIZONTAL
            (0xEFu8,     '\u{258C}'), //         LEFT HALF BLOCK
            (0xF0u8,     '\u{2590}'), //         RIGHT HALF BLOCK
            (0xF1u8,     '\u{2500}'), //         BOX DRAWINGS LIGHT HORIZONTAL
            (0xF2u8,     '\u{2584}'), //         LOWER HALF BLOCK
            (0xF3u8,     '\u{2580}'), //         UPPER HALF BLOCK
            (0xF4u8,     '\u{251C}'), //         BOX DRAWINGS LIGHT VERTICAL AND RIGHT
            (0xF5u8,     '\u{2524}'), //         BOX DRAWINGS LIGHT VERTICAL AND LEFT
            (0xF6u8,     '\u{2534}'), //         BOX DRAWINGS LIGHT UP AND HORIZONTAL
            (0xF7u8,     '\u{252C}'), //         BOX DRAWINGS LIGHT DOWN AND HORIZONTAL
            (0xF8u8,     '\u{2502}'), //         BOX DRAWINGS LIGHT VERTICAL
            (0xFAu8,     '\u{256E}'), //         BOX DRAWINGS LIGHT ARC DOWN AND LEFT
            (0xFBu8,     '\u{256F}'), //         BOX DRAWINGS LIGHT ARC UP AND LEFT
            (0xFCu8,     '\u{2570}'), //         BOX DRAWINGS LIGHT ARC UP AND RIGHT
            (0xFDu8,     '\u{256D}'), //         BOX DRAWINGS LIGHT ARC DOWN AND RIGHT
            (0xFEu8,     '\u{2588}'), //         FULL BLOCK
        ]);
        IbmCodec { ibm_to_unicode, unicode_to_ibm, latin_mode: false }
    }
}
