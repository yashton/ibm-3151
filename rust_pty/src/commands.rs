use tokio_util::bytes::{Buf, BufMut, BytesMut};
use tokio::io;
use std::io::Write;
use tokio_util::codec::{Decoder, Encoder, FramedWrite, FramedRead};
use crate::data::*;
use std::slice;

pub trait IbmCommand {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize>;
}

// impl IbmCommand for C0 {
//     fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
//          let byte = *self as u8;
//          t.write(slice::from_ref(&byte))
//     }
// }

pub struct SetControl1 {
    mode: ConfigOperatingMode,
    machine: ConfigMachineMode,
    op: OpSpec
}

impl SetControl1 {
    const PREFIX: &[u8;3] = b"\x1b 9";
}
impl IbmCommand for SetControl1 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        Ok(0)
        // t.write(Self::PREFIX)
    }
}

pub struct ReadControl1;
impl ReadControl1 {
    const PREFIX: &[u8;3] = b"\x1b 7";
}
impl IbmCommand for ReadControl1 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub enum ConfigForcingInsert {
    None,
    Force
}

pub struct SetControl2 {
    forcing_insert_line: ConfigForcingInsert,
    enter_key: ConfigEnterKeyFunc,
    crt_saver: ConfigCRTSaver,
    operator_transparent: ConfigOperatorTransparentMode,
    return_key: ConfigReturnKeyChar,
    op: OpSpec
}

impl SetControl2 {
    const PREFIX: &[u8; 3] = b"\x1b!9";
}
impl IbmCommand for SetControl2 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        Ok(0)
    }
}

pub struct ReadControl2;
impl ReadControl2 {
    const PREFIX: &[u8; 3] = b"\x1b!7";
}
impl IbmCommand for ReadControl2 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SetControl3 {
    scroll_temporary: ConfigScroll,
    line_wrap: ConfigLineWrap,
    auto_lf: ConfigAutoLF,
    ascii_lf_char: ConfigAsciiLFChar,
    scroll_permanent: ConfigScroll,
    insert: InsertMode,
    tab_key: ConfigTabKeyFunc,
    return_key_func: ConfigReturnKeyFunc,
    op: OpSpec
}

impl SetControl3 {
    const PREFIX: &[u8; 3] = b"\x1b\"9";
}
impl IbmCommand for SetControl3 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        Ok(0)
    }
}

pub struct ReadControl3;
impl ReadControl3 {
    const PREFIX: &[u8; 3] = b"\x1b\"7";
}
impl IbmCommand for ReadControl3 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SetControl4 {
    send_key: ConfigSendFunc,
    null_suppress: ConfigNullSuppress,
    lock_keyboard: LockKeyboardMDT,
    send_data: ConfigSendDataFormat,
    op: OpSpec
}

impl SetControl4 {
    const PREFIX: &[u8; 3] = b"\x1b#9";
}

impl IbmCommand for SetControl4 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        Ok(0)
    }
}

pub struct ReadControl4;
impl ReadControl4 {
    const PREFIX: &[u8; 3] = b"\x1b#7";
}
impl IbmCommand for ReadControl4 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SetControl5 {
    line_speed: LineSpeed,
    interface: LineInterface,
    word_length: LineWordLength,
    parity: LineParity,
    line_control: LineControl,
    break_signal: LineBreakSignal,
    turnaround: LineLTA,
    op: OpSpec
}
impl SetControl5 {
    const PREFIX: &[u8; 3] = b"\x1b$9";
}
impl IbmCommand for SetControl5 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        Ok(0)
    }
}

pub struct ReadControl5;
impl ReadControl5 {
    const PREFIX: &[u8; 3] = b"\x1b$7";
}
impl IbmCommand for ReadControl5 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SetControl6 {
    line_speed: LineSpeed,
    interface: LineInterface,
    word_length: LineWordLength,
    parity: LineParity,
    outbound_pacing: LinePacing,
    inbound_pacing: LinePacing,
    inbound_passthrough: ConfigInboundPassthrough,
    op: OpSpec
}
impl SetControl6 {
    const PREFIX: &[u8; 3] = b"\x1b%9";
}
impl IbmCommand for SetControl6 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        Ok(0)
    }
}

pub struct ReadControl6;
impl ReadControl6 {
    const PREFIX: &[u8; 3] = b"\x1b%7";
}
impl IbmCommand for ReadControl6 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SetControl7 {
    printer_charset: ConfigPrinterCharset,
    monitor_dtr: ConfigPrinterMonitor,
    op: OpSpec
}
impl SetControl7 {
    const PREFIX: &[u8; 3] = b"\x1b&9";
}
impl IbmCommand for SetControl7 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        Ok(0)
    }
}

pub struct ReadControl7;
impl ReadControl7 {
    const PREFIX: &[u8; 3] = b"\x1b&7";
}
impl IbmCommand for ReadControl7 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct EnablePrintKeyAttention;
impl EnablePrintKeyAttention {
    const PREFIX: &[u8; 3] = b"\x1b):";
}
impl IbmCommand for EnablePrintKeyAttention {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct DisablePrintKeyAttention;
impl DisablePrintKeyAttention {
    const PREFIX: &[u8; 3] = b"\x1b);";
}
impl IbmCommand for DisablePrintKeyAttention {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct EnableResetKeyAttention;
impl EnableResetKeyAttention {
    const PREFIX: &[u8; 3] = b"\x1b(:";
}
impl IbmCommand for EnableResetKeyAttention {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct DisableResetKeyAttention;
impl DisableResetKeyAttention {
    const PREFIX: &[u8; 3] = b"\x1b(;";
}
impl IbmCommand for DisableResetKeyAttention {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct KeyboardLock;
impl KeyboardLock {
    const PREFIX: &[u8; 2] = b"\x1b:";
}
impl IbmCommand for KeyboardLock {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct KeyboardUnlock;
impl KeyboardUnlock {
    const PREFIX: &[u8; 2] = b"\x1b;";
}
impl IbmCommand for KeyboardUnlock {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ResetKeyboardLock;
impl ResetKeyboardLock {
    const PREFIX: &[u8; 3] = b"\x1b!S";
}
impl IbmCommand for ResetKeyboardLock {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ReadModel;
impl ReadModel {
    const PREFIX: &[u8; 3] = b"\x1b 6";

}
impl IbmCommand for ReadModel {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ReadModelExtended;
impl ReadModelExtended {
    const PREFIX: &[u8; 3] = b"\x1b\"6";
}
impl IbmCommand for ReadModelExtended {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ReadStatus;
impl ReadStatus {
    const PREFIX: &[u8; 2] = b"\x1b6";
}
impl IbmCommand for ReadStatus {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ReadTerminalId;
impl ReadTerminalId {
    const PREFIX: &[u8; 3] = b"\x1b!6";
}
impl IbmCommand for ReadTerminalId {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct Cancel;
impl Cancel {
    const PREFIX: &[u8; 2] = b"\x1bS";
}
impl IbmCommand for Cancel {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ResetToInitialState;
impl ResetToInitialState {
    const PREFIX: &[u8; 3] = b"\x1b S";
}
impl IbmCommand for ResetToInitialState {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct CursorHome;
impl CursorHome {
    const PREFIX: &[u8; 2] = b"\x1bH";
}
impl IbmCommand for CursorHome {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct CursorUp;
impl CursorUp {
    const PREFIX: &[u8; 2] = b"\x1bA";
}
impl IbmCommand for CursorUp {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct CursorDown;
impl CursorDown {
    const PREFIX: &[u8; 2] = b"\x1bB";
}
impl IbmCommand for CursorDown {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct CursorRight;
impl CursorRight {
    const PREFIX: &[u8; 2] = b"\x1bC";
}
impl IbmCommand for CursorRight {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct CursorLeft;
impl CursorLeft {
    const PREFIX: &[u8; 2] = b"\x1bD";
}
impl IbmCommand for CursorLeft {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct Index;
impl Index {
    const PREFIX: &[u8; 3] = b"\x1b M";
}
impl IbmCommand for Index {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ReverseIndex;
impl ReverseIndex {
    const PREFIX: &[u8; 3] = b"\x1b!M";
}
impl IbmCommand for ReverseIndex {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct InsertCursor;
impl InsertCursor {
    const PREFIX: &[u8; 2] = b"\x1bZ";
}
impl IbmCommand for InsertCursor {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct NextLine;
impl NextLine {
    const PREFIX: &[u8; 2] = b"\x1bM";
}
impl IbmCommand for NextLine {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ReadCursorAddress;
impl ReadCursorAddress {
    const PREFIX: &[u8; 2] = b"\x1b5";
}
impl IbmCommand for ReadCursorAddress {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ResetBufferAddressMode;
impl ResetBufferAddressMode {
    const PREFIX: &[u8; 3] = b"\x1b Z";
}
impl IbmCommand for ResetBufferAddressMode {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SetBufferAddress {
    row: u16,
    column: u16
}

impl SetBufferAddress {
    const PREFIX: &[u8; 2] = b"\x1bX";
}
impl IbmCommand for SetBufferAddress {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        // t.write(Self::PREFIX);
        Ok(0)
    }
}

pub struct SetCursorAddress {
    row: u16,
    column: u16
}
impl SetCursorAddress {
    const PREFIX: &[u8; 2] = b"\x1bY";
}
impl IbmCommand for SetCursorAddress {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        // t.write(Self::PREFIX)
        Ok(0)
    }
}

pub struct SetBufferExtendedAddress {
    row: u16,
    column: u16
}
impl SetBufferExtendedAddress {
    const PREFIX: &[u8; 2] = b"\x1bx";
}
impl IbmCommand for SetBufferExtendedAddress {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        // t.write(Self::PREFIX)
        Ok(0)
    }
}

pub struct SetCursorExtendedAddress {
    row: u16,
    column: u16
}
impl SetCursorExtendedAddress {
    const PREFIX: &[u8; 2] = b"\x1by";
}
impl IbmCommand for SetCursorExtendedAddress {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        // t.write(Self::PREFIX)
        Ok(0)
    }
}

pub struct SetColumnTab;
impl SetColumnTab {
    const PREFIX: &[u8; 2] = b"\x1b0";
}
impl IbmCommand for SetColumnTab {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ClearColumnTab;
impl ClearColumnTab {
    const PREFIX: &[u8; 2] = b"\x1b1";
}
impl IbmCommand for ClearColumnTab {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ClearAllColumnTab;
impl ClearAllColumnTab {
    const PREFIX: &[u8; 3] = b"\x1b 1";
}
impl IbmCommand for ClearAllColumnTab {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct BackTab;
impl BackTab {
    const PREFIX: &[u8; 2] = b"\x1b2";
}
impl IbmCommand for BackTab {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ClearAll;
impl ClearAll {
    const PREFIX: &[u8; 3] = b"\x1b!L";
}
impl IbmCommand for ClearAll {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ClearPage;
impl ClearPage {
    const PREFIX: &[u8; 2] = b"\x1bL";
}
impl IbmCommand for ClearPage {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct EraseEOL;
impl EraseEOL {
    const PREFIX: &[u8; 2] = b"\x1bI";
}
impl IbmCommand for EraseEOL {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct EraseEOP;
impl EraseEOP {
    const PREFIX: &[u8; 2] = b"\x1bJ";
}
impl IbmCommand for EraseEOP {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct EraseInput;
impl EraseInput {
    const PREFIX: &[u8; 2] = b"\x1bK";
}
impl IbmCommand for EraseInput {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct DeleteCharacter;
impl DeleteCharacter {
    const PREFIX: &[u8; 2] = b"\x1bQ";
}
impl IbmCommand for DeleteCharacter {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct DeleteLine;
impl DeleteLine {
    const PREFIX: &[u8; 2] = b"\x1bO";
}
impl IbmCommand for DeleteLine {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct InsertCharacter {
    insert: u8
}
impl InsertCharacter {
    const PREFIX: &[u8; 2] = b"\x1bP";
}
impl IbmCommand for InsertCharacter {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)?;
        t.write(slice::from_ref(&self.insert))
    }
}

pub struct InsertLine;
impl InsertLine {
    const PREFIX: &[u8; 2] = b"\x1bN";
}
impl IbmCommand for InsertLine {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct DisplayHostMessage {
    message: [u8]
}
impl DisplayHostMessage {
    const PREFIX: &[u8; 3] = b"\x1b#;";
}
impl IbmCommand for DisplayHostMessage {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct WriteHostMessage {
    message: [u8]
}
impl WriteHostMessage {
    const PREFIX: &[u8; 2] = b"\x1b=";
}
impl IbmCommand for WriteHostMessage {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)?;
        t.write(&self.message)?;
        t.write(Self::PREFIX)
    }
}

pub struct WriteSendMark;
impl WriteSendMark {
    const PREFIX: &[u8; 2] = b"\x1bE";
}
impl IbmCommand for WriteSendMark {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}


pub struct SetFieldAttribute {
    display: AttributeDisplay,
    intensity: AttributeIntensity,
    blink: AttributeBlink,
    underline: AttributeUnderline,
    video: AttributeVideo,
    numeric:  FieldNumeric,
    protected:  FieldProtected,
    modified: FieldModified,
    op: OpSpec
}
impl SetFieldAttribute {
    const PREFIX: &[u8; 2] = b"\x1b3";
}
impl IbmCommand for SetFieldAttribute {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        // t.write(Self::PREFIX)
        Ok(0)
    }
}

pub struct SetCharacterAttribute {
    display: AttributeDisplay,
    intensity: AttributeIntensity,
    blink: AttributeBlink,
    underline: AttributeUnderline,
    video: AttributeVideo,
    op: OpSpec
}
impl SetCharacterAttribute {
    const PREFIX: &[u8; 2] = b"\x1b4";
}
impl IbmCommand for SetCharacterAttribute {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        // t.write(Self::PREFIX)?;
        Ok(0)
    }
}

pub struct EnableDefaultField;
impl EnableDefaultField {
    const PREFIX: &[u8; 3] = b"\x1b':";
}
impl IbmCommand for EnableDefaultField {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct DisableDefaultField;
impl DisableDefaultField {
    const PREFIX: &[u8; 3] = b"\x1b';";
}
impl IbmCommand for DisableDefaultField {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct EnableFieldAttributeVisible;
impl EnableFieldAttributeVisible {
    const PREFIX: &[u8; 3] = b"\x1b,:";
}
impl IbmCommand for EnableFieldAttributeVisible {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct DisableFieldAttributeVisible;
impl DisableFieldAttributeVisible {
    const PREFIX: &[u8; 3] = b"\x1b,;";
}
impl IbmCommand for DisableFieldAttributeVisible {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct EnableHostProtect;
impl EnableHostProtect {
    const PREFIX: &[u8; 3] = b"\x1b&:";
}
impl IbmCommand for EnableHostProtect {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct DisableHostProtect;
impl DisableHostProtect {
    const PREFIX: &[u8; 3] = b"\x1b&;";
}
impl IbmCommand for DisableHostProtect {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct EnableReadUnprotectedField;
impl EnableReadUnprotectedField {
    const PREFIX: &[u8; 3] = b"\x1b%:";
}
impl IbmCommand for EnableReadUnprotectedField {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct DisableReadUnprotectedField;
impl DisableReadUnprotectedField {
    const PREFIX: &[u8; 3] = b"\x1b%;";
}
impl IbmCommand for DisableReadUnprotectedField {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct EnableWriteNull;
impl EnableWriteNull {
    const PREFIX: &[u8; 3] = b"\x1b\":";
}
impl IbmCommand for EnableWriteNull {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct DisableWriteNull;
impl DisableWriteNull {
    const PREFIX: &[u8; 3] = b"\x1b\";";
}
impl IbmCommand for DisableWriteNull {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct CreateViewport24x80;
impl CreateViewport24x80 {
    const PREFIX: &[u8; 8] = b"\x1b r!!8\"P";
}
impl IbmCommand for CreateViewport24x80 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct CreateViewport25x80;
impl CreateViewport25x80 {
    const PREFIX: &[u8; 8] = b"\x1b r!!9\"P";
}
impl IbmCommand for CreateViewport25x80 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct CreateViewport24x132;
impl CreateViewport24x132 {
    const PREFIX: &[u8; 8] = b"\x1b r!!8$D";
}
impl IbmCommand for CreateViewport24x132 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct CreateViewport25x132;
impl CreateViewport25x132 {
    const PREFIX: &[u8; 8] = b"\x1b r!!9$D";
}
impl IbmCommand for CreateViewport25x132 {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct CreateDoubleViewport {
    height: (u8, u8)
}
impl CreateDoubleViewport {
    const PREFIX: &[u8; 5] = b"\x1b r\"!";
}
impl IbmCommand for CreateDoubleViewport {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct CreateTripleViewport {
    height: (u8, u8, u8)
}
impl CreateTripleViewport {
    const PREFIX: &[u8; 5] = b"\x1b r#!";
}
impl IbmCommand for CreateTripleViewport {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SelectActivePartitionA;
impl SelectActivePartitionA {
    const PREFIX: &[u8; 4] = b"\x1b!qA";
}
impl IbmCommand for SelectActivePartitionA {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SelectActivePartitionB;
impl SelectActivePartitionB {
    const PREFIX: &[u8; 4] = b"\x1b!qB";
}
impl IbmCommand for SelectActivePartitionB {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SelectActivePartitionC;
impl SelectActivePartitionC {
    const PREFIX: &[u8; 4] = b"\x1b!qC";
}
impl IbmCommand for SelectActivePartitionC {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SelectHostPartitionA;
impl SelectHostPartitionA {
    const PREFIX: &[u8; 3] = b"\x1bqA";
}
impl IbmCommand for SelectHostPartitionA {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SelectHostPartitionB;
impl SelectHostPartitionB {
    const PREFIX: &[u8; 3] = b"\x1bqB";
}
impl IbmCommand for SelectHostPartitionB {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SelectHostPartitionC;
impl SelectHostPartitionC {
    const PREFIX: &[u8; 3] = b"\x1bqC";
}
impl IbmCommand for SelectHostPartitionC {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct JumpPartition;
impl JumpPartition {
    const PREFIX: &[u8; 3] = b"\x1b\"A";
}
impl IbmCommand for JumpPartition {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct EnablePartitionSeparator;
impl EnablePartitionSeparator {
    const PREFIX: &[u8; 3] = b"\x1b+:";
}
impl IbmCommand for EnablePartitionSeparator {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct DisablePartitionSeparator;
impl DisablePartitionSeparator {
    const PREFIX: &[u8; 3] = b"\x1b+;";
}
impl IbmCommand for DisablePartitionSeparator {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct EnableOIADivider;
impl EnableOIADivider {
    const PREFIX: &[u8; 3] = b"\x1b*:";
}
impl IbmCommand for EnableOIADivider {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct DisableOIADivider;
impl DisableOIADivider {
    const PREFIX: &[u8; 3] = b"\x1b*;";
}
impl IbmCommand for DisableOIADivider {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct DisplayMachineStatus;
impl DisplayMachineStatus {
    const PREFIX: &[u8; 3] = b"\x1b#:";
}
impl IbmCommand for DisplayMachineStatus {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ReadLine;
impl ReadLine {
    const PREFIX: &[u8; 3] = b"\x1b!8";
}
impl IbmCommand for ReadLine {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ReadPage;
impl ReadPage {
    const PREFIX: &[u8; 2] = b"\x1b8";
}
impl IbmCommand for ReadPage {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ReadMessage;
impl ReadMessage {
    const PREFIX: &[u8; 3] = b"\x1b 8";
}
impl IbmCommand for ReadMessage {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ReadAll;
impl ReadAll {
    const PREFIX: &[u8; 3] = b"\x1b#8";
}
impl IbmCommand for ReadAll {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct PrintLine;
impl PrintLine {
    const PREFIX: &[u8; 2] = b"\x1bU";
}
impl IbmCommand for PrintLine {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct PrintScreen;
impl PrintScreen {
    const PREFIX: &[u8; 3] = b"\x1b W";
}
impl IbmCommand for PrintScreen {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct PrintMessage;
impl PrintMessage {
    const PREFIX: &[u8; 2] = b"\x1bV";
}
impl IbmCommand for PrintMessage {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct PrintViewport;
impl PrintViewport {
    const PREFIX: &[u8; 2] = b"\x1bW";
}
impl IbmCommand for PrintViewport {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct LoadProgrammableFunctionKey {
    key: FunctionKey,
    kind: ConfigFunctionKeyKind,
    text: [u8]
}
impl LoadProgrammableFunctionKey {
    const PREFIX: &[u8; 3] = b"\x1b!=";
}
impl IbmCommand for LoadProgrammableFunctionKey {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        // t.write(Self::PREFIX)
        Ok(0)
    }
}

pub struct SetAllDefaultFunctionKeys;
impl SetAllDefaultFunctionKeys {
    const PREFIX: &[u8; 3] = b"\x1b t";
}
impl IbmCommand for SetAllDefaultFunctionKeys {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SetDefaultFunctionKey {
    key: FunctionKey
}
impl SetDefaultFunctionKey {
    const PREFIX: &[u8; 2] = b"\x1bt";
}
impl IbmCommand for SetDefaultFunctionKey {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        // t.write(Self::PREFIX)
        Ok(0)
    }
}

pub struct SelectCharacterSetG0Ascii;
impl SelectCharacterSetG0Ascii {
    const PREFIX: &[u8; 3] = b"\x1b<@";
}
impl IbmCommand for SelectCharacterSetG0Ascii {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SelectCharacterSetG1Ascii;
impl SelectCharacterSetG1Ascii {
    const PREFIX: &[u8; 3] = b"\x1b>@";
}
impl IbmCommand for SelectCharacterSetG1Ascii {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SelectCharacterSetG0Special;
impl SelectCharacterSetG0Special {
    const PREFIX: &[u8; 3] = b"\x1b<A";
}
impl IbmCommand for SelectCharacterSetG0Special {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SelectCharacterSetG1Special;
impl SelectCharacterSetG1Special {
    const PREFIX: &[u8; 3] = b"\x1b>A";
}
impl IbmCommand for SelectCharacterSetG1Special {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SelectCharacterSetG0Extra;
impl SelectCharacterSetG0Extra {
    const PREFIX: &[u8; 3] = b"\x1b<B";
}
impl IbmCommand for SelectCharacterSetG0Extra {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct SelectCharacterSetG1Extra;
impl SelectCharacterSetG1Extra {
    const PREFIX: &[u8; 3] = b"\x1b>B";
}
impl IbmCommand for SelectCharacterSetG1Extra {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct BeginOutboundTrace;
impl BeginOutboundTrace {
    const PREFIX: &[u8; 3] = b"\x1b :";
}
impl IbmCommand for BeginOutboundTrace {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct EndOutboundTrace;
impl EndOutboundTrace {
    const PREFIX: &[u8; 3] = b"\x1b ;";
}
impl IbmCommand for EndOutboundTrace {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct MandatoryDisconnect;
impl MandatoryDisconnect {
    const PREFIX: &[u8; 2] = b"\x10\x04";
}
impl IbmCommand for MandatoryDisconnect {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct EnterTransparentMode;
impl EnterTransparentMode {
    const PREFIX: &[u8; 2] = b"\x10\x02";
}
impl IbmCommand for EnterTransparentMode {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct ExitTransparentMode;
impl ExitTransparentMode {
    const PREFIX: &[u8; 2] = b"\x10\x03";
}
impl IbmCommand for ExitTransparentMode {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct BeginPassThrough;
impl BeginPassThrough {
    const PREFIX: &[u8; 2] = b"\x10\x12";
}
impl IbmCommand for BeginPassThrough {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}

pub struct EndPassThrough;
impl EndPassThrough {
    const PREFIX: &[u8; 2] = b"\x10\x14";
}
impl IbmCommand for EndPassThrough {
    fn encode<W: Write>(&self, t: &mut W) -> io::Result<usize> {
        t.write(Self::PREFIX)
    }
}
