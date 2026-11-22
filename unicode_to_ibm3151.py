from ibm3151 import *

import sys

sys.stdout.reconfigure(encoding="iso-8859-1")
i = sys.stdin.read(1)
alt = False
while i != '':
    if i in unicode_to_ibm3151:
        if not alt:
            sys.stdout.write(b'\x1b>A'.decode("iso-8859-1"))
            alt = True
        sys.stdout.write(unicode_to_ibm3151[i].decode("iso-8859-1"))
    else:
        try:
            j = i.encode("iso-8859-1")
        except UnicodeEncodeError:
            j = b'\x1a'
        if alt and ord(j) >= 128:
            sys.stdout.write(b'\x1b>B'.decode("iso-8859-1"))
            alt = False
        sys.stdout.write(j.decode("iso-8859-1"))
    i = sys.stdin.read(1)
if alt:
    sys.stdout.write(b'\x1b>B'.decode("iso-8859-1"))
