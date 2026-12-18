pub Charbank {
    G0,
    G1
}

pub struct MessageCodec {
    lta: LTA,
    insert: InsertMode
};

impl Decoder for MessageCodec {
    type Item = IbmMessage;
    type Error = Error;
    fn decode(&mut self, buf: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        let avail = buf.len();
        if buf.len() == 0 {
            buf.reserve(1);
            Ok(None)
        } else match buf[0] {
            b'\x1b' => self.decode_escape(buf)
            _ => buf.advance(1); buf.reserve(1); Character(buf[0])
        }
    }

    fn decode_escape(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() == 1 {
            avail.reserve(2);
            return Ok(None)
        }

        match buf[1] {
            b'0' => buf.advance(2); Ok(SetTab),
            b'1' => buf.advance(2); Ok(ClearTab),
            b'2' => buf.advance(2); Ok(BackTab),
            b'3' => self.decode_set_field_attribute(buf),
            b'4' => self.decode_set_character_attribute(buf),
            b'6' => self.decode_read_status(buf),
            b'8' => self.decode_lta_attn(2, SendPage),
            b'A' => buf.advance(2); Ok(CursorUp),
            b'B' => buf.advance(2); Ok(CursorDown),
            b'C' => buf.advance(2); Ok(CursorRight),
            b'D' => buf.advance(2); Ok(CursorLeft),
            b'E' => buf.advance(2); Ok(WriteSendMark),
            b'H' => buf.advance(2); Ok(CursorHome),
            b'I' => buf.advance(2); Ok(EraseEOL),
            b'J' => buf.advance(2); Ok(EraseEOP),
            b'K' => buf.advance(2); Ok(EraseInput),
            b'L' => self.decode_lta_attn(2, buf, Clear),
            b'M' => buf.advance(2); Ok(NextLine),
            b'N' => buf.advance(2); Ok(InsertLine),
            b'O' => buf.advance(2); Ok(DeleteLine),
            b'P' => buf.decode_insert(buf),
            b'Q' => buf.advance(2); Ok(Delete),
            b'S' => buf.advance(2); Ok(Cancel), ,
            b'U' => self.decode_lta_attn(2, buf, PrintLineAttention),
            b'V' => self.decode_lta_attn(2, buf, PrintMsgAttention),
            b'W' => self.decode_lta_attn(2, buf, PrintAttention),
            b'X' => self.decode_buffer_address(buf),
            b'x' => self.decode_extended_buffer_address(buf),
            b'Y' => self.decode_cursor_address(buf),
            b'y' => self.decode_extended_cursor_address(buf),
            b'a' => self.decode_func_key(2, buf, F1)),
            b'b' => self.decode_func_key(2, buf, F2)),
            b'c' => self.decode_func_key(2, buf, F3)),
            b'd' => self.decode_func_key(2, buf, F4)),
            b'e' => self.decode_func_key(2, buf, F5)),
            b'f' => self.decode_func_key(2, buf, F6)),
            b'g' => self.decode_func_key(2, buf, F7)),
            b'h' => self.decode_func_key(2, buf, F8)),
            b'i' => self.decode_func_key(2, buf, F9)),
            b'j' => self.decode_func_key(2, buf, F10)),
            b'k' => self.decode_func_key(2, buf, F11)),
            b'l' => self.decode_func_key(2, buf, F12)),
            b' ' => self.decode_escape_space(buf),
            b'!' => self.decode_escape_exclamation(buf),
            b'"' => self.decode_escape_dquote(buf),
            b'&' => self.decode_escape_ampersand(buf),
            b'#' => self.decode_escape_hash(buf),
            b'%' => self.decode_escape_percent(buf),
            b'$' => self.decode_escape_dollar(buf),
            b'>' => self.decode_charset(Charbank::G0, buf),
            b'<' => self.decode_charset(Charbank::G1, buf),
            _ => buf.advance(1); Escape(buf[0])
        }
    }

    fn decode_charset(&self, bank: Charbank, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() == 2 {
            avail.reserve(3);
            Ok(None)
        } else {
            match buf[2] {
                b'@': buf.advance(3); Ok(SetCharbank(bank, Charset::ASCII)),
                b'A': buf.advance(3); Ok(SetCharbank(bank, Charset::Graphics)),
                b'B': buf.advance(3); Ok(SetCharbank(bank, Charset::ISO))
                _: buf.advance(1); Ok(Character(buf[0]))
            }
        }
    }

    fn decode_insert(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        match self.insert_mode {
            Mode => {
                if buf.len() < 3 {
                    buf.reserve(3);
                    Ok(None)
                } else {
                    buf.advance(3);
                    Ok(Insert(buf[0]))
                }
            },
            Character => {
                if buf.len() < 4 {
                    buf.reserve(4);
                    Ok(None)
                } else buf[2:3] == b' \x08' {
                    buf.advance(4);
                    Ok(InsertKey)
                } else {
                    buf.advance(1);
                    Ok(Character(buf[0]))
                }
            }
        }
    }

    fn decode_set_field_attribute(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < 4 {
            buf.reserve(4);
            Ok(None)
        } else {
            let pa1 = buf[2] as SetAttributeParam;
            let pa2 = buf[3] as SetFieldAttributeParam;
            buf.advance(4);
            Ok(SetFieldAttribute(pa1.display, pa1.intensity, pa1.blink,
                                  pa1.underline, pa1.video,
                                  pa2.numeric, pa2.protected, pa2.modified_tag))
        }
    }

    fn decode_set_field_attribute(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < 3 {
            buf.reserve(3);
            Ok(None)
        } else {
            let pa1 = buf[2] as SetAttributeParam;
            buf.advance(3);
            Ok(SetCharacterAttribute(pa1.display, pa1.intensity, pa1.blink,
                                      pa1.underline, pa1.video)
        }
    }

    fn decode_lta_attn(&self, len: u8, &mut BytesMut, wrap: Self::Item) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < len+1 {
            buf.reserve(len+1);
            Ok(None)
        } else match buf[len] {
            self.LTA => buf.advance(len+1); Ok(wrap()),
            _ => buf.advance(1); Ok(Character(buf[0]))
        }
    }

    fn decode_func_key(&self, len: u8, &mut BytesMut, wrap: FunctionKey) -> Results<Option<Self::Item>, Self::Error> {
        self.decode_lta_attn(len, FunctionKeyAttn(wrap))
    }

    fn decode_buffer_address(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        buf.advance(4);
        Ok(None)
    }

    fn decode_cursor_address(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        buf.advance(4);
        Ok(None)
    }
    fn decode_extended_buffer_address(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        buf.advance(6);
        Ok(None)
    }
    fn decode_extended_cursor_address(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {

        buf.advance(6);
        Ok(None)
    }

    fn decode_host_partion(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error>  {
        buf.advance(4);
        Ok(None)
        // SelectHostPartition {
    }

    fn decode_read_model(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error>  {
        buf.advance(5);
        Ok(None)
    }

    fn decode_extended_model(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error>  {
        buf.advance(9);
        Ok(None)
    }

    fn decode_read_status(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < 4 {
            buf.reserve(4);
            Ok(None)
        } else {
            let pa1 = buf[2] as ReadStatusParam1;
            let pa2 = buf[3] as ReadStatusParam2;
            buf.advance(4);
            Ok(ReadStatus(pa1.buffer_overrun,
                            pa1.parity_error,
                            pa1.command_error,
                            pa2.printing,
                            pa2.dtr,
                            pa2.connection))
        }
    }

    fn decode_escape_hash(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < 3 {
            avail.reserve(3);
            Ok(None)
        } else match buf[2] {
            b';' => buf.advance(3); Ok(DisplayHostMessage),
            b':' => buf.advance(3); Ok(DisplayMachineStatus),
            b'7' => self.decode_control4(buf),
            _ => buf.advance(1); Ok(Character(buf[0]))
        }
    }

    fn decode_escape_dollar(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < 3 {
            avail.reserve(3);
            Ok(None)
        } else match buf[2] {
            b'7' => self.decode_control5(buf),
            _ => buf.advance(1); Ok(Character(buf[0]))
        }
    }

    fn decode_escape_percent(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < 3 {
            avail.reserve(3);
            Ok(None)
        } else match buf[2] {
            b'7' => self.decode_control6(buf),
            _ => buf.advance(1); Ok(Character(buf[0]))
        }
    }

    fn decode_escape_ampersand(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < 3 {
            avail.reserve(3);
            Ok(None)
        } else match buf[2] {
            b'7' => self.decode_control7(buf),
            _ => buf.advance(1); Ok(Character(buf[0]))
        }
    }

    fn decode_escape_exclamation(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < 3 {
            avail.reserve(3);
            Ok(None)
        } else match buf[2] {
            b'6' => self.decode_terminal_id(buf),
            b'7' => self.decode_control2(buf),
            b'8' => self.decode_lta_attn(3, SendLine),
            b'L' => buf.advance(3); Ok(ClearAll),
            b'M' => buf.advance(3); Ok(ReverseIndex),
            b'a' => self.decode_func_key(3, buf, F13)),
            b'b' => self.decode_func_key(3, buf, F14)),
            b'c' => self.decode_func_key(3, buf, F15)),
            b'd' => self.decode_func_key(3, buf, F16)),
            b'e' => self.decode_func_key(3, buf, F17)),
            b'f' => self.decode_func_key(3, buf, F18)),
            b'g' => self.decode_func_key(3, buf, F19)),
            b'h' => self.decode_func_key(3, buf, F20)),
            b'i' => self.decode_func_key(3, buf, F21)),
            b'j' => self.decode_func_key(3, buf, F23)),
            b'k' => self.decode_func_key(3, buf, F23)),
            b'l' => self.decode_func_key(3, buf, F24)),
            b'm' => self.decode_lat_attn(3, PA1Attention),
            b'n' => self.decode_lat_attn(3, PA2Attention),
            b'o' => self.decode_lat_attn(3, PA3Attention),
            b'q' => self.decode_active_partition(buf)
            b'z' =>  buf.advance(3); ResetKey,
            _ => buf.advance(1); Ok(Character(buf[0]))
        }
    }

    fn decode_escape_dquote(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < 3 {
            avail.reserve(3);
            Ok(None)
        } else match buf[2] {
            b'6' => self.decode_extended_model(buf),
            b'7' => self.decode_control3(buf),
            b'A' => buf.advance(3); Ok(Jump),
            b'a' => self.decode_func_key(3, buf, F25)),
            b'b' => self.decode_func_key(3, buf, F26)),
            b'c' => self.decode_func_key(3, buf, F27)),
            b'd' => self.decode_func_key(3, buf, F28)),
            b'e' => self.decode_func_key(3, buf, F29)),
            b'f' => self.decode_func_key(3, buf, F30)),
            b'g' => self.decode_func_key(3, buf, F31)),
            b'h' => self.decode_func_key(3, buf, F33)),
            b'i' => self.decode_func_key(3, buf, F33)),
            b'j' => self.decode_func_key(3, buf, F34)),
            b'k' => self.decode_func_key(3, buf, F35)),
            b'l' => self.decode_func_key(3, buf, F36)),
            _ => buf.advance(1); Ok(Character(buf[0])),
        }
    }

    fn decode_escape_space(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error>  {
        if buf.len() < 3 {
            avail.reserve(3);
            Ok(None)
        } else match buf[2] {
            b'1' => buf.advance(3); Ok(ClearAllTabs),
            b'6' => self.decode_read_model(buf),
            b'7' => self.decode_control1(buf),
            b'8' => self.decode_lta_attn(3, SendMessage),
            b'M' => buf.advance(3); Ok(Index),
            b'q' => self.decode_host_partion(buf),
            b'W' => self.decode_lta_attn(2, PrintShiftKeyAttention),
            _ => buf.advance(1); Ok(Character(buf[0])),
        }
    }

    fn decode_control1(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < 6 {
            buf.reserve(6);
            Ok(None)
        } else {
            buf.advance(6);
            Ok(ReadControl1())
        }
    }
    fn decode_control2(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < 6 {
            buf.reserve(6);
            Ok(None)
        } else {
            buf.advance(6);
            Ok(ReadControl2())
        }
    }

    fn decode_control3(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < 6 {
            buf.reserve(6);
            Ok(None)
        } else {
            buf.advance(6);
            Ok(ReadControl3())
        }

    }

    fn decode_control4(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < 5 {
            buf.reserve(5);
            Ok(None)
        } else {
            buf.advance(5);
            Ok(ReadControl4())
        }
    }

    fn decode_control5(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < 8 {
            buf.reserve(8);
            Ok(None)
        } else match [y] {
            self.lta => {
                buf.advance(8)
                Ok(ReadControl5())
            },
            _ => buf.advance(1); Character(buf[0]);
        }

    }

    fn decode_control6(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < 8 {
            buf.reserve(8);
            Ok(None)
        } else match [y] {
            self.lta => {
                buf.advance(8)
                Ok(ReadControl6())
            },
            _ => buf.advance(1); Character(buf[0]);
        }
    }

    fn decode_control7(&self, buf: &mut BytesMut) -> Results<Option<Self::Item>, Self::Error> {
        if buf.len() < 8 {
            buf.reserve(8);
            Ok(None)
        } else match [y] {
            self.lta => {
                buf.advance(8)
                Ok(ReadControl7())
            },
            _ => buf.advance(1); Character(buf[0]);
        }
    }
}

enum Charset {
    ASCII = 64,
    ISO = 65
    Graphics = 66
}

struct CommandError {
    Fine = 0,
    Error = 1
    Undef1 = 2,
    Undef2 = 3
}
struct ReadStatusParam1 (
    #[6..=7] type: ParameterType,
    #[5]
    buffer_overrun: bool,
    #[4]
    parity_error: bool,
    #[3]
    0 reserved
    #[1..=2]
    error: CommandError
}

enum StatusPrinting {
    Idle = 0,
    Printing = 1
}

enum DTR {
    Ready = 0,
    Unready = 1
}

enum ConnectionMode {
    Local = 0,
    Online = 1
}
struct ReadStatusParam2 {
    #[6..=7] type: ParameterType
    #[5]
    printing: StatusPrinting,
    #4
    0 reserved
    #3
    dtr: DTR,
    #2
    0 reserved
    #1
    mode: ConnectionMode
}

enum Partition {
    A,
    B,
    C
}

enum IbmMessage {
    Character(u8),
    Escape(&[u8]),
    SwitchCharbank(bank: Charbank, charset: Charset),
    SetBufferAddress (row: u16, column: u16),
    SetCursorAddress (row: u16, column: u16),
    SetBufferExtendedAddress (row: u16, column: u16 )
    SetCursorExtendedAddress (row: u16, column: u16),
    InsertCharacter (insert: u8),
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
    ClearAllTab,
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
    DisplayHost,
    SetFieldAttribute(
        display: AttributeDisplay,
        intensity: AttributeIntensity,
        blink: AttributeBlink,
        underline: AttributeUnderline,
        video: AttributeVideo,
        numeric: bool, protected: bool, modified_tag: bool),
    SelectActivePartition(Parition),
    SelectHostPartition,
    JumpPartition,
    SendLine,
    SendPage,
    SendMessage,
    PrintLineKeyAttention,
    PrMsgKeyAttention,
    PrintKeyAttention,
    FunctionKeyAttention(key: FunctionKey)
    PA1Attention,
    PA2Attention,
    PA3Attention;
    ReadModel (
        keyboard: ModelKeyboard,
        communication: ModelCommunication
    ),
    ExtendedReadModel (
        type: ModelType
        logic_card: ModelLogicCard,
        keyboard: ModelKeyboard,
        cartridge: ModelCartridge,
        communication: ModelCommuication,
        microcode_version: u8
    ),
    ReadStatus (
        buffer_overrun: bool,
        parity_error: bool,
        command_error: CommandError,
        printing: PrintStatus,
        dtr_off: DTR,
        local: ConnectionMode
    ),
    ReadTerminalID (id: &[u8]),
    ReadControl1 (mode: ConfigOperatingMode, machine: ConfigMachineMode),
    ReadControl2(
        forcing_insert_line: ConfigForcingInsert,
        enter_key: ConfigEnterKeyFunc,
        crt_saver: ConfigCRTSaver,
        operator_transparent: ConfigOperatorTransparentMode,
        return_key: ConfigReturnKeyChar,
    ),
    ReadControl3 (
        scroll_temporary: ConfigScroll,
        line_wrap: ConfigLineWrap,
        auto_lf: ConfigAutoLF,
        ascii_lf_char: ConfigAsciiLFChar,
        scroll_permanent: ConfigScroll,
        insert: ConfigInsertType,
        tab_key: ConfigTabKeyFunc,
        return_key_func: ConfigReturnKeyFunc,
    ),
    ReadControl4 (
        send_key: ConfigSendFunc,
        null_suppress: ConfigNullSuppress,
        lock_keyboard: LockKeyboardMDT,
        send_data: ConfigSendDataFormat,
    ),
    ReadControl5 (
        line_speed: ConfigLineSpeed,
        interface: ConfigLineInterface,
        word_length: ConfigWordLength,
        parity: ConfigParity,
        line_control: ConfigLineControl,
        outbound_pacing: ConfigPacing,
        inbound_pacing: ConfigPacing,
        break: ConfigBreakSignal,
    ),
    ReadControl6 (
        line_speed: ConfigLineSpeed,
        interface: ConfigLineInterface,
        word_length: ConfigWordLength,
        parity: ConfigParity,
        outbound_pacing: ConfigPacing,
        inbound_pacing: ConfigPacing,
        inbound_passthrough: ConfigInboundPassthrough
    ),
    ReadControl7 (
        print_screen: bool,
        no_time_fill_char: bool,
        crlf_line_end: bool,
        null_suppression: bool,
        print_eol: bool,
        printer_charset: ConfigPrinterCharset,
        monitor_dtr: ConfigPrinterMonitor
    )
}
