use bitbybit::*;
use arbitrary_int::*;

pub enum Charset {
    ASCII = 64,
    ISO = 65,
    Graphics = 66
}

pub enum Charbank {
    G0,
    G1
}

pub enum LTA {
    ETX = 0x03,
    CR = 0x0d,
    EOT = 0x04,
    DC3 = 0x13,
}

#[bitenum(u2, exhaustive = false)]
pub enum Parameter {
    Intermediate = 1,
    Final = 3
}

pub enum OpSpec {
    Replace = 0x60,
    Or = 0x61,
    And = 0x62,
    Del = 0x7f,
}

pub enum C0 {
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

#[allow(non_camel_case_types)]
#[bitenum(u7, exhaustive = false)]
pub enum ConfigMachineMode {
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

#[bitenum(u2, exhaustive = true)]
pub enum ConfigOperatingMode {
    Block = 2,
    Echo = 0,
    Character = 1,
    SysAttach = 3
}


#[bitenum(u1, exhaustive = true)]
pub enum ConfigForcingInsertLine {
    Enabled = 1,
    Disabled = 0
}

#[bitenum(u1, exhaustive = true)]
pub enum ConfigForcingInsertChar {
    Enabled = 1,
    Disabled = 0
}

#[bitenum(u1, exhaustive = true)]
pub enum ConfigEnterKeyFunc {
    Send = 0,
    Return = 1
}

#[bitenum(u1, exhaustive = true)]
pub enum ConfigCRTSaver {
    Enabled = 1,
    Disabled = 0
}

#[bitenum(u1, exhaustive = true)]
pub enum ConfigOperatorTransparentMode {
    Enabled,
    Disabled
}

#[bitenum(u1, exhaustive = true)]
pub enum ConfigReturnKeyChar {
    CR,
    CRLF
}

#[bitenum(u2, exhaustive = true)]
pub enum ConfigScroll {
    None = 0,
    Jump = 1,
    Smooth = 2,
    Unused = 3
}

#[bitenum(u1, exhaustive = true)]
pub enum ConfigLineWrap {
    Off = 0,
    On = 1
}

#[bitenum(u1, exhaustive = true)]
pub enum ConfigAutoLF {
    On = 1,
    Off = 0
}

#[bitenum(u1, exhaustive = true)]
pub enum ConfigAsciiLFChar {
    LF,
    NL
}

#[bitenum(u1, exhaustive = true)]
pub enum InsertMode {
    Mode = 0,
    Character = 1
}

#[bitenum(u1, exhaustive = true)]
pub enum ConfigTabKeyFunc {
    Field = 0,
    Column = 1
}

#[bitenum(u1, exhaustive = true)]
pub enum ConfigReturnKeyFunc {
    Field = 0,
    Newline = 1
}

#[bitenum(u1, exhaustive = true)]
pub enum ConfigSendFunc {
    Send = 0,
    SendLine = 1
}

#[bitenum(u1, exhaustive = true)]
pub enum ConfigNullSuppress {
    On = 1,
    Off = 0
}
#[bitenum(u1, exhaustive = true)]
pub enum LockKeyboardMDT{
    Off = 0,
    On = 1
}
#[bitenum(u1, exhaustive = true)]
pub enum ConfigSendDataFormat{
    Text = 0,
    AID = 1
}


#[bitenum(u1, exhaustive = true)]
pub enum LineStopBits {
    One = 0,
    Two = 1
}

#[bitenum(u5, exhaustive = false)]
pub enum LineSpeed {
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

#[bitenum(u1, exhaustive = true)]
pub enum LineInterface {
    RS232 = 1,
    RS422 = 0
}

#[bitenum(u1, exhaustive = true)]
pub enum LineWordLength {
    Seven = 0,
    Eight = 1
}

#[bitenum(u3, exhaustive = false)]
pub enum LineParity {
    Odd = 3,
    Even = 4,
    None = 0,
    Mark = 2,
    Space= 1
}

#[bitenum(u2, exhaustive = false)]
pub enum LineControl {
    PRTS = 1,
    CRTS = 0,
    IPRTS = 2
}

#[bitenum(u1, exhaustive = true)]
pub enum LineBreakSignal {
    MS500 = 1,
    MS170 = 0
}

#[bitenum(u1, exhaustive = true)]
pub enum LinePacing {
    Enabled = 1,
    Disabled = 0
}

#[bitenum(u2, exhaustive = true)]
pub enum LineLTA {
    ETX = 0,
    CR = 1,
    EOT = 2,
    DC3 = 3
}

#[bitenum(u1, exhaustive = true)]
pub enum ConfigInboundPassthrough {
    Disabled = 0,
    Enabled = 1
}

#[bitenum(u2, exhaustive = false)]
pub enum ConfigPrinterCharset {
    National = 0,
    All = 3
}

#[bitenum(u4, exhaustive = false)]
pub enum ConfigPrinterMonitor {
    NoMonitor = 1,
    Monitor = 5
}

#[bitenum(u1, exhaustive = true)]
pub enum AttributeDisplay {
    Normal = 0,
    Hidden = 1
}

#[bitenum(u1, exhaustive = true)]
pub enum AttributeIntensity {
    Normal = 0,
    High = 1
}

#[bitenum(u1, exhaustive = true)]
pub enum AttributeBlink {
    Off = 0,
    On = 1
}

#[bitenum(u1, exhaustive = true)]
pub enum AttributeUnderline {
    Off = 0,
    On = 1
}

#[bitenum(u1, exhaustive = true)]
pub enum AttributeVideo {
    Normal = 0,
    Reverse = 1
}

#[bitenum(u1, exhaustive = true)]
pub enum FieldNumeric {
    No = 0,
    Yes = 1
}

#[bitenum(u1, exhaustive = true)]
pub enum FieldProtected {
    Unprotected = 0,
    Protected = 1
}

#[bitenum(u1, exhaustive = true)]
pub enum FieldModified {
    NotModified = 0,
    Modified = 1
}

// #[bitfield(u8)]
// pub struct SetAttributeParam {
//     #[bits(6..=7, rw)]
//     parameter: Parameter,
//     #[bit(5,rw)]
//     visible: AttributeDisplay,
//     #[bit(4,rw)]
//     intensity: AttributeIntensity,
//     #[bit(3,rw)]
//     blink: AttributeBlink,
//     #[bit(2,rw)]
//     underline: AttributeUnderline,
//     #[bit(1,rw)]
//     video: AttributeVideo
// }

// #[bitfield(u8)]
// pub struct SetFieldAttributeParam {
//     #[bits(6..=7, rw)]
//     parameter: Parameter,
//     #[bit(4, rw)]
//     numeric: bool,
//     #[bit(2,rw)]
//     protected: bool,
//     #[bit(1,rw)]
//     modified_tag: bool
// }

#[bitenum(u10, exhaustive = false)]
pub enum FunctionKey {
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
    F11 = 11,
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
    F25 = 25,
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

#[bitenum(u1, exhaustive = true)]
pub enum ConfigFunctionKeyKind {
    AID = 0,
    Text = 1
}
#[bitenum(u2, exhaustive = true)]
pub enum CommandError {
    Fine = 0,
    Error = 1,
    Undef1 = 2,
    Undef2 = 3
}

// #[bitfield(u8)]
// pub struct ReadStatusParam1 {
//     #[bits(6..=7, rw)] kind: Result<Parameter, UInt<u8, 2>>,
//     #[bit(5, rw)]
//     buffer_overrun: bool,
//     #[bit(4, rw)]
//     parity_error: bool,
//     #[bits(1..=2, rw)]
//     error: Result<CommandError, UInt<u8, 2>>
// }

#[bitenum(u1, exhaustive = true)]
pub enum PrintStatus {
    Idle = 0,
    Printing = 1
}

#[bitenum(u1, exhaustive = true)]
pub enum DTR {
    Ready = 0,
    Unready = 1
}

#[bitenum(u1, exhaustive = true)]
pub enum ConnectionMode {
    Local = 0,
    Online = 1
}

// #[bitfield(u8)]
// pub struct ReadStatusParam2 {
//     #[bits(6..=7, rw)] kind: Result<Parameter, UInt<u8, 2>>,
//     #[bit(5, rw)] printing: PrintStatus,
//     #[bit(3, rw)] dtr: DTR,
//     #[bit(1, rw)] mode: ConnectionMode
// }

pub enum Partition {
    A,
    B,
    C
}

#[bitenum(u4, exhaustive = false)]
pub enum ModelNumber {
    Model11 = 5,
    Model31 = 6
}

#[bitenum(u2, exhaustive = false)]
pub enum ModelCommunication {
    RS232 = 0,
    RS422 = 1
}

#[bitenum(u4, exhaustive = false)]
pub enum ModelCartridge {
    None = 0,
    DEC = 2,
    WYSE = 3
}


#[bitenum(u2, exhaustive = false)]
pub enum ModelLogicCard {
    Stage1 = 0,
    Stage2 = 1
}

#[bitenum(u2, exhaustive = false)]
pub enum ModelKeyboard {
    NumericKey = 0,
    WithoutNumericKey = 1
}
