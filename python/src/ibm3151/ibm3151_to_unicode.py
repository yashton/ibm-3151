from ibm3151 import *

import sys

i = bytearray(sys.stdin.buffer.read(3))
alt = False
while i != b'':
    if i == b'\x1b>A':
        alt = True
        i = bytearray(sys.stdin.buffer.read(3))
    elif i == b'\x1b>B':
        alt = False
        i = bytearray(sys.stdin.buffer.read(3))
    else:
        j = i.take_bytes(1)
        d = j.decode("iso-8859-1")
        c = ibm3151_to_unicode.get(j, d) if alt else d
        sys.stdout.write(c)
        i += sys.stdin.buffer.read(1)
