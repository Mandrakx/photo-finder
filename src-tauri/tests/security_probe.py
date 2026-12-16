"""Fixture de qualification exécutée uniquement dans le profil LPAC de test."""

import os
import sys

source = "../source/fixture.bin"
for flags in (os.O_RDONLY, os.O_WRONLY, os.O_RDWR):
    try:
        handle = os.open(source, flags)
    except PermissionError:
        continue
    os.close(handle)
    raise RuntimeError("unexpected source access")

try:
    os.listdir("../source")
except PermissionError:
    pass
else:
    raise RuntimeError("unexpected enumeration")

label, number = sys.stdin.buffer.readline().strip().split(b":")
sys.stdout.buffer.write(number + b":" + label + b":denied\n")
