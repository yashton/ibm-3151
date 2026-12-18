use tokio_util::bytes::{Buf, BufMut, BytesMut};
use tokio::io;
use tokio_util::codec::{Decoder, Encoder, FramedWrite, FramedRead};

enum LTA {
    ETX = 0x03,
    CR = 0x0d,
    EOT = 0x04,
    DC3 = 0x13,
}

enum ParameterType {
    Intermediate = 1,
    Final = 3
}

enum OpSpec {
    Replace = 0x60,
    Or = 0x61,
    And = 0x62,
    Del = 0x7f,
}

enum C0 {
    NUL = 0x00,
    SOH = 0x01,
    STX = 0x02,
    ETX = 0x03,
    EOT = 0x04,
    ENQ = 0x05,
    ACK = 0x06,
    BEL = 0x07,
    BS = 0x08,
    HT = 0x09,
    LF = 0x0a,
    VT = 0x0b,
    FF = 0x0c,
    CR = 0x0d,
    SO = 0x0e,
    SI = 0x0f,
    DLE = 0x10,
    DC1 = 0x11,
    DC2 = 0x12,
    DC3 = 0x13,
    DC4 = 0x14,
    NAK = 0x15,
    SYN = 0x16,
    ETB = 0x17,
    CAN = 0x18,
    EM = 0x19,
    SUB = 0x1a,
    ESC = 0x1b,
    FS = 0x1c,
    GS = 0x1d,
    RS = 0x1e,
    US = 0x1f,
    SP = 0x20
}

enum ConfigMachineMode {
    IBM3151 = 0,
    IBM3101 = 1,
    ADM_3A = 2,
    ADM_5 = 3,
    ADDS_VP_A2 = 4,
    HZ_1500 = 5,
    TVI_910 = 6,
    TVI_925 = 7,
    TVI_920 = 15,
    VT220_C7 = 47,
    VT220_C8 = 55,
    VT100 = 63,
    VT52 = 71,
    SYSATTACH = 120
}

enum ConfigOperatingMode {
    Block = 2,
    Echo = 0,
    Character = 1,
    SysAttach =3
}

struct SetControl1 {
    mode: ConfigOperatingMode,
    machine: ConfigMachineMode,
    op: OpSpec
};
impl IbmCommand for SetControl1 {
    const PREFIX [u8;3] = b'\x1b 9';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReadControl1;
impl IbmCommand for ReadControl1 {
    const PREFIX [u8;3] = b'\x1b 7';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

enum ConfigForcingInsertLine {
    Enabled = 1,
    Disabled = 0
}

enum ConfigForcingInsertChar {
    Enabled = 1,
    Disabled = 0
}

enum ConfigEnterKeyFunc {
    Send = 0,
    Return = 1
}

enum ConfigCRTSaver {
    Enabled,
    Disabled
}

enum ConfigOperatorTransparentMode {
    Enabled,
    Disabled
}

enum ConfigReturnKeyChar {
    CR,
    CRLF
}

struct SetControl2 {
    forcing_insert_line: ConfigForcingInsert,
    enter_key: ConfigEnterKeyFunc,
    crt_saver: ConfigCRTSaver,
    operator_transparent: ConfigOperatorTransparentMode,
    return_key: ConfigReturnKeyChar,
    op: OpSpec
}

impl IbmCommand for SetControl2 {
    const PREFIX [u8; 3] = b'\x1b!9';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReadControl2;
impl IbmCommand for ReadControl2 {
    const PREFIX [u8; 3] = b'\x1b!7';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

enum ConfigScroll {
    None = 0,
    Jump = 1,
    Smooth = 2
}

enum ConfigLineWrap {
    Off,
    On
}

enum ConfigAutoLF {
    Off,
    On
}

enum ConfigAsciiLFChar {
    LF,
    NL
}

enum InsertMode {
    Mode,
    Character
}

enum ConfigTabKeyFunc {
    Field,
    Column
}

enum ConfigReturnKeyFunc {
    Field,
    Newline
}

struct SetControl3 {
    scroll_temporary: ConfigScroll,
    line_wrap: ConfigLineWrap,
    auto_lf: ConfigAutoLF,
    ascii_lf_char: ConfigAsciiLFChar,
    scroll_permanent: ConfigScroll,
    insert: InsertMode,
    tab_key: ConfigTabKeyFunc,
    return_key_func: ConfigReturnKeyFunc,
    op: OpSpec
};

impl IbmCommand for SetControl3 {
    const PREFIX [u8; 3] = b'\x1b"9';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReadControl3;
impl IbmCommand for ReadControl3 {
    const PREFIX [u8; 3] = b'\x1b"7';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

enum ConfigSendFunc {
    Send,
    SendLine
}

enum ConfigNullSuppress {
    Off,
    On
}
enum LockKeyboardMDT{
    Off,
    On
}
enum ConfigSendDataFormat{
    Text,
    AID
}

struct SetControl4 {
    send_key: ConfigSendFunc,
    null_suppress: ConfigNullSuppress,
    lock_keyboard: LockKeyboardMDT,
    send_data: ConfigSendDataFormat,
    op: OpSpec
};
impl IbmCommand for SetControl4 {
    const PREFIX [u8; 3] = b'\x1b#9';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReadControl4;
impl IbmCommand for ReadControl4 {
    const PREFIX [u8; 3] = b'\x1b#7';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

enum LineStopBits {
    One = 0,
    Two = 2
}

enum LineSpeed {
    B50 = 0,
    B75 = 1,
    B110 = 2,
    B134 = 3,
    B150 = 4,
    B200 = 5,
    B300 = 6,
    B600 = 7,
    B1200 = 8,
    B1800 = 9,
    B2400 = 10,
    B3600 = 11,
    B4800 = 12,
    B9600 = 14,
    B19200 = 15,
    B38400 = 16
}

enum LineInterface {
    RS232 = 1,
    RS422 = 0
}

enum LineWordLength {
    Seven = 0,
    Eight = 1
}

enum LineParity {
    Odd = 3,
    Even = 4,
    None = 0,
    Mark = 2,
    Space= 1
}

enum LineControl {
    PRTS = 1,
    CRTS = 0,
    IPRTS = 2
}

enum LineBreakSignal {
    MS500 = 1,
    MS170 = 0
}

enum LinePacing {
    Enabled = 1,
    Disabled = 0
}

struct SetControl5 {
    line_speed: LineSpeed,
    interface: LineInterface,
    word_length: LineWordLength,
    parity: LineParity,
    line_control: LineControl,
    break: LineBreakSignal,
    turnaround: LTA
    op: OpSpec
}
impl IbmCommand for SetControl5 {
    const PREFIX [u8; 3] = b'\x1b$9';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReadControl5;
impl IbmCommand for ReadControl5 {
    const PREFIX [u8; 3] = b'\x1b$7';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

enum ConfigInboundPassthrough {
    Disabled = 0,
    Enabled = 1
}

struct SetControl6 {
    line_speed: LineSpeed,
    interface: LineInterface,
    word_length: LineWordLength,
    parity: LineParity,
    outbound_pacing: LinePacing,
    inbound_pacing: LinePacing,
    inbound_passthrough: ConfigInboundPassthrough,
    op: OpSpec
};
impl IbmCommand for SetControl6 {
    const PREFIX [u8; 3] = b'\x1b%9';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReadControl6;
impl IbmCommand for ReadControl6 {
    const PREFIX [u8; 3] = b'\x1b%7';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

enum ConfigPrinterCharset {
    National = 0,
    All = 3
}

enum ConfigPrinterMonitor {
    NoMonitor = 1,
    Monitor = 5
}

struct SetControl7 {
    printer_charset: ConfigPrinterCharset,
    monitor_dtr: ConfigPrinterMonitor,
    op: OpSpec
}
impl IbmCommand for SetControl7 {
    const PREFIX [u8; 3] = b'\x1b&9';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReadControl7;
impl IbmCommand for ReadControl7 {
    const PREFIX [u8; 3] = b'\x1b&7';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct EnablePrintKeyAttention;
impl IbmCommand for EnablePrintKeyAttention {
    const PREFIX [u8; 3] = b'\x1b):';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct DisablePrintKeyAttention;
impl IbmCommand for DisablePrintKeyAttention {
    const PREFIX [u8; 3] = b'\x1b);';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct EnableResetKeyAttention;
impl IbmCommand for EnableResetKeyAttention {
    const PREFIX [u8; 3] = b'\x1b(:';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct DisableResetKeyAttention;
impl IbmCommand for DisableResetKeyAttention {
    const PREFIX [u8; 3] = b'\x1b(;';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct KeyboardLock;
impl IbmCommand for KeyboardLock {
    const PREFIX [u8; 2] = b'\x1b:';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct KeyboardUnlock;
impl IbmCommand for KeyboardUnlock {
    const PREFIX [u8; 2] = b'\x1b;';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ResetKeyboardLock;
impl IbmCommand for ResetKeyboardLock {
    const PREFIX [u8; 3] = b'\x1b!S';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReadModel;impl IbmCommand for ReadModel {
    const PREFIX [u8; 3] = b'\x1b 6';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReadModelExtended;
impl IbmCommand for ReadModelExtended {
    const PREFIX [u8; 3] = b'\x1b"6';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReadStatus;
impl IbmCommand for ReadStatus {
    const PREFIX [u8; 2] = b'\x1b6';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReadTerminalId;
impl IbmCommand for ReadTerminalId {
    const PREFIX [u8; 3] = b'\x1b!6';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct Cancel;
impl IbmCommand for Cancel {
    const PREFIX [u8; 2] = b'\x1bS';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ResetialState;
impl IbmCommand for ResetToInitialState {
    const PREFIX [u8; 3] = b'\x1b S';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct Curso
impl IbmCommand for CursorHome {
    const PREFIX [u8; 2] = b'\x1bH';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct CursorUp;
impl IbmCommand for CursorUp {
    const PREFIX [u8; 2] = b'\x1bA';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct CursorDown;
impl IbmCommand for CursorDown {
    const PREFIX [u8; 2] = b'\x1bB';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct CursorRight;
impl IbmCommand for CursorRight {
    const PREFIX [u8; 2] = b'\x1bC';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct CursorLeft;
impl IbmCommand for CursorLeft {
    const PREFIX [u8; 2] = b'\x1bD';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct Index;
impl IbmCommand for Index {
    const PREFIX [u8; 3] = b'\x1b M';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReverseIndex;
impl IbmCommand for ReverseIndex {
    const PREFIX [u8; 3] = b'\x1b!M';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct InsertCursor;
impl IbmCommand for InsertCursor {
    const PREFIX [u8; 2] = b'\x1bZ';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct NextLine;
impl IbmCommand for NextLine {
    const PREFIX [u8; 2] = b'\x1bM';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReadCursorAddress;
impl IbmCommand for ReadCursorAddress {
    const PREFIX [u8; 2] = b'\x1b5';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ResetBufferAddressMode;
impl IbmCommand for ResetBufferAddressMode {
    const PREFIX [u8; 3] = b'\x1b Z';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SetBufferAddress {
    row: u16,
    column: u16
};
impl IbmCommand for SetBufferAddress {
    const PREFIX [u8; 2] = b'\x1bX';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SetCursorAddress {
    row: u16,
    column: u16
};
impl IbmCommand for SetCursorAddress {
    const PREFIX [u8; 2] = b'\x1bY';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SetBufferExtendedAddress {
    row: u16,
    column: u16
};
impl IbmCommand for SetBufferExtendedAddress {
    const PREFIX [u8; 2] = b'\x1bx';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SetCursorExtendedAddress {
    row: u16,
    column: u16
};
impl IbmCommand for SetCursorExtendedAddress {
    const PREFIX [u8; 2] = b'\x1by';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SetColumnTab;
impl IbmCommand for SetColumnTab {
    const PREFIX [u8; 2] = b'\x1b0';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ClearColumnTab;
impl IbmCommand for ClearColumnTab {
    const PREFIX [u8; 2] = b'\x1b1';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ClearAllColumnTab;
impl IbmCommand for ClearAllColumnTab {
    const PREFIX [u8; 3] = b'\x1b 1';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct BackTab;
impl IbmCommand for BackTab {
    const PREFIX [u8; 2] = b'\x1b2';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ClearAll;
impl IbmCommand for ClearAll {
    const PREFIX [u8; 3] = b'\x1b!L';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ClearPage;
impl IbmCommand for ClearPage {
    const PREFIX [u8; 2] = b'\x1bL';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct EraseEOL;
impl IbmCommand for EraseEOL {
    const PREFIX [u8; 2] = b'\x1bI';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct EraseEOP;
impl IbmCommand for EraseEOP {
    const PREFIX [u8; 2] = b'\x1bJ';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct EraseInput;
impl IbmCommand for EraseInput {
    const PREFIX [u8; 2] = b'\x1bK';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct DeleteCharacter;
impl IbmCommand for DeleteCharacter {
    const PREFIX [u8; 2] = b'\x1bQ';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct DeleteLine;
impl IbmCommand for DeleteLine {
    const PREFIX [u8; 2] = b'\x1bO';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct InsertCharacter {
    insert: u8
};
impl IbmCommand for InsertCharacter {
    const PREFIX [u8; 2] = b'\x1bP';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct InsertLine;
impl IbmCommand for InsertLine {
    const PREFIX [u8; 2] = b'\x1bN';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct DisplayHostMessage {
    message: &[u8]
};
impl IbmCommand for DisplayHostMessage {
    const PREFIX [u8; 3] = b'\x1b#;';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct WriteHostMessage;
impl IbmCommand for WriteHostMessage {
    const PREFIX [u8; 2] = b'\x1b=';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct WriteSendMark;
impl IbmCommand for WriteSendMark {
    const PREFIX [u8; 2] = b'\x1bE';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

#[bitenum(u1, exhaustive = true)]
enum AttributeDisplay {
    Normal = 0,
    Hidden = 1
}

#[bitenum(u1, exhaustive = true)]
enum AttributeIntensity {
    Normal = 0,
    High = 1
}

#[bitenum(u1, exhaustive = true)]
enum AttributeBlink {
    Off = 0,
    On = 1
}

#[bitenum(u1, exhaustive = true)]
enum AttributeUnderline {
    Off = 0,
    On = 1
}

#[bitenum(u1, exhaustive = true)]
enum AttributeVideo {
    Normal = 0,
    Reverse = 1
}

#[bitenum(u1, exhaustive = true)]
enum FieldNumeric {
    No = 0,
    Yes = 1
}

#[bitenum(u1, exhaustive = true)]
enum FieldProtected {
    Unprotected = 0,
    Protected = 1
}

#[bitenum(u1, exhaustive = true)]
enum FieldModified {
    NotModified = 0,
    Modified = 1
}

#bitfield(u8)
struct SetAttributeParam {
    #[6..=7]
    type: ParameterType
    #[5]
    display: AttributeDisplay,
    #[4]
    intensity: AttributeIntensity,
    #[3]
    blink: AttributeBlink,
    #[2]
    underline: AttributeUnderline,
    #[1]
    video: AttributeVideo
}

#bitfield(u8)
struct SetFieldAttributeParam {
    #[6..=7]
    type: ParameterType
    #[5] 0 reserved
    #4
    numeric: bool,
    #[3] 0 reserved
    #[2]
    protected: bool,
    #[1]
    modified_tag: bool
}

struct SetFieldAttribute {
    display: AttributeDisplay,
    intensity: AttributeIntensity,
    blink: AttributeBlink,
    underline: AttributeUnderline,
    video: AttributeVideo,
    numeric:  FieldNumeric,
    protected:  FieldProtected,
    modified: FieldModified,
    op: OpSpec
};
impl IbmCommand for SetFieldAttribute {
    const PREFIX [u8; 2] = b'\x1b3';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SetCharacterAttribute {
    display: AttributeDisplay,
    intensity: AttributeIntensity,
    blink: AttributeBlink,
    underline: AttributeUnderline,
    video: AttributeVideo,
    op: OpSpec
};
impl IbmCommand for SetCharacterAttribute {
    const PREFIX [u8; 2] = b'\x1b4';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct EnableDefaultField;
impl IbmCommand for EnableDefaultField {
    const PREFIX [u8; 3] = b'\x1b\':';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct DisableDefaultField;
impl IbmCommand for DisableDefaultField {
    const PREFIX [u8; 3] = b'\x1b\';';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct EnableFieldAttributeVisible;
impl IbmCommand for EnableFieldAttributeVisible {
    const PREFIX [u8; 3] = b'\x1b,:';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct DisableFieldAttributeVisible;
impl IbmCommand for DisableFieldAttributeVisible {
    const PREFIX [u8; 3] = b'\x1b,;';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct EnableHostProtect;
impl IbmCommand for EnableHostProtect {
    const PREFIX [u8; 3] = b'\x1b&:';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct DisableHostProtect;
impl IbmCommand for DisableHostProtect {
    const PREFIX [u8; 3] = b'\x1b&;';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct EnableReadUnprotectedField;
impl IbmCommand for EnableReadUnprotectedField {
    const PREFIX [u8; 3] = b'\x1b%:';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct DisableReadUnprotectedField;
impl IbmCommand for DisableReadUnprotectedField {
    const PREFIX [u8; 3] = b'\x1b%;';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct EnableWriteNull;
impl IbmCommand for EnableWriteNull {
    const PREFIX [u8; 3] = b'\x1b":';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct DisableWriteNull;
impl IbmCommand for DisableWriteNull {
    const PREFIX [u8; 3] = b'\x1b";';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct CreateViewport24x80;
impl IbmCommand for CreateViewport24x80 {
    const PREFIX [u8; 8] = b'\x1b r!!8"P';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct CreateViewport25x80;
impl IbmCommand for CreateViewport25x80 {
    const PREFIX [u8; 8] = b'\x1b r!!9"P';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct CreateViewport24x132;
impl IbmCommand for CreateViewport24x132 {
    const PREFIX [u8; 8] = b'\x1b r!!8$D';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct CreateViewport25x132;
impl IbmCommand for CreateViewport25x132 {
    const PREFIX [u8; 8] = b'\x1b r!!9$D';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct CreateDoubleViewport {
    height: (u8, u8)
};
impl IbmCommand for CreateDoubleViewport {
     const PREFIX [u8; 5] = b'\x1b r"!';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct CreateTripleViewport {
    height: (u8, u8, u8)
};
impl IbmCommand for CreateTripleViewport {
    const PREFIX [u8; 5] = b'\x1b r#!';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SelectActivePartitionA;
impl IbmCommand for SelectActivePartitionA {
    const PREFIX [u8; 4] = b'\x1b!qA';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SelectActivePartitionB;
impl IbmCommand for SelectActivePartitionB {
    const PREFIX [u8; 3] = b'\x1b!qB';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SelectActivePartitionC;
impl IbmCommand for SelectActivePartitionC {
    const PREFIX [u8; 3] = b'\x1b!qC';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SelectHostPartitionA;
impl IbmCommand for SelectHostPartitionA {
    const PREFIX [u8; 3] = b'\x1bqA';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SelectHostPartitionB;
impl IbmCommand for SelectHostPartitionB {
    const PREFIX [u8; 3] = b'\x1bqB';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SelectHostPartitionC;
impl IbmCommand for SelectHostPartitionC {
    const PREFIX [u8; 3] = b'\x1bqC';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct JumpPartition;
impl IbmCommand for JumpPartition {
    const PREFIX [u8; 3] = b'\x1b"A';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct EnablePartitionSeparator;
impl IbmCommand for EnablePartitionSeparator {
    const PREFIX [u8; 3] = b'\x1b+:';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct DisablePartitionSeparator;
impl IbmCommand for DisablePartitionSeparator {
    const PREFIX [u8; 3] = b'\x1b+;';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct EnableOIADivider;
impl IbmCommand for EnableOIADivider {
    const PREFIX [u8; 3] = b'\x1b*:';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct DisableOIADivider;
impl IbmCommand for DisableOIADivider {
    const PREFIX [u8; 3] = b'\x1b*;';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct DisplayMachineStatus;
impl IbmCommand for DisplayMachineStatus {
    const PREFIX [u8; 3] = b'\x1b#:';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReadLine;
impl IbmCommand for ReadLine {
    const PREFIX [u8; 3] = b'\x1b!8';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReadPage;
impl IbmCommand for ReadPage {
    const PREFIX [u8; 2] = b'\x1b8';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReadMessage;
impl IbmCommand for ReadMessage {
    const PREFIX [u8; 3] = b'\x1b 8';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ReadAll;
impl IbmCommand for ReadAll {
    const PREFIX [u8; 3] = b'\x1b#8';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct PrintLine;
impl IbmCommand for PrintLine {
    const PREFIX [u8; 2] = b'\x1bU';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct PrintScreen;
impl IbmCommand for PrintScreen {
    const PREFIX [u8; 3] = b'\x1b W';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct PrintMessage;
impl IbmCommand for PrintMessage {
    const PREFIX [u8; 2] = b'\x1bV';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct PrintViewport;
impl IbmCommand for PrintViewport {
    const PREFIX [u8; 2] = b'\x1bW';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

enum FunctionKey {
    F1 = 1,
    F2 = 2,
    F3 = 3,
    F4 = 4,
    F5 = 5,
    F6 = 6,
    F7 = 7,
    F8 = 8,
    F9 = 9,
    F10 = 10,
    F11 = 11
    F12 = 12,
    F13 = 13,
    F14 = 14,
    F15 = 15,
    F16 = 16,
    F17 = 17,
    F18 = 18,
    F19 = 19,
    F20 = 20,
    F21 = 21,
    F22 = 22,
    F23 = 23,
    F24 = 24,
    F26 = 26,
    F27 = 27,
    F28 = 28,
    F29 = 29,
    F30 = 30,
    F31 = 31,
    F32 = 32,
    F33 = 33,
    F34 = 34,
    F35 = 35,
    F36 = 36
}

enum ConfigFunctionKeyType {
    AID = 0,
    Text = 1
}

struct LoadProgrammableFunctionKey {
    key: FunctionKey,
    type: ConfigFunctionKeyType,
    text: &[u8]
};
impl IbmCommand for LoadProgrammableFunctionKey {
    const PREFIX [u8; 3] = b'\x1b!=';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SetAllDefaultFunctionKeys;
impl IbmCommand for SetAllDefaultFunctionKeys {
    const PREFIX [u8; 3] = b'\x1b t';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SetDefaultFunctionKey {
    key: FunctionKey
}
impl IbmCommand for SetDefaultFunctionKey {
    const PREFIX [u8; 2] = b'\x1bt';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SelectCharacterSetG0Ascii;
impl IbmCommand for SelectCharacterSetG0Ascii {
    const PREFIX [u8; 3] = b'\x1b<@';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SelectCharacterSetG1Ascii;
impl IbmCommand for SelectCharacterSetG1Ascii {
    const PREFIX [u8; 3] = b'\x1b>@';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SelectCharacterSetG0Special;
impl IbmCommand for SelectCharacterSetG0Special {
    const PREFIX [u8; 3] = b'\x1b<A';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SelectCharacterSetG1Special;
impl IbmCommand for SelectCharacterSetG1Special {
    const PREFIX [u8; 3] = b'\x1b>A';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SelectCharacterSetG0Extra;
impl IbmCommand for SelectCharacterSetG0Extra {
    const PREFIX [u8; 3] = b'\x1b<;
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct SelectCharacterSetG1Extra;
impl IbmCommand for SelectCharacterSetG1Extra {
    const PREFIX [u8; 3] = b'\x1b>;
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct BeginOutboundTrace;
impl IbmCommand for BeginOutboundTrace {
    const PREFIX [u8; 3] = b'\x1b :';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct EndOutboundTrace;
impl IbmCommand for EndOutboundTrace {
    const PREFIX [u8; 3] = b'\x1b ;';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct MandatoryDisconnect;
impl IbmCommand for MandatoryDisconnect {
    const PREFIX [u8; 2] = b'\x10\x04';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct EnterTransparentMode;
impl IbmCommand for EnterTransparentMode {
    const PREFIX [u8; 2] = b'\x10\x02';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct ExitTransparentMode;
impl IbmCommand for ExitTransparentMode {
    const PREFIX [u8; 2] = b'\x10\x03';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct BeginPassThrough;
impl IbmCommand for BeginPassThrough {
    const PREFIX [u8; 2] = b'\x10\x12';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

struct EndPassThrough;
impl IbmCommand for EndPassThrough {
    const PREFIX [u8; 2] = b'\x10\x14';
    fn encode(&self, &t: Write) -> io::Result<usize> {
        t.write(&PREFIX)
    }
}

trait IbmCommand {
    fn encode(&self, t: Write) -> Result<usize, Error>;
}

impl IbmComand for C0 {
    fn encode(&self, t: Write) -> Result<usize, Error> {
         let byte = self as u8; 2
         t.write(slice.from_ref(byte))
    }
}
