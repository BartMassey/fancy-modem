#!/usr/bin/python

import random

with open("msg.v", "wb") as f:
    for _ in range(1024//8):
        x = ord('a') + random.randrange(26)
        for i in reversed(range(8)):
            b = (x >> i) & 1
            f.write(bytes([b]))

