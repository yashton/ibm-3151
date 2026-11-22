from ibm3151 import *

import sys

i = sys.stdin.buffer.read(1)
while i != '':
    c = ibm3151_to_unicode.get(i, i.decode("iso-8859-1"))
    sys.stdout.write(c)
    i = sys.stdin.buffer.read(1)
