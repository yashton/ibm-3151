use crate::data::*;
use bounded_str::*;
use std::io::Write;
use std::slice;
use tokio::io;
use tokio_util::bytes::{Buf, BufMut, BytesMut};
use tokio_util::codec::{Decoder, Encoder};

#[derive(Debug)]
pub enum IbmCommand {
    Character(u8),
    SetControl1 {
        mode: ConfigOperatingMode,
        machine: ConfigMachineMode,
        op: OpSpec,
    },
    SetControl2 {
        forcing_insert_line: ConfigForcingInsertLine,
        enter_key: ConfigEnterKeyFunc,
        crt_saver: ConfigCRTSaver,
        operator_transparent: ConfigOperatorTransparentMode,
        return_key: ConfigReturnKeyChar,
        op: OpSpec,
    },
    SetControl3 {
        scroll_temporary: ConfigScroll,
        line_wrap: ConfigLineWrap,
        auto_lf: ConfigAutoLF,
        ascii_lf_char: ConfigAsciiLFChar,
        scroll_permanent: ConfigScroll,
        insert: InsertMode,
        tab_key: ConfigTabKeyFunc,
        return_key_func: ConfigReturnKeyFunc,
        op: OpSpec,
    },
    SetControl4 {
        send_key: ConfigSendFunc,
        null_suppress: ConfigNullSuppress,
        lock_keyboard: LockKeyboardMDT,
        send_data: ConfigSendDataFormat,
        op: OpSpec,
    },

    SetControl5 {
        line_speed: LineSpeed,
        interface: LineInterface,
        word_length: LineWordLength,
        parity: LineParity,
        line_control: LineControl,
        break_signal: LineBreakSignal,
        turnaround: LineLTA,
        op: OpSpec,
    },

    SetControl6 {
        line_speed: LineSpeed,
        interface: LineInterface,
        word_length: LineWordLength,
        parity: LineParity,
        outbound_pacing: LinePacing,
        inbound_pacing: LinePacing,
        inbound_passthrough: ConfigInboundPassthrough,
        op: OpSpec,
    },
    SetControl7 {
        printer_charset: ConfigPrinterCharset,
        monitor_dtr: ConfigPrinterMonitor,
        op: OpSpec,
    },
    ReadControl1,
    ReadControl2,
    ReadControl3,
    ReadControl4,
    ReadControl5,
    ReadControl6,
    ReadControl7,
    EnablePrintKeyAttention,
    DisablePrintKeyAttention,
    EnableResetKeyAttention,
    DisableResetKeyAttention,
    KeyboardLock,
    KeyboardUnlock,
    ResetKeyboardLock,
    ReadModel,
    ReadModelExtended,
    ReadStatus,
    ReadTerminalId,
    Cancel,
    ResetToInitialState,
    CursorHome,
    CursorUp,
    CursorDown,
    CursorRight,
    CursorLeft,
    Index,
    ReverseIndex,
    InsertCursor,
    NextLine,
    ReadCursorAddress,
    ResetBufferAddressMode,
    SetBufferAddress {
        row: u8,
        column: u8,
    },
    SetCursorAddress {
        row: u8,
        column: u8,
    },
    SetBufferExtendedAddress {
        row: u8,
        column: u8,
    },
    SetCursorExtendedAddress {
        row: u8,
        column: u8,
    },
    SetColumnTab,
    ClearColumnTab,
    ClearAllColumnTab,
    BackTab,
    ClearAll,
    ClearPage,
    EraseEOL,
    EraseEOP,
    EraseInput,
    DeleteCharacter,
    DeleteLine,
    InsertCharacter(u8),
    InsertLine,
    DisplayHostMessage,
    WriteHostMessage,
    WriteSendMark,
    SetFieldAttribute {
        display: AttributeDisplay,
        intensity: AttributeIntensity,
        blink: AttributeBlink,
        underline: AttributeUnderline,
        video: AttributeVideo,
        numeric: FieldNumeric,
        protected: FieldProtected,
        modified: FieldModified,
    },
    SetCharacterAttribute {
        display: AttributeDisplay,
        intensity: AttributeIntensity,
        blink: AttributeBlink,
        underline: AttributeUnderline,
        video: AttributeVideo,
    },
    UpdateCharacterAttribute {
        display: Option<AttributeDisplay>,
        intensity: Option<AttributeIntensity>,
        blink: Option<AttributeBlink>,
        underline: Option<AttributeUnderline>,
        video: Option<AttributeVideo>,
    },
    UpdateCharacterDisplay(AttributeDisplay),
    UpdateCharacterIntensity(AttributeIntensity),
    UpdateCharacterUnderline(AttributeUnderline),
    UpdateCharacterBlink(AttributeBlink),
    UpdateCharacterVideo(AttributeVideo),
    EnableDefaultField,
    DisableDefaultField,
    EnableFieldAttributeVisible,
    DisableFieldAttributeVisible,
    EnableHostProtect,
    DisableHostProtect,
    EnableReadUnprotectedField,
    DisableReadUnprotectedField,
    EnableWriteNull,
    DisableWriteNull,
    CreateViewport24x80,
    CreateViewport25x80,
    CreateViewport24x132,
    CreateViewport25x132,
    CreateDoubleViewport,
    CreateTripleViewport,
    SelectActivePartitionA,
    SelectActivePartitionB,
    SelectActivePartitionC,
    SelectHostPartitionA,
    SelectHostPartitionB,
    SelectHostPartitionC,
    JumpPartition,
    EnablePartitionSeparator,
    DisablePartitionSeparator,
    EnableOIADivider,
    DisableOIADivider,
    DisplayMachineStatus,
    ReadLine,
    ReadPage,
    ReadMessage,
    ReadAll,
    PrintLine,
    PrintScreen,
    PrintMessage,
    PrintViewport,
    LoadProgrammableFunctionKey {
        key: FunctionKey,
        kind: FunctionKeyFormat,
        text: StackStr<0, 64, 64, Bytes, AsciiOnly>,
    },
    SetDefaultFunctionKey {
        key: FunctionKey,
    },
    SetAllDefaultFunctionKeys,
    SelectCharacterSetG0Ascii,
    SelectCharacterSetG1Ascii,
    SelectCharacterSetG0Special,
    SelectCharacterSetG1Special,
    SelectCharacterSetG0Extra,
    SelectCharacterSetG1Extra,
    BeginOutboundTrace,
    EndOutboundTrace,
    MandatoryDisconnect,
    EnterTransparentMode,
    ExitTransparentMode,
    BeginPassThrough,
    EndPassThrough,
}

impl IbmCommand {
    fn write_out_opspec<T: Write>(
        &self,
        p: (AttributeParam, OpSpec),
        w: &mut T,
    ) -> io::Result<usize> {
        let (param, op) = p;
        let p_len = w.write(slice::from_ref(&param.raw_value()))?;
        let o_len = w.write(slice::from_ref(&(op as u8)))?;
        Ok(p_len + o_len)
    }
    fn write_out<T: Write>(&self, w: &mut T) -> io::Result<usize> {
        match self {
            Self::Character(c) => w.write(slice::from_ref(&c)),
            // Self::SetControl1 { .. } => todo!(),
            // Self::SetControl2 { .. } => todo!(),
            // Self::SetControl3 { .. } => todo!(),
            // Self::SetControl4 { .. } => todo!(),
            // Self::SetControl5 { .. } => todo!(),
            // Self::SetControl6 { .. } => todo!(),
            // Self::SetControl7 { .. } => todo!(),
            Self::SetBufferAddress { row, column } => {
                if *row >= 96 {
                    Self::SetBufferExtendedAddress {
                        row: *row,
                        column: *column,
                    }
                    .write_out(w)
                } else {
                    let prefix_len = w.write(&self.prefix())?;
                    let addr = encode_address(*row, *column);
                    let addr_len = w.write(&addr)?;
                    Ok(prefix_len + addr_len)
                }
            }
            Self::SetBufferExtendedAddress { row, column } => {
                if *row < 96 {
                    Self::SetBufferAddress {
                        row: *row,
                        column: *column,
                    }
                    .write_out(w)
                } else {
                    let prefix_len = w.write(&self.prefix())?;
                    let addr = encode_extended_address(*row, *column);
                    let addr_len = w.write(&addr)?;
                    Ok(prefix_len + addr_len)
                }
            }
            Self::SetCursorAddress { row, column } => {
                if *row >= 96 {
                    Self::SetCursorExtendedAddress {
                        row: *row,
                        column: *column,
                    }
                    .write_out(w)
                } else {
                    let prefix_len = w.write(&self.prefix())?;
                    let addr = encode_address(*row, *column);
                    let addr_len = w.write(&addr)?;
                    Ok(prefix_len + addr_len)
                }
            }
            Self::SetCursorExtendedAddress { row, column } => {
                if *row < 96 {
                    Self::SetCursorAddress {
                        row: *row,
                        column: *column,
                    }
                    .write_out(w)
                } else {
                    let prefix_len = w.write(&self.prefix())?;
                    let addr = encode_extended_address(*row, *column);
                    let addr_len = w.write(&addr)?;
                    Ok(prefix_len + addr_len)
                }
            }
            Self::SetCharacterAttribute {
                display,
                intensity,
                blink,
                underline,
                video,
            } => {
                let prefix_len = w.write(&self.prefix())?;
                let param = AttributeParam::set(*display, *intensity, *blink, *underline, *video);
                let param_len = w.write(slice::from_ref(&param.raw_value()))?;
                Ok(prefix_len + param_len)
            }
            Self::SetFieldAttribute { .. } => Ok(0),
            Self::UpdateCharacterAttribute {
                display,
                intensity,
                blink,
                underline,
                video,
            } => {
                let prefix_len_a = w.write(&self.prefix())?;
                let params =
                    AttributeParam::set_mask(*display, *intensity, *blink, *underline, *video);
                let params_len_a = self.write_out_opspec(params, w)?;
                let prefix_len_b = w.write(&self.prefix())?;
                let params =
                    AttributeParam::clear_mask(*display, *intensity, *blink, *underline, *video);
                let params_len_b = self.write_out_opspec(params, w)?;
                Ok(prefix_len_a + params_len_a + prefix_len_b + params_len_b)
            }
            Self::UpdateCharacterDisplay(display) => {
                let prefix_len = w.write(&self.prefix())?;
                let params = AttributeParam::update_display(*display);
                let params_len = self.write_out_opspec(params, w)?;
                Ok(prefix_len + params_len)
            }
            Self::UpdateCharacterIntensity(intensity) => {
                let prefix_len = w.write(&self.prefix())?;
                let params = AttributeParam::update_intensity(*intensity);
                let params_len = self.write_out_opspec(params, w)?;
                Ok(prefix_len + params_len)
            }
            Self::UpdateCharacterBlink(blink) => {
                let prefix_len = w.write(&self.prefix())?;
                let params = AttributeParam::update_blink(*blink);
                let params_len = self.write_out_opspec(params, w)?;
                Ok(prefix_len + params_len)
            }
            Self::UpdateCharacterUnderline(underline) => {
                let prefix_len = w.write(&self.prefix())?;
                let params = AttributeParam::update_underline(*underline);
                let params_len = self.write_out_opspec(params, w)?;
                Ok(prefix_len + params_len)
            }
            Self::UpdateCharacterVideo(video) => {
                let prefix_len = w.write(&self.prefix())?;
                let params = AttributeParam::update_video(*video);
                let params_len = self.write_out_opspec(params, w)?;
                Ok(prefix_len + params_len)
            }
            Self::LoadProgrammableFunctionKey { key, kind, text } => {
                let prefix_len = w.write(&self.prefix())?;
                let fn_param_len = self.write_out_fnkey_param(*key, Parameter::Intermediate, w)?;
                let format_param = FunctionKeyFormatParam::builder()
                    .with_param_fn(Parameter::Intermediate)
                    .with_format(*kind)
                    .build();
                let ff_param_len = w.write(slice::from_ref(&format_param.raw_value()))?;
                let text_len = w.write(text.as_bytes())?;
                let suffix_len = w.write(b"\x1b=")?;
                Ok(prefix_len + fn_param_len + ff_param_len + text_len + suffix_len)
            }
            Self::SetDefaultFunctionKey { key } => {
                let prefix_len = w.write(&self.prefix())?;
                let param_len = self.write_out_fnkey_param(*key, Parameter::Final, w)?;
                Ok(prefix_len + param_len)
            }
            _ => w.write(&self.prefix()),
        }
    }

    fn write_out_fnkey_param<T: Write>(
        &self,
        key: FunctionKey,
        last: Parameter,
        w: &mut T,
    ) -> io::Result<usize> {
        let builder = FunctionKeyParam::builder()
            .with_key(key)
            .with_param_fnx(last);
        if key as u16 >= 32 {
            let pfn = builder.with_param_fn(Parameter::Intermediate).build();
            w.write(&pfn.raw_value().to_be_bytes())
        } else {
            let pfn = builder.with_param_fn(last).build();
            w.write(&pfn.raw_value().to_be_bytes()[0..1])
        }
    }
    const fn prefix(&self) -> &[u8] {
        match self {
            Self::SetControl1 { .. } => b"\x1b 9",
            Self::SetControl2 { .. } => b"\x1b!9",
            Self::SetControl3 { .. } => b"\x1b\"9",
            Self::SetControl4 { .. } => b"\x1b#9",
            Self::SetControl5 { .. } => b"\x1b$9",
            Self::SetControl6 { .. } => b"\x1b%9",
            Self::SetControl7 { .. } => b"\x1b&9",
            Self::ReadControl1 => b"\x1b 7",
            Self::ReadControl2 => b"\x1b!7",
            Self::ReadControl3 => b"\x1b\"7",
            Self::ReadControl4 => b"\x1b#7",
            Self::ReadControl5 => b"\x1b$7",
            Self::ReadControl6 => b"\x1b%7",
            Self::ReadControl7 => b"\x1b&7",
            Self::EnablePrintKeyAttention => b"\x1b):",
            Self::DisablePrintKeyAttention => b"\x1b),",
            Self::EnableResetKeyAttention => b"\x1b(:",
            Self::DisableResetKeyAttention => b"\x1b(,",
            Self::KeyboardLock => b"\x1b:",
            Self::KeyboardUnlock => b"\x1b,",
            Self::ResetKeyboardLock => b"\x1b!S",
            Self::ReadModel => b"\x1b 6",
            Self::ReadModelExtended => b"\x1b\"6",
            Self::ReadStatus => b"\x1b6",
            Self::ReadTerminalId => b"\x1b!6",
            Self::Cancel => b"\x1bS",
            Self::ResetToInitialState => b"\x1b S",
            Self::CursorHome => b"\x1bH",
            Self::CursorUp => b"\x1bA",
            Self::CursorDown => b"\x1bB",
            Self::CursorRight => b"\x1bC",
            Self::CursorLeft => b"\x1bD",
            Self::Index => b"\x1b M",
            Self::ReverseIndex => b"\x1b!M",
            Self::InsertCursor => b"\x1bZ",
            Self::NextLine => b"\x1bM",
            Self::ReadCursorAddress => b"\x1b5",
            Self::ResetBufferAddressMode => b"\x1b Z",
            Self::SetBufferAddress { .. } => b"\x1bX",
            Self::SetCursorAddress { .. } => b"\x1bY",
            Self::SetBufferExtendedAddress { .. } => b"\x1bx",
            Self::SetCursorExtendedAddress { .. } => b"\x1by",
            Self::SetColumnTab => b"\x1b0",
            Self::ClearColumnTab => b"\x1b1",
            Self::ClearAllColumnTab => b"\x1b 1",
            Self::BackTab => b"\x1b2",
            Self::ClearAll => b"\x1b!L",
            Self::ClearPage => b"\x1bL",
            Self::EraseEOL => b"\x1bI",
            Self::EraseEOP => b"\x1bJ",
            Self::EraseInput => b"\x1bK",
            Self::DeleteCharacter => b"\x1bQ",
            Self::DeleteLine => b"\x1bO",
            Self::InsertCharacter(_) => b"\x1bP",
            Self::InsertLine => b"\x1bN",
            Self::DisplayHostMessage => b"\x1b#,",
            Self::WriteHostMessage => b"\x1b=",
            Self::WriteSendMark => b"\x1bE",
            Self::SetFieldAttribute { .. } => b"\x1b3",
            Self::SetCharacterAttribute { .. } => b"\x1b4",
            Self::UpdateCharacterAttribute { .. } => b"\x1b4",
            Self::UpdateCharacterDisplay { .. } => b"\x1b4",
            Self::UpdateCharacterIntensity { .. } => b"\x1b4",
            Self::UpdateCharacterUnderline { .. } => b"\x1b4",
            Self::UpdateCharacterBlink { .. } => b"\x1b4",
            Self::UpdateCharacterVideo { .. } => b"\x1b4",
            Self::EnableDefaultField => b"\x1b':",
            Self::DisableDefaultField => b"\x1b',",
            Self::EnableFieldAttributeVisible => b"\x1b,:",
            Self::DisableFieldAttributeVisible => b"\x1b,,",
            Self::EnableHostProtect => b"\x1b&:",
            Self::DisableHostProtect => b"\x1b&,",
            Self::EnableReadUnprotectedField => b"\x1b%:",
            Self::DisableReadUnprotectedField => b"\x1b%,",
            Self::EnableWriteNull => b"\x1b\":",
            Self::DisableWriteNull => b"\x1b\",",
            Self::CreateViewport24x80 => b"\x1b r!!8\"P",
            Self::CreateViewport25x80 => b"\x1b r!!9\"P",
            Self::CreateViewport24x132 => b"\x1b r!!8$D",
            Self::CreateViewport25x132 => b"\x1b r!!9$D",
            Self::CreateDoubleViewport => b"\x1b r\"!",
            Self::CreateTripleViewport => b"\x1b r#!",
            Self::SelectActivePartitionA => b"\x1b!qA",
            Self::SelectActivePartitionB => b"\x1b!qB",
            Self::SelectActivePartitionC => b"\x1b!qC",
            Self::SelectHostPartitionA => b"\x1bqA",
            Self::SelectHostPartitionB => b"\x1bqB",
            Self::SelectHostPartitionC => b"\x1bqC",
            Self::JumpPartition => b"\x1b\"A",
            Self::EnablePartitionSeparator => b"\x1b+:",
            Self::DisablePartitionSeparator => b"\x1b+,",
            Self::EnableOIADivider => b"\x1b*:",
            Self::DisableOIADivider => b"\x1b*,",
            Self::DisplayMachineStatus => b"\x1b#:",
            Self::ReadLine => b"\x1b!8",
            Self::ReadPage => b"\x1b8",
            Self::ReadMessage => b"\x1b 8",
            Self::ReadAll => b"\x1b#8",
            Self::PrintLine => b"\x1bU",
            Self::PrintScreen => b"\x1b W",
            Self::PrintMessage => b"\x1bV",
            Self::PrintViewport => b"\x1bW",
            Self::SelectCharacterSetG0Ascii => b"\x1b<@",
            Self::SelectCharacterSetG1Ascii => b"\x1b>@",
            Self::SelectCharacterSetG0Special => b"\x1b<A",
            Self::SelectCharacterSetG1Special => b"\x1b>A",
            Self::SelectCharacterSetG0Extra => b"\x1b<B",
            Self::SelectCharacterSetG1Extra => b"\x1b>B",
            Self::LoadProgrammableFunctionKey { .. } => b"\x1b!=",
            Self::SetDefaultFunctionKey { .. } => b"\x1bt",
            Self::SetAllDefaultFunctionKeys => b"\x1b t",
            Self::BeginOutboundTrace => b"\x1b :",
            Self::EndOutboundTrace => b"\x1b ,",
            Self::MandatoryDisconnect => b"\x10\x04",
            Self::EnterTransparentMode => b"\x10\x02",
            Self::ExitTransparentMode => b"\x10\x03",
            Self::BeginPassThrough => b"\x10\x12",
            Self::EndPassThrough => b"\x10\x14",
            Self::Character(_) => b"",
        }
    }
}

pub struct CommandCodec;

impl Encoder<IbmCommand> for CommandCodec {
    type Error = std::io::Error;

    fn encode(&mut self, item: IbmCommand, dst: &mut BytesMut) -> Result<(), Self::Error> {
        item.write_out(&mut dst.writer()).map(|_| ())
    }
}

impl Decoder for CommandCodec {
    type Item = IbmCommand;
    type Error = std::io::Error;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        if src.len() > 0 {
            let result = Some(IbmCommand::Character(src[0]));
            src.advance(1);
            src.reserve(1);
            Ok(result)
        } else {
            src.reserve(1);
            Ok(None)
        }
    }
}
