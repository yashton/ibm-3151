import serial
import time

NUL = b'\x00'
SOH = b'\x01'
STX = b'\x02'
ETX = b'\x03'
EOT = b'\x04'
ENQ = b'\x05'
ACK = b'\x06'
BEL = b'\x07'
BS = b'\x08'
HT = b'\x09'
LF = b'\x0a'
VT = b'\x0b'
FF = b'\x0c'
CR = b'\x0d'
SO = b'\x0e'
SI = b'\x0f'
DLE = b'\x10'
DC1 = b'\x11'
DC2 = b'\x12'
DC3 = b'\x13'
DC4 = b'\x14'
NAK = b'\x15'
SYN = b'\x16'
ETB = b'\x17'
CAN = b'\x18'
EM = b'\x19'
SUB = b'\x1a'
ESC = b'\x1b'
FS = b'\x1c'
GS = b'\x1d'
RS = b'\x1e'
US = b'\x1f'
SP = b'\x20'

# Line turnaround character CR/ETX/EOT/DC3
LTA = EOT
################ Special graphics ################
# 44 special characters
# Page 2-15 for ASCII and 2-16 for special code page.
unicode_to_ibm3151 = {
    # Superscript
    '\u2070': b'\xb0',
    '\u00b9': b'\xb1',
    '\u00b2': b'\xb2',
    '\u00b3': b'\xb3',
    '\u2074': b'\xb4',
    '\u2075': b'\xb5',
    '\u2076': b'\xb6',
    '\u2077': b'\xb7',
    '\u2078': b'\xb8',
    '\u2079': b'\xb9',
    # subscript
    '\u2080': b'\xe0',
    '\u2081': b'\xe1',
    '\u2082': b'\xe2',
    '\u2083': b'\xe3',
    '\u2084': b'\xe4',
    '\u2085': b'\xe5',
    '\u2086': b'\xe6',
    '\u2087': b'\xe7',
    '\u2088': b'\xe8',
    '\u2089': b'\xe9',
    # drawing
    '\u2500': b'\xf1', # hline
    '\u2502': b'\xf8', # vline
    '\u2508': b'\xc0', # bottom line
    '\u250c': b'\xec', # angle down right
    '\u2510': b'\xeb', # angle down left
    '\u2514': b'\xed', # angle up right
    '\u2518': b'\xea', # angle up left
    '\u251c': b'\xf4', # tee right
    '\u252c': b'\xf7', # tee down
    '\u2534': b'\xf6', # tee up
    '\u2524': b'\xf5', # tee left
    '\u253c': b'\xee', # cross
    '\u256d': b'\xfd', # arc down right
    '\u256e': b'\xfa', # arc down left
    '\u256f': b'\xfb', # arc up left
    '\u2570': b'\xfc', # arc up right
    '\u2588': b'\xfe', # full block
    '\u25ae': b'\xdf', # small block

    '\u2584': b'\xf2', # lower half block
    '\u2580': b'\xf3', # upper half block
    '\u258c': b'\xef', # left half block
    '\u2590': b'\xf0', # right half block

    '\u25b2': b'\xbe', # big triangle up
    '\u25b6': b'\xd7', # big triangle right
    '\u25bc': b'\xbf', # big triangle down

    '\u25b4': b'\xc3', # small triangle up
    '\u25b8': b'\xbc', # small triangle right
    '\u25be': b'\xd3', # small triangle down
    '\u25c2': b'\xbd', # small triangle left
    '\u25be\u0336': b'\xca', # small triangle down with line
    '\u25e2': b'\xd8', # small triangle bottom right

    # Using base arrows
    '\u2190': b'\xde', # arrow left
    '\u2191': b'\xd2', # arrow up
    '\u2192': b'\xdc', # arrow right
    '\u2193': b'\xd1', # arrow down
    '\u21b4': b'\xcb', # arrow right with corner downwards
    '\u21e5': b'\xc1', # tab symbol
    '\u21e5\u030c': b'\xc4', # tab symbol with triangle
    '\u21b5': b'\xc5', # return symbol
    '\u21b5\u030c': b'\xc2', # return symbol with triangle

    # Using black arrow
    '\u2b05': b'\xde', # arrow left
    '\u2b06': b'\xd2', # arrow up
    '\u2b95': b'\xdc', # arrow right
    '\u2b07': b'\xd1', # arrow down
    '\u2baf': b'\xcb', # like a return symbol but down
    '\u2973': b'\xca', # arrow down to line
    # using tab/return key symbol
    '\u2b7e': b'\xc1', # tab symbol
    '\u2b7e\u030c': b'\xc4', # tab symbol with triangle
    '\u23ce': b'\xc5', # return symbol
    '\u23ce\u030c': b'\xc2', # return symbol with triangle
    '\u25a1': b'\xa4', # empty tombstone
    '\u25a3': b'\xa5', # filled tombstone

    # Additional characters
    '\u00a5': b'\xa3', # yen
    '\u2017': b'\xd6', # double underscore
    '\u2021': b'\xd9', # dagger
    '\u00a4': b'\xda', # ccurrency
    '\u00b1': b'\xdb', # plus/minus
    # '^': b'\xa1', # second carat
    # '`': b'\xa2', # second grave
    '\u00d7': b'\xa6', # big X
    '\u27e6': b'\xc6', # double square bracket left
    '\u27e7': b'\xc7', # double square bracket right
    '\u27ea': b'\xcf', # double parent left
    '\u27eb': b'\xd0', # double parent right
    '\u237f': b'\xc8', # line with point
    '\u2022': b'\xce', # bullet

    # Weird characters
    'F\u20de': b'\xc9', # F in box
    'c\u0332': b'\xcc', # underlined c
    'w\u0332': b'\xcd', # underlined w
    'B\u20d2' : b'\xd4', # B with a vline
    # '\u0e3f': b'\xd4', # B with a vline
    'E\u20d2' : b'\xd5', # E with a vline
    # '\u20ac': b'\xd5', # E with a vline
    'c\u20de': b'\xdd', # c in box
}

ibm3151_to_unicode = dict((v,k) for k,v in unicode_to_ibm3151.items())

def translate_unicode(d):
    for i in d:
        if i in unicode_to_ibm3151:
            tty.write(unicode_to_ibm3151[i])
        else:
            tty.write(bytes(i, "utf-8"))

def print_table():
    for i in range(10, 16):
        chars = [((i<<4)+ j).to_bytes(1, byteorder="big") for j in range(0, 16)]
        symbols = [ibm3151_to_unicode.get(j, ' ') for j in chars]
        print(*symbols)

block = {"r": b'\xf0', "l": b'\xef', "u": b'\xf3', "d": b'\xf2', "f": b'\xfe'}
superscript = [chr(i + 0xb0) for i in range(0, 10)]
subscript = [chr(i + 0xe0) for i in range(0, 10)]
triangle = {"r": b'\xbc', "l": b'\xbd', "u": b'\xbe', "d": b'\xbf'}
angle = {"br": b'\xea', "ur": b'\xeb', "ul": b'\xec', "br": b'\xed'}
line = {"cr": b'\xee', "v": b'\xf8', 'h': b'\xf1', 'b': b'\xc0'}
arc = {"br": b'\xfb', "ur": b'\xfa', "ul": b'\xfd', "br": b'\xfc'}
block = {"r": b'\xf0', "l": b'\xef', "u": b'\xf3', "d": b'\xf2', "f": b'\xfe'}
tee = {"r": b'\xf4', "l": b'\xf5', "u": b'\xf6', "d": b'\xf7'}

# Operation Specifier, section 6-5
specifier_replace = b'\xc0'
specifier_or = b'\xc1'
specifier_and = b'\xc2'
specifier_del = b'\xdf'

################ Commands ################
# Incoming data parser
class Message():
    prefix = b''
    def __init__(self, tty, prefix, lta=LTA):
        self.tty = tty
        self.lta = lta
        assert(prefix == self.prefix)
        self.data = b''

    def __repr__(self):
        return self.__class__.__name__ + ' ' +repr(self.prefix+self.data)

    def read(self):
        return self

    def parse(self):
        pass

class MessageLTA(Message):
    def read(self, size=None):
        if size != None:
            size += 1
        self.data = self.tty.read_until(self.lta, size)
        if self.data[-1:] == self.lta:
            return self
        else:
            return Unknown(tty, self.prefix + self.data)

class Character(Message):
    prefix = b''
    def __init__(self, tty, char, lta=LTA):
        super().__init__(tty, self.prefix, lta = lta)
        self.char = char
        self.data = char

    def __string__(self):
        return self.data.decode('ascii')

class Unknown(Message):
    prefix = b''
    def __init__(self, tty, msg, lta=LTA):
        super().__init__(tty, self.prefix, lta=lta)
        self.data = msg

class Command():
    prefix = ESC
    def __init__(self, tty, lta=LTA):
        self.tty = tty
        self.lta = lta

    def specifier(self, name):
        if name == "and":
            return specifier_and
        elif name == "or":
            return specifier_or
        elif name == "replace":
            return specifier_replace
        elif name == "del":
            return specifier_del
        else:
            raise

    # parameter encoding for control commands
    # Section 6-5
    def param_intermediate(self, pa):
        return ((pa & ~(1 << 7)) | (1 << 6)).to_bytes(1, byteorder="big")

    def param_final(self, pa):
        return ((pa & ~(1 << 6)) | (1 << 7)).to_bytes(1, byteorder="big")

    def add_parameters(self, *params):
        if params:
            intermediate = [self.param_intermediate(param) for param in params[0:-1]]
            intermediate.append(self.param_final(params[-1]))
            return bytes(b for bs in intermediate for b in bs)
        else:
            return bytes()

    def write(self, *args, **kargs):
        cmd = self.command(*args, **kargs)
        self.tty.write(cmd)
        return cmd

    def command(self, *args, **kargs):
        return self.prefix

    def __repr__(self):
        return self.__class__.__name__ + ' ' +repr(self.command())


################ Control ################

################ Control: Setup ################
# 6-13
# "This command takes approximately 500ms to be processed.
# Specify a 500ms interval before issuing the next command."
class SetControl1Command(Command):
    prefix = ESC + SP + b'9'

    def write(self, *args, **kargs):
        result = super().write(*args, **kargs)
        time.sleep(0.75)
        return result

    def command(self, operating=None, machine=None, op=None, lta=LTA):
        # this will always set the terminal to IBM3151 mode. Other modes not implemented
        if machine != "IBM3151" or machine != None:
            raise NotImplementedError
        if operating == "echo":
            pa1 = 0
        elif operating == "character":
            pa1 = 1
        elif operating == "block":
            pa1 = 1
        else:
            pa1 = 0
        op = specifier(self.op) if self.op else specifier_replace
        return self.prefix + self.add_parameters(pa1, op)

class ReadControl1Command(Command):
    prefix = ESC + SP + b'7'

class ReadControl1Response(MessageLTA):
    prefix = ESC + SP + b'7'

    def read(self):
        return super().read(size=2)

    def parse(self):
        if len(self.data) == 3:
            # Only the case for the TVI terminal emulation
            self.pa1, self.pa2, _lta = self.data
        else:
            self.pa1, _lta = self.data

# 6-16
class SetControl2Command(Command):
    prefix = ESC + b'!9'
    def command(self, forcing_insert_line=False,
                  forcing_insert_character=False,
                  enter_key="Return",
                  crt_saver=False,
                  operator_transparent_mode=True,
                  newline = "\n",
                  op=None):
        raise NotImplementedError

class ReadControl2Command(Command):
    prefix = ESC + b'!7'

class ReadControl2Response(MessageLTA):
    prefix = ESC + b'!7'
    def read(self):
        return super().read(size=2)

    def parse(self):
        self.pa1, self.pa2, _lta = self.data
#
# 6-19
class SetControl3Command(Command):
    prefix = ESC + b'"9'

    def command(self):
        raise NotImplementedError

class ReadControl3Command(Command):
    prefix = ESC + b'"7'

class ReadControl3Response(MessageLTA):
    prefix = ESC + b'"7'

    def read(self):
        return super().read(size=2)

    def parse(self):
        self.pa1, self.pa2, _ = self.data

# 6-22
class SetControl4Command(Command):
    prefix = ESC + b'#9'

    def command(self):
        raise NotImplementedError

class ReadControl4Command(Command):
    prefix = ESC + b'#7'

class ReadControl4Response(MessageLTA):
    prefix = ESC + b'#7'

    def read(self):
        return super().read(size=1)

    def parse(self):
        self.pa1, _ = self.data

# 6-24
class SetControl5Command(Command):
    prefix = ESC + b'$9'

    def command(self):
        raise NotImplementedError

class ReadControl5Command(Command):
    prefix = ESC + b'$7'

class ReadControl5Response(MessageLTA):
    prefix = ESC + b'$7'

    def read(self):
        return super().read(4)

    def parse(self):
        self.pa1, self.pa2, self.pa3, self.pa4, _ = self.data

# 6-29
class SetControl6Command(Command):
    prefix = ESC + b'%9'

    def command(self):
        raise NotImplementedError

class ReadControl6Command(Command):
    prefix = ESC + b'%7'

class ReadControl6Response(MessageLTA):
    prefix = ESC + b'%7'
    def read(self):
        return super().read(size=4)

    def parse(self):
        self.pa1, self.pa2, self.pa3, self.pa4, _ = self.data

# 6-33
class SetControl7Command(Command):
    prefix = ESC + b'&9'

    def command(self):
        raise NotImplementedError

class ReadControl7Command(Command):
    prefix = ESC + b'&7'

class ReadControl7Response(MessageLTA):
    prefix = ESC + b'&7'

    def read(self):
        return super().read(size=3)

    def parse(self):
        self.pa1, self.pa2, self.pa3, _ = self.data

################ Control: Keyboard ################
# 6-36
class EnablePrintKeyAttention(Command):
    prefix = ESC + b'):'

class DisablePrintKeyAttentionCommand(Command):
    prefix = ESC + b');'

class PrintShiftKeyAttention(Message): # 6-36
    prefix = ESC + SP + b'W'

# 6-37
class EnableResetKeyAttentionCommand(Command):
    prefix = ESC + b'(:'

class DisableResetKeyAttentionCommand(Command):
    prefix = ESC + b'(;'

class ResetKey(Message): # 6-37
    prefix = ESC + b'!z'

# 6-38
class KeyboardLockCommand(Command):
    prefix = ESC + b':'

class KeyboardUnlockCommand(Command):
    prefix = ESC + b';'

# 6-39
class ResetKeyboardLockCommand(Command):
    prefix = ESC + b'!S'

################ Model/Status ################
# 6-40
class ReadModelCommand(Command):
    prefix = ESC + SP + b'6'

class ReadModelResponse(MessageLTA): # 6-40
    prefix = ESC + SP + b'6'
    def read(self):
        return super().read(size=1)

    def parse(self):
        self.pa1, _ = self.data

# 6-42
class ReadModelExtendedCommand(Command):
    prefix = ESC + b'"6'

class ExtendedReadModelResponse(MessageLTA): # 6-42
    prefix = ESC + b'"6'
    def read(self):
        return super().read(size=5)

    def parse(self):
        self.pa1, self.pa2, self.pa3, self.pa4, self.pa5, _ = self.data

# 6-46
class ReadStatusCommand(Command):
    prefix = ESC + b'6'

class ReadStatusResponse(MessageLTA): # 6-46
    prefix = ESC + b'6'

    def read(self):
        return super().read(size=2)

    def parse(self):
        self.pa1, self.pa2, _ = self.data

# 6-48
class ReadTerminalIdCommand(Command):
    prefix = ESC + b'!6'

class ReadTerminalIDResponse(Message): # 6-48
    prefix = ESC + b'!6'
    def read(self):
        terminal = ESC + b'6' + self.lta
        self.data = self.tty.read_until(terminal)
        return self

    def parse(self):
        self.pa = self.data[:-3]

    def __repr__(self):
        return self.__class__.__name__ + ' ' + repr(self.pa)

# 6-49
class CancelCommand(Command):
    prefix = ESC + b'S'

# 6-50
# Power on reset, takes 500ms
class ResetToInitialStateCommand(Command):
    prefix = ESC + SP + b'S'

    def write(self, *args, **kargs):
        result = super().write(*args, **kargs)
        time.sleep(0.75)
        return result

################ Editing ################
################ Cursor Control ################
# 6-51
class CursorHomeCommand(Command):
    prefix = ESC + b'H'

class CursorHome(Message):
    prefix = ESC + b'H'
#
# 6-52
class CursorUpCommand(Command):
    prefix = ESC + b'A'
    def command(self, repeat=1):
        return self.prefix*repeat

class CursorUp(Message): # 6-52
    prefix = ESC + b'A'

class CursorDownCommand(Command):
    prefix = ESC + b'B'
    def command(self, repeat=1):
        return self.prefix*repeat

class CursorDown(Message): # 6-52
    prefix = ESC + b'B'

class CursorRightCommand(Command):
    prefix = ESC + b'C'
    def command(self, repeat=1):
        return self.prefix*repeat

class CursorRight(Message):
    prefix = ESC + b'C'
    def command(self, repeat=1):
        return self.prefix*repeat

class CursorLeftCommand(Command):
    prefix = ESC + b'D'

class CursorLeft(Message):
    prefix = ESC + b'D'
    def command(self, repeat=1):
        return self.prefix*repeat

# 6-53
class IndexCommand(Command):
    prefix = ESC + SP + b'M'

class ReverseIndexCommand(Command):
    prefix = ESC + b'!M'

# 6-54
class InsertCursorCommand(Command):
    prefix = ESC + b'Z'

# 6-55
class NextLineCommand(Command):
    prefix = ESC + b'M'

# 6-56
class ReadCursorAddressCommand(Command):
    prefix = ESC + b'5'

# 6-57
class ResetBufferAddressModeCommand(Command):
    prefix = ESC + SP + b'Z'

# 6-58
class AddressResponse(Message):
    def decode_address(self, p):
        return p - 0x20 + 1

    # Not documented, this includes the LTA
    def read(self):
        self.data = self.tty.read(3)
        return self

    def parse(self):
        self.pr, self.pc, _lta = self.data
        self.row = self.decode_address(self.pr)
        self.column = self.decode_address(self.pc)

    def __repr__(self):
        return f"{self.__class__.__name__ } ({self.row}, {self.column})"

class AddressCommand(Command):
    # see page 6-122 table
    def encode_address(self, addr):
        return ((addr-1) + 0x20)

    def command(self, row, column):
        pr = self.encode_address(row)
        pc = self.encode_address(column)
        return self.prefix + bytes([pr, pc])

class SetBufferAddressCommand(AddressCommand):
    prefix = ESC + b'X'

class SetBufferAddressResponse(AddressResponse): # 6-58
    prefix = ESC + b'X'

class SetCursorAddressCommand(AddressCommand): # 6-62
    prefix = ESC + b'Y'

class SetCursorAddressResponse(AddressResponse): # 6-62
    prefix = ESC + b'Y'

class ExtendedAddressCommand(AddressCommand):
    # 6-60
    # see page 6-123 & 6-124 table
    def encode_extended_address(self, addr):
        off = addr - 1
        pl = (off % 32) + 0x20
        ph = (off // 32) + 0x20
        return ph, pl

    def command(self, row, column):
        prh, prl = self.encode_extended_address(row)
        pch, pcl = self.encode_extended_address(column)
        pcl += 0x20
        params = bytes([prh, prl, pch, pcl])
        return self.prefix + params

# This is sent when the column position in greater than 95, otherwise non-extended
# is sent (even in 132 mode)
class ExtendedAddressResponse(Message):
    def decode_extended_address(self, ph, pl):
        return (ph-0x20)*32 + (pl - 0x20) + 1

    # Not documented, this includes the LTA
    def read(self):
        self.data = self.tty.read(5)
        return self

    def parse(self):
        self.prh, self.prl, self.pch, self.pcl, _lta = self.data
        self.row = self.decode_extended_address(self.prh, self.prl)
        self.column = self.decode_extended_address(self.pch, self.pcl - 0x20)

    def __repr__(self):
        return f"{self.__class__.__name__ } ({self.row}, {self.column})"

class SetBufferExtendedAddressResponse(ExtendedAddressResponse): # 6-58
    prefix = ESC + b'x'

class SetCursorExtendedAddressResponse(ExtendedAddressResponse): # 6-64
    prefix = ESC + b'y'

class SetBufferExtendedAddressCommand(ExtendedAddressCommand): # 6-58
    prefix = ESC + b'x'

class SetCursorExtendedAddressCommand(ExtendedAddressCommand): # 6-64
    prefix = ESC + b'y'

################ Tab control ################
# 6-66
class SetColumnTabCommand(Command):
    prefix = ESC + b'0'

class ClearColumnTabCommand(Command):
    prefix = ESC + b'1'

# 6-67
class ClearAllColumnTabCommand(Command):
    prefix = ESC + SP + b'1'

# 6-68
class BackTabCommand(Command):
    prefix = ESC + b'2'

class BackTab(Message): # 6-68
    prefix = ESC + b'2'
################ Clear/Erase ################
# 6-69
class ClearAllCommand(Command):
    prefix = ESC + b'!L'

# 6-70
class ClearPageCommand(Command):
    prefix = ESC + b'L'

class Clear(MessageLTA): # 6-70
    prefix = ESC + b'L'

# 6-71
class EraseEOLCommand(Command):
    prefix = ESC + b'I'

class EraseEOL(Message): # 6-71
    prefix = ESC + b'I'

# 6-72
class EraseEOPCommand(Command):
    prefix = ESC + b'J'

class EraseEOP(Message):
    prefix = ESC + b'J'

# 6-73
class EraseInputCommand(Command):
    prefix = ESC + b'K'

class EraseInput(Message): # 6-72
    prefix = ESC + b'K'

################ Delete/Insert ################
# 6-74
class DeleteCharacter(Command):
    prefix = ESC + b'Q'
    # Same as delete key

class Delete(Message): # 6-74
    prefix = ESC + b'Q'

# 6-75
class DeleteLineCommand(Command):
    prefix = ESC + b'O'

class DeleteLine(Message): # 6-75
    prefix = ESC + b'O'

# 6-76
class InsertCharacter(Message): # 6-76
    prefix = ESC + b'P'
    # When Setup>Keyboard>Insert Character is set to "MODE"
    def read(self):
        self.data = self.tty.read()
        return self

    def parse(self):
        self.pa, = self.data

class InsertCharacterCommand(Command): # 6-76
    prefix = ESC + b'P'
    def command(self, char):
        assert(len(char) == 1)
        return self.prefix + char

class InsertKey(Message): # 6-76
    prefix = ESC + b'P' + SP + BS
    # When Setup>Keyboard>Insert Character is set to "SPACE"

# 6-78
class InsertLineCommand(Command): # 6-78
    prefix = ESC + b'N'

class InsertLine(Message): # 6-78
    prefix = ESC + b'N'

################ Display ################
# 6-79
class DisplayHostMessage(Command):
    prefix = ESC + b'#;'

# 6-80
# Message can be:
# ASCII graphic characters 0x20 - 0x7E
# ASCII graphic characters 0xA0 - 0xFE in 8 bit-mode
# SI and SO control in 7-bit mode
# Select character set G0/G1 commands
# Set character attribute command
class WriteHostMessage(Command):
    prefix = ESC + b'='
    terminator = ESC + b'='

    def command(self, msg):
        return self.prefix + msg + self.terminator

# 6-82
class WriteSendMark(Command):
    prefix = ESC + b'E'

################ Screen  ################
################ Attribute control ################
class SetFieldAttributeResponse(Message): # 6-83
    prefix = ESC + b'3'

    def read(self):
        self.data = self.tty.read(2)
        return self

    def parse(self):
        self.pa1, self.pa2 = self.data

# 6-83
class SetFieldAttribute(Command):
    prefix = ESC + b'3'

    def command(self):
        raise NotImplementedError
        pa1 = pa2 = op = None
        return self.prefix + self.add_parameters(pa1, pa2, op)

# 6-87
# TODO why did I write it this way?
class SetCharacterAttribute(Command):
    prefix = ESC + b'4'

    def command(self, hide=None, intense=None, blink=None, underline=None, reverse=None):
        if hide != None and intense != None and blink != None and underline != None and reverse != None:
            op = specifier_replace
        elif hide == None and intense == None and blink == None and underline == None and reverse == None:
            return []
        else:
            to_set = 0
            to_clear = 0x2f
            for i, b in enumerate([reverse, underline, blink, intense, hide]):
                if b == None:
                     continue
                elif b:
                     to_set |= 1 << i
                else:
                     to_clear |= 1 << i
            set_cmd = (self.prefix + self.add_parameters(to_set.to_bytes(1, byteorder='big'), specifier_or))
            clear_cmd = (self.prefix + self.add_parameters((~to_clear).to_bytes(1, byteorder='big'), op))
            if to_set != 0 and to_clear != 0:
                return set_cmd + clear_cmd
            elif to_set != 0:
                return set_cmd
            elif to_clear != 0:
                return clear_cmd
            else:
                return []

# 6-89
# Only applicable in BLOCK mode
class EnableDefaultField(Command):
    prefix = ESC + b'\':'

class DisableDefaultField(Command):
    prefix = ESC + b'\';'

# 6-90
class EnableFieldAttributeVisible(Command):
    prefix = ESC + b',:'

class DisableFieldAttributeVisible(Command):
    prefix = ESC + b',;'

# 6-92
class EnableHostProtect(Command):
    prefix = ESC + b'&:'

class DisableHostProtect(Command):
    prefix = ESC + b'&;'

# 6-93
class EnableReadUnprotectedField(Command):
    prefix = ESC + b'%:'

class DisableReadUnprotectedField(Command):
    prefix = ESC + b'%;'

# 6-94
class EnableWriteNull(Command):
    prefix = ESC + b'":'

class DisableWriteNull(Command):
    prefix = ESC + b'";'

# 6-95
# These only work in BLOCK mode.
class CreateViewportCommand(Command):
    prefix = ESC + SP + b'r'
    def row_encode(self, row):
        return (row - 1 + ord('!')).to_bytes(1, byteorder="big")

class CreateViewport24x80(CreateViewportCommand):
    prefix = ESC + SP + b'r!! 8"P'

class CreateViewport25x80(CreateViewportCommand):
    prefix = ESC + SP + b'r!! 9"P'

# Handwritten notes in manual say doesn't work, probably only when in the appropriate mode?
class CreateViewport24x132(CreateViewportCommand):
    prefix = ESC + SP + b'r!! 8$D'

class CreateViewport25x132(CreateViewportCommand):
    prefix = ESC + SP + b'r!! 9$D'

class CreateDoubleViewport(CreateViewportCommand):
     prefix = ESC + SP + b'r"! '

class CreateDoubleViewport80(CreateDoubleViewport):
    def command(self, row1, row2):
        assert(row1+row2 == self.height)
        pd1 = self.row_encode(row1)
        pd2 = self.row_encode(row2)
        return self.prefix + pd1 + b'"0" ' + pd2 + b'"P'

# Handwritten notes in manual say doesn't work, probably only when in the appropriate mode?
class CreateDoubleViewport132(CreateDoubleViewport):
    def command(self, row1, row2):
        assert(row1+row2 == self.height)
        pd1 = self.row_encode(row1)
        pd2 = self.row_encode(row2)
        return self.prefix + pd1 + b'$$" ' + pd2 + b'$D'

class CreateDoubleViewport24x132(CreateDoubleViewport132):
    height = 24
class CreateDoubleViewport25x132(CreateDoubleViewport132):
    height = 25
class CreateDoubleViewport24x80(CreateDoubleViewport80):
    height = 24
class CreateDoubleViewport25x80(CreateDoubleViewport80):
    height = 25

class CreateTripleViewport(CreateViewportCommand):
    prefix = ESC + SP + b'r#! '

class CreateTripleViewport80(CreateTripleViewport):
    def command(self, row1, row2, row3):
        assert(row1+row2+row3 == self.height)
        pd1 = self.row_encode(row1)
        pd2 = self.row_encode(row2)
        pd3 = self.row_encode(row3)
        return self.prefix + pd1 + b'"0" ' + pd2 + b'"0# ' + pd3 + b'"P'

class CreateTripleViewport132(CreateTripleViewport):
    def command(self, row1, row2, row3):
        assert(row1+row2+row3 == self.height)
        pd1 = self.row_encode(row1)
        pd2 = self.row_encode(row2)
        pd3 = self.row_encode(row3)
        return self.prefix + pd1 + b'$$" ' + pd2 + b'$$# ' + pd3 + '$D'

class CreateTripleViewport24x132(CreateTripleViewport132):
    height = 24
class CreateTripleViewport25x132(CreateTripleViewport132):
    height = 25
class CreateTripleViewport24x80(CreateTripleViewport80):
    height = 24
class CreateTripleViewport25x80(CreateTripleViewport80):
    height = 25
# 6-98
class SelectActivePartitionA(Command):
    prefix = ESC + b'!qA'
class SelectActivePartitionB(Command):
    prefix = ESC + b'!qB'
class SelectActivePartitionC(Command):
    prefix = ESC + b'!qC'

class SelectActivePartitionResponse(Message): # 6-98
    prefix = ESC + b'!q'
    def read(self):
        self.data = self.tty.read()
        return self

    def parse(self):
        self.pid, = self.data

# 6-98
class SelectHostPartitionA(Command):
    prefix = ESC + b'qA'

class SelectHostPartitionB(Command):
    prefix = ESC + b'qB'

class SelectHostPartitionC(Command):
    prefix = ESC + b'qC'

# 6-99
class SelectHostPartitionResponse(Message):
    prefix = ESC + SP + b'q'

    def read(self):
        self.data = self.tty.read()
        return self

    def parse(self):
        self.pid, = self.data
# 6-100
class JumpPartition(Command):
    prefix = ESC + b'"A'

class JumpPartitionResponse(Message): # 6-100
    prefix = ESC + b'"A'

# 6-101
class EnablePartitionSeparator(Command):
    prefix = ESC + b'+:'

class DisablePartitionSeparator(Command):
    prefix = ESC + b'+;'

# 6-102
class EnableOIADivider(Command):
    prefix = ESC + b'*:'

class DisableOIADivider(Command):
    prefix = ESC + b'*;'

# 6-103
class DisplayMachineStatus(Command):
    prefix = ESC + b'#:'

################ Read/Send ################
# 6-104
class ReadLine(Command):
    prefix = ESC + b'!8'
    # same as 'send line' key

class SendLineResponse(MessageLTA): # 6-104
    prefix = ESC + b'!8'

# 6-105
class ReadPage(Command):
    prefix = ESC + b'8'
    # same as 'send' key

class SendPageResponse(MessageLTA): # 6-105
    prefix = ESC + b'8'

# 6-106
class ReadMessage(Command):
    prefix = ESC + SP + b'8'
    # same as 'sn msg' key

class SendMessageResponse(MessageLTA): # 6-106
    prefix = ESC + SP + b'8'

# 6-107
class ReadAll(Command):
    prefix = ESC + b'#8'
################ Print ################
# 6-108
class PrintLine(Command):
    prefix = ESC + b'U'

class PrintLineKeyAttention(Message): # 6-36
    prefix = ESC + b'U'

# 6-109
class PrintScreen(Command):
    prefix = ESC + SP + b'W'
    # "print" key with shift

# 6-110
class PrintMessage(Command):
    prefix = ESC + b'V'

class PrMsgKeyAttention(Message): # 6-36
    prefix = ESC + b'V'

# 6-111
class PrintViewport(Command):
    prefix = ESC + b'W'

class PrintKeyAttention(Message): # 6-36
    prefix = ESC + b'W'

################ Function Key Control ################
# 6-112
class LoadProgrammableFunctionKey(Command):
    prefix = ESC + b'!='
    terminator = ESC + b'='

    def command(self):
        raise NotImplementedError
        fn = fnx = ff = fp = 0
        msg = bytearray([fn, fnx, ff, fp])
        return prefix + msg + terminator

# 6-116
class SetAllDefaultFunctionKeys(Command):
    prefix = ESC + SP + b't'

# 6-117
class SetDefaultFunctionKey(Command):
    prefix = ESC + b't'

    def command(self):
        fn = fnx = 0
        raise NotImplementedError()
        # return prefix + bytearray([fn, fnx])

class FunctionKeyAID(MessageLTA):
    pass

class FunctionKeyAID1(FunctionKeyAID):
    prefix = ESC + b'a'
class FunctionKeyAID13(FunctionKeyAID):
    prefix = ESC + b'!a'
class FunctionKeyAID25(FunctionKeyAID):
    prefix = ESC + b'"a'
class FunctionKeyAID2(FunctionKeyAID):
    prefix = ESC + b'b'
class FunctionKeyAID14(FunctionKeyAID):
    prefix = ESC + b'!b'
class FunctionKeyAID26(FunctionKeyAID):
    prefix = ESC + b'"b'
class FunctionKeyAID3(FunctionKeyAID):
    prefix = ESC + b'c'
class FunctionKeyAID15(FunctionKeyAID):
    prefix = ESC + b'!c'
class FunctionKeyAID27(FunctionKeyAID):
    prefix = ESC + b'"c'
class FunctionKeyAID4(FunctionKeyAID):
    prefix = ESC + b'd'
class FunctionKeyAID16(FunctionKeyAID):
    prefix = ESC + b'!d'
class FunctionKeyAID28(FunctionKeyAID):
    prefix = ESC + b'"d'
class FunctionKeyAID5(FunctionKeyAID):
    prefix = ESC + b'e'
class FunctionKeyAID17(FunctionKeyAID):
    prefix = ESC + b'!e'
class FunctionKeyAID29(FunctionKeyAID):
    prefix = ESC + b'"e'
class FunctionKeyAID6(FunctionKeyAID):
    prefix = ESC + b'f'
class FunctionKeyAID18(FunctionKeyAID):
    prefix = ESC + b'!f'
class FunctionKeyAID30(FunctionKeyAID):
    prefix = ESC + b'"f'
class FunctionKeyAID7(FunctionKeyAID):
    prefix = ESC + b'g'
class FunctionKeyAID19(FunctionKeyAID):
    prefix = ESC + b'!g'
class FunctionKeyAID31(FunctionKeyAID):
    prefix = ESC + b'"g'
class FunctionKeyAID8(FunctionKeyAID):
    prefix = ESC + b'h'
class FunctionKeyAID20(FunctionKeyAID):
    prefix = ESC + b'!h'
class FunctionKeyAID32(FunctionKeyAID):
    prefix = ESC + b'"h'
class FunctionKeyAID9(FunctionKeyAID):
    prefix = ESC + b'i'
class FunctionKeyAID21(FunctionKeyAID):
    prefix = ESC + b'!i'
class FunctionKeyAID33(FunctionKeyAID):
    prefix = ESC + b'"i'
class FunctionKeyAID10(FunctionKeyAID):
    prefix = ESC + b'j'
class FunctionKeyAID22(FunctionKeyAID):
    prefix = ESC + b'!j'
class FunctionKeyAID34(FunctionKeyAID):
    prefix = ESC + b'"j'
class FunctionKeyAID11(FunctionKeyAID):
    prefix = ESC + b'k'
class FunctionKeyAID23(FunctionKeyAID):
    prefix = ESC + b'!k'
class FunctionKeyAID35(FunctionKeyAID):
    prefix = ESC + b'"k'
class FunctionKeyAID12(FunctionKeyAID):
    prefix = ESC + b'l'
class FunctionKeyAID24(FunctionKeyAID):
    prefix = ESC + b'!l'
class FunctionKeyAID36(FunctionKeyAID):
    prefix = ESC + b'"l'
class PA1AID(FunctionKeyAID):
    prefix = ESC + b'!m'
class PA2AID(FunctionKeyAID):
    prefix = ESC + b'!n'
class PA3AID(FunctionKeyAID):
    prefix = ESC + b'!o'
################ Character Set ################
# Line drawing mode is ctrl-backspace, super on ctrl+keypad 7, sub is ctrl+keypad 4
# 6-120
class SelectCharacterSetG0Ascii(Command):
    prefix = ESC + b'<@'

class SelectCharacterSetG1Ascii(Command):
    prefix = ESC + b'>@'

class SelectCharacterSetG0Special(Command):
    prefix = ESC + b'<A'

class SelectCharacterSetG1Special(Command):
    prefix = ESC + b'>A'

# This appears to be ISO8859, see F-5
class SelectCharacterSetG0Extra(Command):
    prefix = ESC + b'<B'

class SelectCharacterSetG1Extra(Command):
    prefix = ESC + b'>B'

################ Communications Control ################
# 6-121
class BeginOutboundTrace(Command):
    prefix = ESC + SP + b':'

class EndOutboundTrace(Command):
    prefix = ESC + SP + b';'

################ DLE Sequences ################
# 6-130
class MandatoryDisconnect(Command):
    prefix = DLE + EOT

class EnterTransparentMode(Command):
    prefix = DLE + STX

class ExitTransparentMode(Command):
    prefix = DLE + ETX

class BeginPassThrough(Command):
    prefix = DLE + DC2

class EndPassThrough(Command):
    prefix = DLE + DC4

class IBM3151():
    commands = [
        SetControl1Command,
        ReadControl1Command,
        SetControl2Command,
        ReadControl2Command,
        SetControl3Command,
        ReadControl3Command,
        SetControl4Command,
        ReadControl4Command,
        SetControl5Command,
        ReadControl5Command,
        SetControl6Command,
        ReadControl6Command,
        SetControl7Command,
        ReadControl7Command,
        EnablePrintKeyAttention,
        DisablePrintKeyAttentionCommand,
        EnableResetKeyAttentionCommand,
        DisableResetKeyAttentionCommand,
        KeyboardLockCommand,
        KeyboardUnlockCommand,
        ResetKeyboardLockCommand,
        ReadModelCommand,
        ReadModelExtendedCommand,
        ReadStatusCommand,
        ReadTerminalIdCommand,
        CancelCommand,
        ResetToInitialStateCommand,
        CursorHomeCommand,
        CursorUpCommand,
        CursorDownCommand,
        CursorRightCommand,
        CursorLeftCommand,
        IndexCommand,
        ReverseIndexCommand,
        InsertCursorCommand,
        NextLineCommand,
        ReadCursorAddressCommand,
        ResetBufferAddressModeCommand,
        AddressCommand,
        SetBufferAddressCommand,
        SetCursorAddressCommand,
        ExtendedAddressCommand,
        SetBufferExtendedAddressCommand,
        SetCursorExtendedAddressCommand,
        SetColumnTabCommand,
        ClearColumnTabCommand,
        ClearAllColumnTabCommand,
        BackTabCommand,
        ClearAllCommand,
        ClearPageCommand,
        EraseEOLCommand,
        EraseEOPCommand,
        EraseInputCommand,
        DeleteCharacter,
        DeleteLineCommand,
        InsertCharacterCommand,
        InsertLineCommand,
        DisplayHostMessage,
        WriteHostMessage,
        WriteSendMark,
        SetFieldAttribute,
        SetCharacterAttribute,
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
        CreateViewportCommand,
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
        LoadProgrammableFunctionKey,
        SetAllDefaultFunctionKeys,
        SetDefaultFunctionKey,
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
    ]
    parsers = [
        CursorUp, # 6-52
        CursorDown, # 6-52
        CursorRight, # 6-52
        CursorLeft, # 6-52
        CursorHome, # 6-51
        EraseEOL, # 6-71
        EraseEOP, # 6-72
        EraseInput, # 6-72
        Clear, # 6-70
        DeleteLine, # 6-75
        InsertLine, # 6-78
        Delete, # 6-74
        PrintKeyAttention, # 6-36
        PrintLineKeyAttention, # 6-36
        PrMsgKeyAttention, # 6-36
        SetBufferAddressResponse, # 6-58
        SetCursorAddressResponse, # 6-62
        SetBufferExtendedAddressResponse, # 6-58
        SetCursorExtendedAddressResponse, # 6-64
        BackTab, # 6-68
        SetFieldAttributeResponse, # 6-83
        ReadStatusResponse, # 6-46
        SendPageResponse, # 6-105
        ReadControl1Response, # 6-13
        ReadModelResponse, # 6-40
        PrintShiftKeyAttention, # 6-36
        SelectHostPartitionResponse, # 6-99
        SendMessageResponse, # 6-106
        ReadControl2Response, # 6-16
        ResetKey, # 6-37
        ReadTerminalIDResponse, # 6-48
        SelectActivePartitionResponse, # 6-98
        SendLineResponse, # 6-104
        ReadControl3Response, # 6-19
        ExtendedReadModelResponse, # 6-42
        JumpPartitionResponse, # 6-100
        ReadControl4Response, # 6-22
        ReadControl5Response, # 6-24
        ReadControl6Response, # 6-29
        ReadControl7Response, # 6-33
        FunctionKeyAID1,
        FunctionKeyAID13,
        FunctionKeyAID25,
        FunctionKeyAID2,
        FunctionKeyAID14,
        FunctionKeyAID26,
        FunctionKeyAID3,
        FunctionKeyAID15,
        FunctionKeyAID27,
        FunctionKeyAID4,
        FunctionKeyAID16,
        FunctionKeyAID28,
        FunctionKeyAID5,
        FunctionKeyAID17,
        FunctionKeyAID29,
        FunctionKeyAID6,
        FunctionKeyAID18,
        FunctionKeyAID30,
        FunctionKeyAID7,
        FunctionKeyAID19,
        FunctionKeyAID31,
        FunctionKeyAID8,
        FunctionKeyAID20,
        FunctionKeyAID32,
        FunctionKeyAID9,
        FunctionKeyAID21,
        FunctionKeyAID33,
        FunctionKeyAID10,
        FunctionKeyAID22,
        FunctionKeyAID34,
        FunctionKeyAID11,
        FunctionKeyAID23,
        FunctionKeyAID35,
        FunctionKeyAID12,
        FunctionKeyAID24,
        FunctionKeyAID36,
        PA1AID,
        PA2AID,
        PA3AID,

    ]
    def __init__(self, tty, lta=LTA, insert_mode=False):
        self.tty = tty
        self.lta = lta
        self.parse_tree = dict()
        for parser in self.parsers:
            self.register_parser(parser)
        if insert_mode:
            self.register_parser(InsertCharacter)
        else:
            self.register_parser(InsertKey)
        for command in self.commands:
            self.register_command(command)

    def register_command(self, command):
        cmd = command(tty, lta=self.lta)
        self.__dict__[command.__name__] = cmd.write

    def register_parser(self, parser):
        depth = self.parse_tree
        for char in parser.prefix[:-1]:
            if char not in depth:
                depth[char] = dict()
            depth = depth[char]
        depth[parser.prefix[-1]] = parser

    def read_lines(self):
        while True:
            yield self.read()

    def dump(self):
        for line in self.read_lines():
            print(line)

    def read(self):
        prefix = b''
        path = self.parse_tree
        while type(path) == dict:
            prefix += self.tty.read()
            if prefix[-1] not in path:
                if len(prefix) > 1:
                    return Unknown(self.tty, prefix)
                else:
                    return Character(self.tty, prefix)
            else:
                path = path[prefix[-1]]
        parser = path(self.tty, prefix).read()
        parser.parse()
        return parser

    def write(self, cmd):
        self.tty.write(cmd)


def render_char_table(transparent=False):
    def render_row(row, charset, transparent=False):
        SelectCharacterSetG0Ascii(tty).write()
        tty.write(bytes(f"   {row:x} ", "ascii"))
        tty.write(charset)
        for j in range(0, 16):
            c = ((row << 4) + j)
            if (c >= 0x80 and c < 0xa0) or c == 0x7f or c == 0xff or c < 0x20:
                if not transparent:
                    tty.write(b' ')
                    continue
                EnterTransparentMode(tty).write()
                if c == 0x10 or c == 0x90:
                    tty.write(DLE*2)
                else:
                    tty.write(c.to_bytes(1, byteorder='big'))
                ExitTransparentMode(tty).write()
            else:
                tty.write(c.to_bytes(1, byteorder='big'))

    def header(es):
        tty.write(es[1:3])
        tty.write(es[4:6])
        tty.write(b' 0123456789abcdef')

    def table(*es, transparent=False):
        if transparent:
            ExitTransparentMode(tty).write()
        ClearAllCommand(tty).write()
        tty.write(b' '*24*80)
        CursorHomeCommand(tty).write()
        SelectCharacterSetG0Ascii(tty).write()
        spacer = b' '
        header(es[0])
        for e in es[1:]:
            tty.write(spacer)
            header(e)
        tty.write(b'\r\n')
        for i in range(0, 16):
            render_row(i, es[0], transparent=transparent)
            for e in es[1:]:
                tty.write(spacer)
                render_row(i, e, transparent=transparent)
            tty.write(b'\r\n')
        if transparent:
            EnterTransparentMode(tty).write()

    table(
          SelectCharacterSetG0Ascii(tty).command() +
          SelectCharacterSetG1Special(tty).command(),
          SelectCharacterSetG0Ascii(tty).command() +
          SelectCharacterSetG1Extra(tty).command(),
      transparent=transparent
    )
    tty.flush()

if __name__ == "__main__":
    tty = serial.Serial('/dev/tty.usbserial-AB0N40KS',
                        19200,
                        # 38400,
                        bytesize=8, rtscts=True, parity=serial.PARITY_ODD)

    # ResetToInitialStateCommand(tty).write()
    # time.sleep(1)
    # ExitTransparentMode(tty).write()
    # ClearPageCommand(tty).write()
    # time.sleep(5)
    # render_char_table(transparent=False)
    ibm = IBM3151(tty, lta=CR)
    ibm.dump()
