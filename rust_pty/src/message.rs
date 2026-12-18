struct Character;
impl IbmMessage for Character {

}

struct Unknown;
impl IbmMessage for Unknown {

}

struct ReadControl1Response {
    mode: ConfigOperatingMode,
    machine: ConfigMachineMode,

};
impl IbmMessage for ReadControl1Response {
    const PREFIX [u8; 3] = b'\x1b 7';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct ReadControl2Response{
    forcing_insert_line: ConfigForcingInsert,
    enter_key: ConfigEnterKeyFunc,
    Configcrt_saver: ConfigCRTSaver,
    Configoperator_transparent: ConfigOperatorTransparentMode,
    return_key: ConfigReturnKeyChar,
};
impl IbmMessage for ReadControl2Response {
    const PREFIX [u8; 3] = b'\x1b!7';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct ReadControl3Response {
    scroll_temporary: ConfigScroll,
    line_wrap: ConfigLineWrap,
    auto_lf: ConfigAutoLF,
    ascii_lf_char: ConfigAsciiLFChar,
    scroll_permanent: ConfigScroll,
    insert: ConfigInsertType,
    tab_key: ConfigTabKeyFunc,
    return_key_func: ConfigReturnKeyFunc,
};
impl IbmMessage for ReadControl3Response {
    const PREFIX [u8; 3] = b'\x1b"7';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct ReadControl4Response {
    send_key: ConfigSendFunc,
    null_suppress: ConfigNullSuppress,
    lock_keyboard: LockKeyboardMDT,
    send_data: ConfigSendDataFormat,
};
impl IbmMessage for ReadControl4Response {
    const PREFIX [u8; 3] = b'\x1b#7';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct ReadControl5Response {
    line_speed: ConfigLineSpeed,
    interface: ConfigLineInterface,
    word_length: ConfigWordLength,
    parity: ConfigParity,
    line_control: ConfigLineControl,
    outbound_pacing: ConfigPacing,
    inbound_pacing: ConfigPacing,
    break: ConfigBreakSignal,
};
impl IbmMessage for ReadControl5Response {
    const PREFIX [u8; 3] = b'\x1b$7';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct ReadControl6Response {
    line_speed: ConfigLineSpeed,
    interface: ConfigLineInterface,
    word_length: ConfigWordLength,
    parity: ConfigParity,
    outbound_pacing: ConfigPacing,
    inbound_pacing: ConfigPacing,
    inbound_passthrough: ConfigInboundPassthrough
};
impl IbmMessage for ReadControl6Response {
    const PREFIX [u8; 3] = b'\x1b%7';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct ReadControl7Response {
    print_screen: bool,
    no_time_fill_char: bool,
    crlf_line_end: bool,
    null_suppression: bool,
    print_eol: bool,
    printer_charset: ConfigPrinterCharset,
    monitor_dtr: ConfigPrinterMonitor
};
impl IbmMessage for ReadControl7Response {
    const PREFIX [u8; 3] = b'\x1b&7';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct PrintShiftKeyAttention;
impl IbmMessage for PrintShiftKeyAttention {
    const PREFIX [u8; 3] = b'\x1b W';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct ResetKey;
impl IbmMessage for ResetKey {
    const PREFIX [u8; 3] = b'\x1b!z';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

enum ModelKeyboard {
    WithNumericKeypad = 0,
    WithoutNumericKeypad = 1
}

enum ModelCommunication {
    RS232 = 0,
    RS232_RS422 = 1
}
struct ReadModelResponse {
    keyboard: ModelKeyboard,
    communication: ModelCommunication
};
impl IbmMessage for ReadModelResponse {
    const PREFIX [u8; 3] = b'\x1b 6';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

enum ModelType {
    Model11 = 5,
    Model31 = 6
}

enum ModelLogicCard {
    Stage1 = 0,
    Stage2 = 1
}

enum ModelCartridge {
    None = 0,
    DEC = 2,
    WYSE = 3
}
struct ExtendedReadModelResponse {
    type: ModelType
    logic_card: ModelLogicCard,
    keyboard: ModelKeyboard,
    cartridge: ModelCartridge,
    communication: ModelCommuication,
    microcode_version: u8
};
impl IbmMessage for ExtendedReadModelResponse {
    const PREFIX [u8; 3] = b'\x1b"6';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct ReadStatusResponse {
    buffer_overrun: bool,
    parity_error: bool,
    command_error: bool,
    printing: bool,
    dtr_off: bool,
    local: bool
};
impl IbmMessage for ReadStatusResponse {
    const PREFIX [u8; 2] = b'\x1b6';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct ReadTerminalIDResponse {
    id: [u8; 20]
};
impl IbmMessage for ReadTerminalIDResponse {
    const PREFIX [u8; 3] = b'\x1b!6';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct CursorHome;
impl IbmMessage for CursorHome {
    const PREFIX [u8; 2] = b'\x1bH';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct Cur
impl IbmMessage for CursorUp {
    const PREFIX [u8; 2] = b'\x1bA';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct Curn;
impl IbmMessage for CursorDown {
    const PREFIX [u8; 2] = b'\x1bB';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct CursorRight;
impl IbmMessage for CursorRight {
    const PREFIX [u8; 2] = b'\x1bC';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct CursorLeft;
impl IbmMessage for CursorLeft {
    const PREFIX [u8; 2] = b'\x1bD';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}
struct SetBufferAddressResponse {
    row: u16,
    column: u16
};
impl IbmMessage for SetBufferAddressResponse {
    const PREFIX [u8; 2] = b'\x1bX';
}

struct SetCursorAddressResponse {
    row: u16,
    column: u16
};
impl IbmMessage for SetCursorAddressResponse {
    const PREFIX [u8; 2] = b'\x1bY';
}
struct SetBufferExtendedAddressResponse {
    row: u16,
    column: u16
};
impl IbmMessage for SetBufferExtendedAddressResponse {
    const PREFIX [u8; 2] = b'\x1bx';
}
struct SetCursorExtendedAddressResponse {
    row: u16,
    column: u16
};
impl IbmMessage for SetCursorExtendedAddressResponse {
    const PREFIX [u8; 2] = b'\x1by';
}

struct BackTab;
impl IbmMessage for BackTab {
    const PREFIX [u8; 2] = b'\x1b2';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct Clear;
impl IbmMessage for Clear {
    const PREFIX [u8; 2] = b'\x1bL';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct EraseEOL;
impl IbmMessage for EraseEOL {
    const PREFIX [u8; 2] = b'\x1bI';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct EraseEOP;
impl IbmMessage for EraseEOP {
    const PREFIX [u8; 2] = b'\x1bJ';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct EraseInput;
impl IbmMessage for EraseInput {
    const PREFIX [u8; 2] = b'\x1bK';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct Delete;
impl IbmMessage for Delete {
    const PREFIX [u8; 2] = b'\x1bQ';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct DeleteLine;
impl IbmMessage for DeleteLine {
    const PREFIX [u8; 2] = b'\x1bO';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct InsertCharacter {
    insert: u8
};
impl IbmMessage for InsertCharacter {
    const PREFIX [u8; 2] = b'\x1bP';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct InsertKey;
impl IbmMessage for InsertKey {
    const PREFIX [u8; 4] = b'\x1bP \x08';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct InsertLine;
impl IbmMessage for InsertLine {
    const PREFIX [u8; 2] = b'\x1bN';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct DisplayHost;
impl IbmMessage for DisplayHost {
    const PREFIX [u8; 3] = b'\x1b#;';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct WriteHost;
impl IbmMessage for WriteHost {
    const PREFIX [u8; 2] = b'\x1b=';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct SetFieldAttributeResponse;
impl IbmMessage for SetFieldAttributeResponse {
    const PREFIX [u8; 2] = b'\x1b3';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct SelectActivePartitionResponse;
impl IbmMessage for SelectActivePartitionResponse {
    const PREFIX [u8; 3] = b'\x1b!q';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct SelectHostPartitionResponse;
impl IbmMessage for SelectHostPartitionResponse {
    const PREFIX [u8; 3] = b'\x1b q';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct JumpPartitionResponse;
impl IbmMessage for JumpPartitionResponse {
    const PREFIX [u8; 3] = b'\x1b"A';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct SendLineResponse;
impl IbmMessage for SendLineResponse {
    const PREFIX [u8; 3] = b'\x1b!8';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct SendPageResponse;
impl IbmMessage for SendPageResponse {
    const PREFIX [u8; 2] = b'\x1b8';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct Read;
impl IbmMessage for Read {
    const PREFIX [u8; 3] = b'\x1b 8';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct SendResponse;
impl IbmMessage for SendResponse {
    const PREFIX [u8; 3] = b'\x1b 8';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct PrintLineKeyAttention;
impl IbmMessage for PrintLineKeyAttention {
    const PREFIX [u8; 2] = b'\x1bU';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct PrMsgKeyAttention;
impl IbmMessage for PrMsgKeyAttention {
    const PREFIX [u8; 2] = b'\x1bV';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}

struct PrintKeyAttention;
impl IbmMessage for PrintKeyAttention {
    const PREFIX [u8; 2] = b'\x1bW';
    fn decode(&mut self, r: &mut BytesMut) -> io::Result<Option<&[u8]>> {
    }
}
struct FunctionKeyAID1;
impl IbmMessage for ConfigFunctionKeyAID1 {
    const PREFIX [u8; 2] = b'\x1ba';

}
struct FunctionKeyAID13;
impl IbmMessage for ConfigFunctionKeyAID13 {
    const PREFIX [u8; 3] = b'\x1b!a';

}
struct FunctionKeyAID25;
impl IbmMessage for ConfigFunctionKeyAID25 {
    const PREFIX [u8; 3] = b'\x1b"a';

}
struct FunctionKeyAID2;
impl IbmMessage for ConfigFunctionKeyAID2 {
    const PREFIX [u8; 2] = b'\x1bb';

}
struct FunctionKeyAID14;
impl IbmMessage for ConfigFunctionKeyAID14 {
    const PREFIX [u8; 3] = b'\x1b!b';

}
struct FunctionKeyAID26;
impl IbmMessage for ConfigFunctionKeyAID26 {
    const PREFIX [u8; 3] = b'\x1b"b';

}
struct FunctionKeyAID3;
impl IbmMessage for ConfigFunctionKeyAID3 {
    const PREFIX [u8; 2] = b'\x1bc';

}
struct FunctionKeyAID15;
impl IbmMessage for ConfigFunctionKeyAID15 {
    const PREFIX [u8; 3] = b'\x1b!c';

}
struct FunctionKeyAID27;
impl IbmMessage for ConfigFunctionKeyAID27 {
    const PREFIX [u8; 3] = b'\x1b"c';

}
struct FunctionKeyAID4;
impl IbmMessage for ConfigFunctionKeyAID4 {
    const PREFIX [u8; 2] = b'\x1bd';

}
struct FunctionKeyAID16;
impl IbmMessage for ConfigFunctionKeyAID16 {
    const PREFIX [u8; 3] = b'\x1b!d';

}
struct FunctionKeyAID28;
impl IbmMessage for ConfigFunctionKeyAID28 {
    const PREFIX [u8; 3] = b'\x1b"d';

}
struct FunctionKeyAID5;
impl IbmMessage for ConfigFunctionKeyAID5 {
    const PREFIX [u8; 2] = b'\x1be';

}
struct FunctionKeyAID17;
impl IbmMessage for ConfigFunctionKeyAID17 {
    const PREFIX [u8; 3] = b'\x1b!e';

}
struct FunctionKeyAID29;
impl IbmMessage for ConfigFunctionKeyAID29 {
    const PREFIX [u8; 3] = b'\x1b"e';

}
struct FunctionKeyAID6;
impl IbmMessage for ConfigFunctionKeyAID6 {
    const PREFIX [u8; 2] = b'\x1bf';

}
struct FunctionKeyAID18;
impl IbmMessage for ConfigFunctionKeyAID18 {
    const PREFIX [u8; 3] = b'\x1b!f';

}
struct FunctionKeyAID30;
impl IbmMessage for ConfigFunctionKeyAID30 {
    const PREFIX [u8; 3] = b'\x1b"f';

}
struct FunctionKeyAID7;
impl IbmMessage for ConfigFunctionKeyAID7 {
    const PREFIX [u8; 2] = b'\x1bg';

}
struct FunctionKeyAID19;
impl IbmMessage for ConfigFunctionKeyAID19 {
    const PREFIX [u8; 3] = b'\x1b!g';

}
struct FunctionKeyAID31;
impl IbmMessage for ConfigFunctionKeyAID31 {
    const PREFIX [u8; 3] = b'\x1b"g';

}
struct FunctionKeyAID8;
impl IbmMessage for ConfigFunctionKeyAID8 {
    const PREFIX [u8; 2] = b'\x1bh';

}
struct FunctionKeyAID20;
impl IbmMessage for ConfigFunctionKeyAID20 {
    const PREFIX [u8; 3] = b'\x1b!h';

}
struct FunctionKeyAID32;
impl IbmMessage for ConfigFunctionKeyAID32 {
    const PREFIX [u8; 3] = b'\x1b"h';

}
struct FunctionKeyAID9;
impl IbmMessage for ConfigFunctionKeyAID9 {
    const PREFIX [u8; 2] = b'\x1bi';

}
struct FunctionKeyAID21;
impl IbmMessage for ConfigFunctionKeyAID21 {
    const PREFIX [u8; 3] = b'\x1b!i';

}
struct FunctionKeyAID33;
impl IbmMessage for ConfigFunctionKeyAID33 {
    const PREFIX [u8; 3] = b'\x1b"i';

}
struct FunctionKeyAID10;
impl IbmMessage for ConfigFunctionKeyAID10 {
    const PREFIX [u8; 2] = b'\x1bj';

}
struct FunctionKeyAID22;
impl IbmMessage for ConfigFunctionKeyAID22 {
    const PREFIX [u8; 3] = b'\x1b!j';

}
struct FunctionKeyAID34;
impl IbmMessage for ConfigFunctionKeyAID34 {
    const PREFIX [u8; 3] = b'\x1b"j';

}
struct FunctionKeyAID11;
impl IbmMessage for ConfigFunctionKeyAID11 {
    const PREFIX [u8; 2] = b'\x1bk';

}
struct FunctionKeyAID23;
impl IbmMessage for ConfigFunctionKeyAID23 {
    const PREFIX [u8; 3] = b'\x1b!k';

}
struct FunctionKeyAID35;
impl IbmMessage for ConfigFunctionKeyAID35 {
    const PREFIX [u8; 3] = b'\x1b"k';

}
struct FunctionKeyAID12;
impl IbmMessage for ConfigFunctionKeyAID12 {
    const PREFIX [u8; 2] = b'\x1bl';

}
struct FunctionKeyAID24;
impl IbmMessage for ConfigFunctionKeyAID24 {
    const PREFIX [u8; 3] = b'\x1b!l';

}
struct FunctionKeyAID36;
impl IbmMessage for ConfigFunctionKeyAID36 {
    const PREFIX [u8; 3] = b'\x1b"l';

}
struct PA1AID;
impl IbmMessage for PA1AID {
    const PREFIX [u8; 3] = b'\x1b!m';

}
struct PA2AID;
impl IbmMessage for PA2AID {
    const PREFIX [u8; 3] = b'\x1b!n';

}
struct PA3AID;
impl IbmMessage for PA3AID {
    const PREFIX [u8; 3] = b'\x1b!o';

}
