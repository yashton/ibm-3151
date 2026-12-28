use std::io::Write;
use std::slice::from_ref;

use crate::data::FunctionKey::*;
use crate::data::*;
use crate::message::IbmMessage::*;
use arbitrary_int::*;
use tokio::io;
use tokio_util::bytes::{Buf, BufMut, BytesMut};
use tokio_util::codec::{Decoder, Encoder};

pub struct MessageCodec<const INSERT: bool, const LTA: u8>;

pub trait LTAMessageCodec<const INSERT: bool> {}

pub const ETX: u8 = 0x03;
pub const EOT: u8 = 0x04;
pub const DC3: u8 = 0x13;
pub const CR: u8 = 0x0D;

impl<const INSERT: bool> LTAMessageCodec<INSERT> for MessageCodec<INSERT, ETX> {}
impl<const INSERT: bool> LTAMessageCodec<INSERT> for MessageCodec<INSERT, EOT> {}
impl<const INSERT: bool> LTAMessageCodec<INSERT> for MessageCodec<INSERT, DC3> {}
impl<const INSERT: bool> LTAMessageCodec<INSERT> for MessageCodec<INSERT, CR> {}

impl<const INSERT: bool, const LTA: u8> Decoder for MessageCodec<INSERT, LTA> {
    type Item = IbmMessage;
    type Error = io::Error;
    fn decode(&mut self, buf: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        if buf.len() == 0 {
            buf.reserve(1);
            return Ok(None);
        }

        match buf[0] {
            b'\x1b' => self.decode_escape(buf),
            _ => self.decode_finish(buf, 1, Character(buf[0])),
        }
    }
}

impl<const INSERT: bool, const LTA: u8> Encoder<IbmMessage> for MessageCodec<INSERT, LTA> {
    type Error = std::io::Error;

    fn encode(&mut self, item: IbmMessage, dst: &mut BytesMut) -> Result<(), Self::Error> {
        self.write_out(item, &mut dst.writer()).map(|_| ())
    }
}

impl<const INSERT: bool, const LTA: u8> MessageCodec<INSERT, LTA> {
    pub fn new() -> Self
    where
        Self: LTAMessageCodec<INSERT>,
    {
        Self
    }

    fn decode_finish(
        &self,
        buf: &mut BytesMut,
        clear: usize,
        msg: IbmMessage,
    ) -> io::Result<Option<IbmMessage>> {
        buf.advance(clear);
        buf.reserve(1);
        Ok(Some(msg))
    }

    fn decode_escape(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() == 1 {
            buf.reserve(2);
            return Ok(None);
        }
        match buf[1] {
            b'0' => self.decode_finish(buf, 2, SetTab),
            b'1' => self.decode_finish(buf, 2, ClearTab),
            b'2' => self.decode_finish(buf, 2, BackTab),
            b'3' => self.decode_set_field_attribute(buf),
            b'4' => self.decode_set_character_attribute(buf),
            b'6' => self.decode_read_status(buf),
            b'8' => self.decode_lta_attn(buf, 2, SendPage),
            b'A' => self.decode_finish(buf, 2, CursorUp),
            b'B' => self.decode_finish(buf, 2, CursorDown),
            b'C' => self.decode_finish(buf, 2, CursorRight),
            b'D' => self.decode_finish(buf, 2, CursorLeft),
            b'E' => self.decode_finish(buf, 2, WriteSendMark),
            b'H' => self.decode_finish(buf, 2, CursorHome),
            b'I' => self.decode_finish(buf, 2, EraseEOL),
            b'J' => self.decode_finish(buf, 2, EraseEOP),
            b'K' => self.decode_finish(buf, 2, EraseInput),
            b'L' => self.decode_lta_attn(buf, 2, Clear),
            b'M' => self.decode_finish(buf, 2, NextLine),
            b'N' => self.decode_finish(buf, 2, InsertLine),
            b'O' => self.decode_finish(buf, 2, DeleteLine),
            b'P' => self.decode_insert(buf),
            b'Q' => self.decode_finish(buf, 2, Delete),
            b'S' => self.decode_finish(buf, 2, Cancel),
            b'U' => self.decode_lta_attn(buf, 2, PrintLineAttention),
            b'V' => self.decode_lta_attn(buf, 2, PrintMsgAttention),
            b'W' => self.decode_lta_attn(buf, 2, PrintAttention),
            b'X' => self.decode_buffer_address(buf),
            b'x' => self.decode_extended_buffer_address(buf),
            b'Y' => self.decode_cursor_address(buf),
            b'y' => self.decode_extended_cursor_address(buf),
            b'a' => self.decode_func_key(buf, 2, F1),
            b'b' => self.decode_func_key(buf, 2, F2),
            b'c' => self.decode_func_key(buf, 2, F3),
            b'd' => self.decode_func_key(buf, 2, F4),
            b'e' => self.decode_func_key(buf, 2, F5),
            b'f' => self.decode_func_key(buf, 2, F6),
            b'g' => self.decode_func_key(buf, 2, F7),
            b'h' => self.decode_func_key(buf, 2, F8),
            b'i' => self.decode_func_key(buf, 2, F9),
            b'j' => self.decode_func_key(buf, 2, F10),
            b'k' => self.decode_func_key(buf, 2, F11),
            b'l' => self.decode_func_key(buf, 2, F12),
            b' ' => self.decode_escape_space(buf),
            b'!' => self.decode_escape_exclamation(buf),
            b'"' => self.decode_escape_dquote(buf),
            b'&' => self.decode_escape_ampersand(buf),
            b'#' => self.decode_escape_hash(buf),
            b'%' => self.decode_escape_percent(buf),
            b'$' => self.decode_escape_dollar(buf),
            b'>' => self.decode_charset(Charbank::G0, buf),
            b'<' => self.decode_charset(Charbank::G1, buf),
            _ => self.decode_finish(buf, 1, Character(buf[0])),
        }
    }

    fn decode_charset(&self, bank: Charbank, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() == 2 {
            buf.reserve(3);
            Ok(None)
        } else {
            match buf[2] {
                b'@' => self.decode_finish(
                    buf,
                    3,
                    SetCharbank {
                        bank,
                        charset: Charset::ASCII,
                    },
                ),
                b'A' => self.decode_finish(
                    buf,
                    3,
                    SetCharbank {
                        bank,
                        charset: Charset::Graphics,
                    },
                ),
                b'B' => self.decode_finish(
                    buf,
                    3,
                    SetCharbank {
                        bank,
                        charset: Charset::ISO,
                    },
                ),
                _ => self.decode_finish(buf, 1, Character(buf[0])),
            }
        }
    }

    fn decode_insert(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if INSERT {
            if buf.len() < 3 {
                buf.reserve(3);
                Ok(None)
            } else {
                self.decode_finish(buf, 3, InsertCharacter(buf[2]))
            }
        } else {
            if buf.len() < 4 {
                buf.reserve(4);
                Ok(None)
            } else if buf[2] == b' ' && buf[3] == b'\x08' {
                self.decode_finish(buf, 4, InsertKey)
            } else {
                self.decode_finish(buf, 1, Character(buf[0]))
            }
        }
    }

    fn decode_set_field_attribute(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 4 {
            buf.reserve(4);
            Ok(None)
        } else {
            // let pa1 = buf[2] as SetAttributeParam;
            // let pa2 = buf[3] as SetFieldAttributeParam;

            //  let msg = SetFieldAttribute{display: pa1.visible(),
            //                             intensity: pa1.intensity(),
            //                             blink: pa1.blink(),
            //                             underline: pa1.underline(),
            //                             video: pa1.video(),
            //                             numeric: pa2.numeric(),
            //                             protected: pa2.protected(),
            //                             modified_tag: pa2.modified_tag()};
            // self.decode_finish(buf, 4, msg)
            buf.advance(4);
            buf.reserve(1);
            Ok(None)
        }
    }

    fn decode_set_character_attribute(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 3 {
            buf.reserve(3);
            Ok(None)
        } else {
            // let pa1 = buf[2] as SetAttributeParam;
            // let msg = SetCharacterAttribute(pa1.display, pa1.intensity, pa1.blink,
            //                           pa1.underline, pa1.video);
            // self.decode_finish(buf, 3, msg)
            buf.advance(3);
            buf.reserve(1);
            Ok(None)
        }
    }

    fn decode_lta_attn(
        &self,
        buf: &mut BytesMut,
        len: usize,
        wrap: IbmMessage,
    ) -> io::Result<Option<IbmMessage>> {
        if buf.len() < len + 1 {
            buf.reserve(len + 1);
            return Ok(None);
        }

        if buf[len] == LTA {
            self.decode_finish(buf, len + 1, wrap)
        } else {
            self.decode_finish(buf, 1, Character(buf[0]))
        }
    }

    fn decode_func_key(
        &self,
        buf: &mut BytesMut,
        len: usize,
        wrap: FunctionKey,
    ) -> io::Result<Option<IbmMessage>> {
        self.decode_lta_attn(buf, len, FunctionKeyAttention(wrap))
    }

    fn decode_buffer_address(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() >= 4 {
            buf.advance(4);
            buf.reserve(1);
            Ok(None)
        } else {
            buf.reserve(4);
            Ok(None)
        }
    }

    fn decode_cursor_address(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() >= 4 {
            buf.advance(4);
            buf.reserve(1);
            Ok(None)
        } else {
            buf.reserve(4);
            Ok(None)
        }
    }
    fn decode_extended_buffer_address(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() >= 6 {
            buf.advance(6);
            buf.reserve(1);
            Ok(None)
        } else {
            buf.reserve(6);
            Ok(None)
        }
    }
    fn decode_extended_cursor_address(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() >= 6 {
            buf.advance(6);
            buf.reserve(1);
            Ok(None)
        } else {
            buf.reserve(6);
            Ok(None)
        }
    }

    fn decode_host_partition(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() >= 4 {
            buf.advance(4);
            buf.reserve(1);
            Ok(None)
        } else {
            buf.reserve(4);
            Ok(None)
        }
    }

    fn decode_active_partition(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() >= 4 {
            buf.advance(4);
            buf.reserve(1);
            Ok(None)
        } else {
            buf.advance(4);
            buf.reserve(1);
            Ok(None)
        }
    }

    fn decode_read_model(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() >= 5 {
            buf.advance(5);
            buf.reserve(1);
            Ok(None)
        } else {
            buf.advance(5);
            buf.reserve(1);
            Ok(None)
        }
    }

    fn decode_extended_model(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() >= 9 {
            buf.advance(9);
            buf.reserve(1);
            Ok(None)
        } else {
            buf.advance(9);
            buf.reserve(1);
            Ok(None)
        }
    }

    fn decode_read_status(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 4 {
            buf.reserve(4);
            Ok(None)
        } else {
            // let pa1 = buf[2] as ReadStatusParam1;
            // let pa2 = buf[3] as ReadStatusParam2;
            // let msg = ReadStatus(pa1.buffer_overrun,
            //                     pa1.parity_error,
            //                     pa1.command_error,
            //                     pa2.printing,
            //                     pa2.dtr,
            //                     pa2.connection);
            // self.decode_finish(buf, 4, msg)
            buf.advance(4);
            buf.reserve(1);
            Ok(None)
        }
    }

    fn decode_terminal_id(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 3 {
            buf.reserve(23);
            Ok(None)
        } else {
            // Look for up to 20 characters followed by ESC 6 LTA
            buf.advance(3);
            buf.reserve(1);
            Ok(None)
        }
    }

    fn decode_escape_hash(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 3 {
            buf.reserve(3);
            return Ok(None);
        }

        match buf[2] {
            b';' => self.decode_finish(buf, 3, DisplayHostMessage),
            b':' => self.decode_finish(buf, 3, DisplayMachineStatus),
            b'7' => self.decode_control4(buf),
            _ => self.decode_finish(buf, 1, Character(buf[0])),
        }
    }

    fn decode_escape_dollar(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 3 {
            buf.reserve(3);
            return Ok(None);
        }

        match buf[2] {
            b'7' => self.decode_control5(buf),
            _ => self.decode_finish(buf, 1, Character(buf[0])),
        }
    }

    fn decode_escape_percent(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 3 {
            buf.reserve(3);
            return Ok(None);
        }

        match buf[2] {
            b'7' => self.decode_control6(buf),
            _ => self.decode_finish(buf, 1, Character(buf[0])),
        }
    }

    fn decode_escape_ampersand(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 3 {
            buf.reserve(3);
            return Ok(None);
        }

        match buf[2] {
            b'7' => self.decode_control7(buf),
            _ => self.decode_finish(buf, 1, Character(buf[0])),
        }
    }

    fn decode_escape_exclamation(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 3 {
            buf.reserve(3);
            return Ok(None);
        }

        match buf[2] {
            b'6' => self.decode_terminal_id(buf),
            b'7' => self.decode_control2(buf),
            b'8' => self.decode_lta_attn(buf, 3, SendLine),
            b'L' => self.decode_finish(buf, 3, ClearAll),
            b'M' => self.decode_finish(buf, 3, ReverseIndex),
            b'a' => self.decode_func_key(buf, 3, F13),
            b'b' => self.decode_func_key(buf, 3, F14),
            b'c' => self.decode_func_key(buf, 3, F15),
            b'd' => self.decode_func_key(buf, 3, F16),
            b'e' => self.decode_func_key(buf, 3, F17),
            b'f' => self.decode_func_key(buf, 3, F18),
            b'g' => self.decode_func_key(buf, 3, F19),
            b'h' => self.decode_func_key(buf, 3, F20),
            b'i' => self.decode_func_key(buf, 3, F21),
            b'j' => self.decode_func_key(buf, 3, F23),
            b'k' => self.decode_func_key(buf, 3, F23),
            b'l' => self.decode_func_key(buf, 3, F24),
            b'm' => self.decode_lta_attn(buf, 3, PA1Attention),
            b'n' => self.decode_lta_attn(buf, 3, PA2Attention),
            b'o' => self.decode_lta_attn(buf, 3, PA3Attention),
            b'q' => self.decode_active_partition(buf),
            b'z' => self.decode_finish(buf, 3, ResetKey),
            _ => self.decode_finish(buf, 1, Character(buf[0])),
        }
    }

    fn decode_escape_dquote(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 3 {
            buf.reserve(3);
            return Ok(None);
        }

        match buf[2] {
            b'6' => self.decode_extended_model(buf),
            b'7' => self.decode_control3(buf),
            b'A' => self.decode_finish(buf, 3, Jump),
            b'a' => self.decode_func_key(buf, 3, F25),
            b'b' => self.decode_func_key(buf, 3, F26),
            b'c' => self.decode_func_key(buf, 3, F27),
            b'd' => self.decode_func_key(buf, 3, F28),
            b'e' => self.decode_func_key(buf, 3, F29),
            b'f' => self.decode_func_key(buf, 3, F30),
            b'g' => self.decode_func_key(buf, 3, F31),
            b'h' => self.decode_func_key(buf, 3, F33),
            b'i' => self.decode_func_key(buf, 3, F33),
            b'j' => self.decode_func_key(buf, 3, F34),
            b'k' => self.decode_func_key(buf, 3, F35),
            b'l' => self.decode_func_key(buf, 3, F36),
            _ => self.decode_finish(buf, 1, Character(buf[0])),
        }
    }

    fn decode_escape_space(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 3 {
            buf.reserve(3);
            return Ok(None);
        }

        match buf[2] {
            b'1' => self.decode_finish(buf, 3, ClearAllTabs),
            b'6' => self.decode_read_model(buf),
            b'7' => self.decode_control1(buf),
            b'8' => self.decode_lta_attn(buf, 3, SendMessage),
            b'M' => self.decode_finish(buf, 3, Index),
            b'q' => self.decode_host_partition(buf),
            b'W' => self.decode_lta_attn(buf, 2, PrintShiftKeyAttention),
            _ => self.decode_finish(buf, 1, Character(buf[0])),
        }
    }

    fn decode_control1(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 6 {
            buf.reserve(6);
            Ok(None)
        } else {
            buf.advance(6);
            buf.reserve(1);
            Ok(None)
        }
    }
    fn decode_control2(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 6 {
            buf.reserve(6);
            Ok(None)
        } else {
            buf.advance(6);
            buf.reserve(1);
            Ok(None)
        }
    }

    fn decode_control3(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 6 {
            buf.reserve(6);
            Ok(None)
        } else {
            buf.advance(6);
            buf.reserve(1);
            Ok(None)
        }
    }

    fn decode_control4(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 5 {
            buf.reserve(5);
            Ok(None)
        } else {
            buf.advance(5);
            buf.reserve(1);
            Ok(None)
        }
    }

    fn decode_control5(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 8 {
            buf.reserve(8);
            return Ok(None);
        }

        if buf[7] == LTA {
            buf.advance(8);
            buf.reserve(1);
            Ok(None)
        } else {
            self.decode_finish(buf, 1, Character(buf[0]))
        }
    }

    fn decode_control6(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 8 {
            buf.reserve(8);
            return Ok(None);
        }

        if buf[7] == LTA {
            buf.advance(8);
            buf.reserve(1);
            Ok(None)
        } else {
            self.decode_finish(buf, 1, Character(buf[0]))
        }
    }

    fn decode_control7(&self, buf: &mut BytesMut) -> io::Result<Option<IbmMessage>> {
        if buf.len() < 8 {
            buf.reserve(8);
            return Ok(None);
        }

        if buf[7] == LTA {
            buf.advance(8);
            buf.reserve(1);
            Ok(None)
        } else {
            self.decode_finish(buf, 1, Character(buf[0]))
        }
    }

    fn write_out<T: Write>(&self, item: IbmMessage, w: &mut T) -> io::Result<usize> {
        use IbmMessage::*;
        let prefix_len = w.write(&item.prefix())?;
        match item {
            Character(c) => {
                let char_len = w.write(from_ref(&c))?;
                Ok(prefix_len + char_len)
            }
            SetCharbank { bank, charset } => {
                let mut param_len = w.write(from_ref(&(bank as u8)))?;
                param_len += w.write(from_ref(&(charset as u8)))?;
                Ok(prefix_len + param_len)
            }
            SetBufferAddress { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            SetCursorAddress { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            SetBufferExtendedAddress { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            SetCursorExtendedAddress { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            InsertCharacter(c) => {
                let param_len = w.write(from_ref(&c))?;
                Ok(prefix_len + param_len)
            }
            ReadControl1 { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            ReadControl2 { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            ReadControl3 { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            ReadControl4 { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            ReadControl5 { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            ReadControl6 { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            ReadControl7 { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            ReadStatus { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            ReadTerminalId { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            SetFieldAttribute { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            SetCharacterAttribute { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            SelectActivePartition(_) => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            FunctionKeyAttention(_) => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            ReadModel { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            ExtendedReadModel { .. } => {
                let param_len = 0;
                Ok(prefix_len + param_len)
            }
            _ => Ok(prefix_len),
        }
    }
}

impl IbmMessage {
    const fn prefix(&self) -> &[u8] {
        match self {
            Self::Character(_) => b"",
            Self::SetCharbank { .. } => b"\x1b",
            Self::SetBufferAddress { .. } => b"\x1bX",
            Self::SetCursorAddress { .. } => b"\x1bY",
            Self::SetBufferExtendedAddress { .. } => b"\x1bx",
            Self::SetCursorExtendedAddress { .. } => b"\x1by",
            Self::InsertCharacter(_) => b"\x1bP",
            Self::ReadControl1 { .. } => b"\x1b 7",
            Self::ReadControl2 { .. } => b"\x1b!7",
            Self::ReadControl3 { .. } => b"\x1b\"7",
            Self::ReadControl4 { .. } => b"\x1b#7",
            Self::ReadControl5 { .. } => b"\x1b$7",
            Self::ReadControl6 { .. } => b"\x1b%7",
            Self::ReadControl7 { .. } => b"\x1b&7",
            Self::ReadStatus { .. } => b"\x1b6",
            Self::ReadTerminalId { .. } => b"\x1b!6",
            Self::SetFieldAttribute { .. } => b"\x1b3",
            Self::SetCharacterAttribute { .. } => b"\x1b4",
            Self::SelectActivePartition(_) => b"\x1b!q",
            Self::FunctionKeyAttention(_) => b"\x1b",
            Self::ReadModel { .. } => b"\x1b 6",
            Self::ExtendedReadModel { .. } => b"\x1b\"6",
            Self::InsertKey => b"\x1bP \x08",
            Self::Cancel => b"\x1bS",
            Self::CursorHome => b"\x1bH",
            Self::CursorUp => b"\x1bA",
            Self::CursorDown => b"\x1bB",
            Self::CursorRight => b"\x1bC",
            Self::CursorLeft => b"\x1bD",
            Self::Index => b"\x1b M",
            Self::ReverseIndex => b"\x1b!M",
            Self::NextLine => b"\x1bM",
            Self::SetTab => b"\x1b0",
            Self::ClearTab => b"\x1b1",
            Self::ClearAllTabs => b"\x1b 1",
            Self::BackTab => b"\x1b2",
            Self::ClearAll => b"\x1b!L",
            Self::Clear => b"\x1bL",
            Self::EraseEOL => b"\x1bI",
            Self::EraseEOP => b"\x1bJ",
            Self::EraseInput => b"\x1bK",
            Self::Delete => b"\x1bQ",
            Self::DeleteLine => b"\x1bO",
            Self::InsertLine => b"\x1bN",
            Self::DisplayHostMessage => b"\x1b#,",
            Self::WriteSendMark => b"\x1bE",
            Self::DisplayMachineStatus => b"\x1b#:",
            Self::SendLine => b"\x1b!8",
            Self::SendPage => b"\x1b8",
            Self::SendMessage => b"\x1b 8",
            Self::PrintLineAttention => b"\x1bU",
            Self::PrintShiftKeyAttention => b"\x1b W",
            Self::PrintMsgAttention => b"\x1bV",
            Self::PrintAttention => b"\x1bW",
            Self::ResetKey => b"\x1b !z",
            Self::SelectHostPartition => b"\x1b q",
            Self::PA1Attention => b"\x1b!m",
            Self::PA2Attention => b"\x1b!n",
            Self::PA3Attention => b"\x1b!o",
            Self::Jump => b"\x1b\"a",
            // Self::MandatoryDisconnect => b"\x10\x04",
            // Self::EnterTransparentMode => b"\x10\x02",
            // Self::ExitTransparentMode => b"\x10\x03",
            // Self::BeginPassThrough => b"\x10\x12",
            // Self::EndPassThrough => b"\x10\x14",
        }
    }
}

#[derive(Debug)]
pub enum IbmMessage {
    Character(u8),
    SetCharbank {
        bank: Charbank,
        charset: Charset,
    },
    SetBufferAddress {
        row: u16,
        column: u16,
    },
    SetCursorAddress {
        row: u16,
        column: u16,
    },
    SetBufferExtendedAddress {
        row: u16,
        column: u16,
    },
    SetCursorExtendedAddress {
        row: u16,
        column: u16,
    },
    InsertCharacter(u8),
    PrintShiftKeyAttention,
    ResetKey,
    CursorHome,
    CursorUp,
    CursorDown,
    CursorRight,
    CursorLeft,
    WriteSendMark,
    BackTab,
    SetTab,
    ClearTab,
    ClearAllTabs,
    Clear,
    ClearAll,
    EraseEOL,
    EraseEOP,
    EraseInput,
    NextLine,
    Index,
    ReverseIndex,
    Delete,
    DeleteLine,
    InsertKey,
    InsertLine,
    Cancel,
    DisplayHostMessage,
    DisplayMachineStatus,
    SetFieldAttribute {
        display: AttributeDisplay,
        intensity: AttributeIntensity,
        blink: AttributeBlink,
        underline: AttributeUnderline,
        video: AttributeVideo,
        numeric: bool,
        protected: bool,
        modified_tag: bool,
    },
    SetCharacterAttribute {
        display: AttributeDisplay,
        intensity: AttributeIntensity,
        blink: AttributeBlink,
        underline: AttributeUnderline,
        video: AttributeVideo,
    },
    SelectActivePartition(Partition),
    SelectHostPartition,
    Jump,
    SendLine,
    SendPage,
    SendMessage,
    PrintLineAttention,
    PrintMsgAttention,
    PrintAttention,
    FunctionKeyAttention(FunctionKey),
    PA1Attention,
    PA2Attention,
    PA3Attention,
    ReadModel {
        keyboard: ModelKeyboard,
        communication: ModelCommunication,
    },
    ExtendedReadModel {
        model: ModelNumber,
        logic_card: ModelLogicCard,
        keyboard: ModelKeyboard,
        cartridge: ModelCartridge,
        communication: ModelCommunication,
        microcode_version: u4,
    },
    ReadStatus {
        buffer_overrun: bool,
        parity_error: bool,
        command_error: CommandError,
        printing: PrintStatus,
        dtr_off: DTR,
        local: ConnectionMode,
    },
    ReadTerminalId([u8; 20]),
    ReadControl1 {
        mode: ConfigOperatingMode,
        machine: ConfigMachineMode,
    },
    ReadControl2 {
        forcing_insert_line: ConfigForcingInsertLine,
        enter_key: ConfigEnterKeyFunc,
        crt_saver: ConfigCRTSaver,
        operator_transparent: ConfigOperatorTransparentMode,
        return_key: ConfigReturnKeyChar,
    },
    ReadControl3 {
        scroll_temporary: ConfigScroll,
        line_wrap: ConfigLineWrap,
        auto_lf: ConfigAutoLF,
        ascii_lf_char: ConfigAsciiLFChar,
        scroll_permanent: ConfigScroll,
        insert: InsertMode,
        tab_key: ConfigTabKeyFunc,
        return_key_func: ConfigReturnKeyFunc,
    },
    ReadControl4 {
        send_key: ConfigSendFunc,
        null_suppress: ConfigNullSuppress,
        lock_keyboard: LockKeyboardMDT,
        send_data: ConfigSendDataFormat,
    },
    ReadControl5 {
        line_speed: LineSpeed,
        interface: LineInterface,
        word_length: LineWordLength,
        parity: LineParity,
        line_control: LineControl,
        outbound_pacing: LinePacing,
        inbound_pacing: LinePacing,
        break_signal: LineBreakSignal,
    },
    ReadControl6 {
        line_speed: LineSpeed,
        interface: LineInterface,
        word_length: LineWordLength,
        parity: LineParity,
        outbound_pacing: LinePacing,
        inbound_pacing: LinePacing,
        inbound_passthrough: ConfigInboundPassthrough,
    },
    ReadControl7 {
        print_screen: bool,
        no_time_fill_char: bool,
        crlf_line_end: bool,
        null_suppression: bool,
        print_eol: bool,
        printer_charset: ConfigPrinterCharset,
        monitor_dtr: ConfigPrinterMonitor,
    },
    // MandatoryDisconnect,
    // EnterTransparentMode,
    // ExitTransparentMode,
    // BeginPassThrough,
    // EndPassThrough,
}
