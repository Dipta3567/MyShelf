"""Lists every file inside an NSIS installer, without running it:

    python -I scripts/dev/installer_files.py setup.exe [folder to save them in]
"""
import hashlib
import lzma
import struct
import sys
from pathlib import Path

data = Path(sys.argv[1]).read_bytes()
at = data.index(b"\xef\xbe\xad\xdeNullsoftInst") - 4
flags, _, _, _, _, header, length = struct.unpack("<IIIIIII", data[at:at + 28])
body = data[at + 28:]
print(f"start program (NSIS stub): {at} bytes, sha256 {hashlib.sha256(data[:at]).hexdigest()}")
print(f"flags {flags:#x}, script {header} bytes, archive {length} bytes, behind the archive: {len(data) - at - length} bytes")
prop = body[0]
lc, rest = prop % 9, prop // 9
filters = [{"id": lzma.FILTER_LZMA1, "dict_size": struct.unpack("<I", body[1:5])[0], "lc": lc, "lp": rest % 5, "pb": rest // 5}]
unpacker = lzma.LZMADecompressor(lzma.FORMAT_RAW, filters=filters)
whole = unpacker.decompress(body[5:])
place, number = 0, 0
while place + 4 <= len(whole):
    size = struct.unpack("<I", whole[place:place + 4])[0]
    part = whole[place + 4:place + 4 + size]
    place += 4 + size
    kind = "script" if number == 0 else "program" if part[:2] == b"MZ" else "picture" if part[:2] in (b"BM", b"\x89P") else "icon" if part[:4] == b"\0\0\1\0" else "text/other"
    print(f"{number:3} {size:>11} {kind:10} {hashlib.sha256(part).hexdigest()}")
    if len(sys.argv) > 2:
        Path(sys.argv[2], f"{number:02}.{'exe' if kind == 'program' else 'bin'}").write_bytes(part)
    number += 1
