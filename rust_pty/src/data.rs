use bitbybit::*;

#[repr(u8)]
#[derive(Debug)]
pub enum Charset {
    ASCII = 64,
    ISO = 65,
    Graphics = 66,
}

#[derive(Debug)]
pub enum Charbank {
    G0,
    G1,
}

#[bitenum(u2, exhaustive = false)]
#[derive(Debug)]
pub enum Parameter {
    Intermediate = 1,
    Final = 3,
}

#[repr(u8)]
#[derive(Debug)]
pub enum OpSpec {
    Replace = 0x60,
    Or = 0x61,
    And = 0x62,
    Del = 0x7f,
}

#[repr(u8)]
#[derive(Debug)]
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
    SP = 0x20,
}

#[allow(non_camel_case_types)]
#[bitenum(u7, exhaustive = false)]
#[derive(Default, Debug)]
pub enum ConfigMachineMode {
    #[default]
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
    SYSATTACH = 120,
}

#[bitenum(u2, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigOperatingMode {
    #[default]
    Block = 2,
    Echo = 0,
    Character = 1,
    SysAttach = 3,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigForcingInsertLine {
    #[default]
    Disabled = 0,
    Enabled = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigForcingInsertChar {
    #[default]
    Disabled = 0,
    Enabled = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigEnterKeyFunc {
    #[default]
    Return = 1,
    Send = 0,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigCRTSaver {
    #[default]
    Enabled = 1,
    Disabled = 0,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigOperatorFieldAttribute {
    #[default]
    Disabled = 1,
    Reserved = 0,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigOperatorTransparentMode {
    #[default]
    Enabled = 0,
    Disabled = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigReturnKeyChar {
    #[default]
    CR,
    CRLF,
}

#[bitenum(u2, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigScroll {
    None = 0,
    #[default]
    Jump = 1,
    Smooth = 2,
    Unused = 3, // Smooth slow?
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigLineWrap {
    Off = 0,
    #[default]
    On = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigAutoLF {
    #[default]
    On = 1,
    Off = 0,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigAsciiLFChar {
    #[default]
    LF,
    NL,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum InsertMode {
    #[default]
    Mode = 0,
    Character = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigTabKeyFunc {
    #[default]
    Field = 0,
    Column = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigReturnKeyFunc {
    #[default]
    Field = 0,
    Newline = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigSendFunc {
    #[default]
    Send = 0,
    SendLine = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigNullSuppress {
    #[default]
    On = 1,
    Off = 0,
}
#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum LockKeyboardMDT {
    #[default]
    Off = 0,
    On = 1,
}
#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigSendDataFormat {
    #[default]
    Text = 0,
    AID = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum LineStopBits {
    #[default]
    One = 0,
    Two = 1,
}

#[bitenum(u5, exhaustive = false)]
#[derive(Default, Debug)]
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
    #[default]
    B9600 = 14,
    B19200 = 15,
    B38400 = 16,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum LineInterface {
    #[default]
    RS232 = 1,
    RS422 = 0,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum LineWordLength {
    #[default]
    Seven = 0,
    Eight = 1,
}

#[bitenum(u3, exhaustive = false)]
#[derive(Default, Debug)]
pub enum LineParity {
    #[default]
    Odd = 3,
    Even = 4,
    None = 0,
    Mark = 2,
    Space = 1,
}

#[bitenum(u2, exhaustive = false)]
#[derive(Default, Debug)]
pub enum LineControl {
    #[default]
    PRTS = 1,
    CRTS = 0,
    IPRTS = 2,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum LineBreakSignal {
    #[default]
    MS500 = 1,
    MS170 = 0,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum LinePacing {
    #[default]
    Enabled = 1,
    Disabled = 0,
}

#[bitenum(u2, exhaustive = true)]
#[derive(Default, Debug)]
pub enum LineLTA {
    #[default]
    ETX = 0,
    CR = 1,
    EOT = 2,
    DC3 = 3,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum ConfigInboundPassthrough {
    #[default]
    Disabled = 0,
    Enabled = 1,
}

#[bitenum(u2, exhaustive = false)]
#[derive(Default, Debug)]
pub enum ConfigPrinterCharset {
    #[default]
    National = 0,
    All = 3,
}

#[bitenum(u4, exhaustive = false)]
#[derive(Debug)]
pub enum ConfigPrinterMonitor {
    NoMonitor = 1,
    Monitor = 5,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum AttributeDisplay {
    #[default]
    Visible = 0,
    Hidden = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum AttributeIntensity {
    #[default]
    Normal = 0,
    High = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum AttributeBlink {
    #[default]
    Off = 0,
    On = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum AttributeUnderline {
    #[default]
    Off = 0,
    On = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum AttributeVideo {
    #[default]
    Normal = 0,
    Reverse = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum FieldNumeric {
    #[default]
    No = 0,
    Yes = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum FieldProtected {
    #[default]
    Unprotected = 0,
    Protected = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum FieldModified {
    #[default]
    NotModified = 0,
    Modified = 1,
}

#[bitfield(u8, default = 0x40)]
pub struct AttributeParam {
    #[bits(5..=6, w)]
    parameter: Parameter,
    #[bit(4, rw)]
    display: AttributeDisplay,
    #[bit(3, rw)]
    intensity: AttributeIntensity,
    #[bit(2, rw)]
    blink: AttributeBlink,
    #[bit(1, rw)]
    underline: AttributeUnderline,
    #[bit(0, rw)]
    video: AttributeVideo,
}

impl AttributeParam {
    pub fn set(
        display: AttributeDisplay,
        intensity: AttributeIntensity,
        blink: AttributeBlink,
        underline: AttributeUnderline,
        video: AttributeVideo,
    ) -> AttributeParam {
        AttributeParam::builder()
            .with_parameter(Parameter::Final)
            .with_display(display)
            .with_intensity(intensity)
            .with_blink(blink)
            .with_underline(underline)
            .with_video(video)
            .build()
    }
    pub fn set_mask(
        display: Option<AttributeDisplay>,
        intensity: Option<AttributeIntensity>,
        blink: Option<AttributeBlink>,
        underline: Option<AttributeUnderline>,
        video: Option<AttributeVideo>,
    ) -> (AttributeParam, OpSpec) {
        let param = AttributeParam::builder()
            .with_parameter(Parameter::Intermediate)
            .with_display(display.unwrap_or(AttributeDisplay::Visible))
            .with_intensity(intensity.unwrap_or(AttributeIntensity::Normal))
            .with_blink(blink.unwrap_or(AttributeBlink::Off))
            .with_underline(underline.unwrap_or(AttributeUnderline::Off))
            .with_video(video.unwrap_or(AttributeVideo::Normal))
            .build();
        (param, OpSpec::Or)
    }
    pub fn clear_mask(
        display: Option<AttributeDisplay>,
        intensity: Option<AttributeIntensity>,
        blink: Option<AttributeBlink>,
        underline: Option<AttributeUnderline>,
        video: Option<AttributeVideo>,
    ) -> (AttributeParam, OpSpec) {
        let param = AttributeParam::builder()
            .with_parameter(Parameter::Intermediate)
            .with_display(display.unwrap_or(AttributeDisplay::Hidden))
            .with_intensity(intensity.unwrap_or(AttributeIntensity::High))
            .with_blink(blink.unwrap_or(AttributeBlink::On))
            .with_underline(underline.unwrap_or(AttributeUnderline::On))
            .with_video(video.unwrap_or(AttributeVideo::Reverse))
            .build();
        (param, OpSpec::And)
    }
    pub fn update_display(display: AttributeDisplay) -> (AttributeParam, OpSpec) {
        match display {
            AttributeDisplay::Visible => Self::clear_mask(Some(display), None, None, None, None),
            AttributeDisplay::Hidden => Self::set_mask(Some(display), None, None, None, None),
        }
    }
    pub fn update_intensity(intensity: AttributeIntensity) -> (AttributeParam, OpSpec) {
        match intensity {
            AttributeIntensity::Normal => Self::clear_mask(None, Some(intensity), None, None, None),
            AttributeIntensity::High => Self::set_mask(None, Some(intensity), None, None, None),
        }
    }
    pub fn update_blink(blink: AttributeBlink) -> (AttributeParam, OpSpec) {
        match blink {
            AttributeBlink::Off => Self::clear_mask(None, None, Some(blink), None, None),
            AttributeBlink::On => Self::set_mask(None, None, Some(blink), None, None),
        }
    }
    pub fn update_underline(underline: AttributeUnderline) -> (AttributeParam, OpSpec) {
        match underline {
            AttributeUnderline::Off => Self::clear_mask(None, None, None, Some(underline), None),
            AttributeUnderline::On => Self::set_mask(None, None, None, Some(underline), None),
        }
    }
    pub fn update_video(video: AttributeVideo) -> (AttributeParam, OpSpec) {
        match video {
            AttributeVideo::Normal => Self::clear_mask(None, None, None, None, Some(video)),
            AttributeVideo::Reverse => Self::set_mask(None, None, None, None, Some(video)),
        }
    }
}

#[bitfield(u8)]
pub struct FieldAttributeParam {
    #[bits(5..=6, w)]
    parameter: Parameter,
    #[bit(3, rw)]
    numeric: bool,
    #[bit(1, rw)]
    protected: bool,
    #[bit(0, rw)]
    modified_tag: bool,
}

#[bitenum(u10, exhaustive = false)]
#[derive(Debug)]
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
    F33 = 64,
    F34 = 96,
    F35 = 128,
    F36 = 160,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Default, Debug)]
pub enum FunctionKeyFormat {
    #[default]
    AID = 0,
    Text = 1,
}

#[bitfield(u8, default = 0x4)]
pub struct FunctionKeyFormatParam {
    #[bits(5..=6, w)]
    param_fn: Parameter,
    #[bit(0, w)]
    format: FunctionKeyFormat,
}

#[bitfield(u16, default = 0x40)]
pub struct FunctionKeyParam {
    #[bits(13..=14, w)]
    param_fn: Parameter,
    #[bits(5..=6, w)]
    param_fnx: Parameter,
    #[bits([0..=4, 7..=12], w)]
    key: FunctionKey,
}

#[bitenum(u2, exhaustive = true)]
#[derive(Debug)]
pub enum CommandError {
    Fine = 0,
    Error = 1,
    Undef1 = 2,
    Undef2 = 3,
}

#[bitfield(u8)]
pub struct ReadStatusParam1 {
    #[bits(5..=6, w)]
    kind: Parameter,
    #[bit(4, r)]
    buffer_overrun: bool,
    #[bit(3, r)]
    parity_error: bool,
    #[bits(0..=1, r)]
    error: CommandError,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Debug)]
pub enum PrintStatus {
    Idle = 0,
    Printing = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Debug)]
pub enum DTR {
    Ready = 0,
    Unready = 1,
}

#[bitenum(u1, exhaustive = true)]
#[derive(Debug)]
pub enum ConnectionMode {
    Local = 0,
    Online = 1,
}

// #[bitfield(u8)]
// pub struct ReadStatusParam2 {
//     #[bits(6..=7, rw)] kind: Result<Parameter, UInt<u8, 2>>,
//     #[bit(5, rw)] printing: PrintStatus,
//     #[bit(3, rw)] dtr: DTR,
//     #[bit(1, rw)] mode: ConnectionMode
// }

#[derive(Debug)]
pub enum Partition {
    A,
    B,
    C,
}

#[bitenum(u4, exhaustive = false)]
#[derive(Debug)]
pub enum ModelNumber {
    Model11 = 5,
    Model31 = 6,
}

#[bitenum(u2, exhaustive = false)]
#[derive(Debug)]
pub enum ModelCommunication {
    RS232 = 0,
    RS422 = 1,
}

#[bitenum(u4, exhaustive = false)]
#[derive(Debug)]
pub enum ModelCartridge {
    None = 0,
    DEC = 2,
    WYSE = 3,
}

#[bitenum(u2, exhaustive = false)]
#[derive(Debug)]
pub enum ModelLogicCard {
    Stage1 = 0,
    Stage2 = 1,
}

#[bitenum(u2, exhaustive = false)]
#[derive(Debug)]
pub enum ModelKeyboard {
    NumericKey = 0,
    WithoutNumericKey = 1,
}

fn decode_address_part(a: u8) -> u8 {
    a - 0x20 + 1
}

pub fn decode_address(d: [u8; 2]) -> [u8; 2] {
    [decode_address_part(d[0]), decode_address_part(d[1])]
}

fn encode_address_part(a: u8) -> u8 {
    a - 1 + 0x20
}
pub fn encode_address(row: u8, column: u8) -> [u8; 2] {
    [encode_address_part(row), encode_address_part(column)]
}

fn encode_extended_address_part(a: u8) -> [u8; 2] {
    let off = a - 1;
    let pl = (off % 32) + 0x20;
    let ph = (off / 32) + 0x20;
    [ph, pl]
}

pub fn encode_extended_address(row: u8, column: u8) -> [u8; 4] {
    let [prh, prl] = encode_extended_address_part(row);
    let [pch, pcl] = encode_extended_address_part(column);
    [prh, prl, pch, pcl + 0x20]
}
fn decode_extended_address_part(a: [u8; 2]) -> u8 {
    let ph = a[0];
    let pl = a[1];
    (ph - 0x20) * 32 + (pl - 0x20) + 1
}

pub fn decode_extended_address(d: [u8; 4]) -> [u8; 2] {
    let pr: [u8; 2] = [d[0], d[1]];
    let pc: [u8; 2] = [d[2], d[3] - 0x20];
    [
        decode_extended_address_part(pr),
        decode_extended_address_part(pc),
    ]
}
