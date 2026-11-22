from ibm3151 import *

import sys

sys.stdout.reconfigure(encoding="iso-8859-1")
i = sys.stdin.read(1)
while i != '':
    try:
        j = i.encode("iso-8859-1")
    except UnicodeEncodeError:
        j = b'\x1a'
    c = unicode_to_ibm3151.get(i, j)
    sys.stdout.write(c.decode("iso-8859-1"))
    i = sys.stdin.read(1)
