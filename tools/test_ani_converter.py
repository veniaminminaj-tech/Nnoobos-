#!/usr/bin/env python3
"""Self-test the ANI parser using a tiny generated RIFF/ACON cursor."""
from __future__ import annotations

import io
import struct
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
from ani_to_kxan import convert, parse_ani


def chunk(tag: bytes, body: bytes) -> bytes:
    return tag + struct.pack("<I", len(body)) + body + (b"\\0" if len(body) & 1 else b"")


def make_cur(color: tuple[int, int, int, int]) -> bytes:
    image = Image.new("RGBA", (32, 32), color)
    stream = io.BytesIO()
    image.save(stream, format="PNG")
    png = stream.getvalue()
    header = struct.pack("<HHH", 0, 2, 1)
    entry = struct.pack("<BBBBHHII", 32, 32, 0, 0, 0, 0, len(png), 22)
    return header + entry + png


def make_ani() -> bytes:
    frames = [chunk(b"icon", make_cur((255, 0, 0, 255))),
              chunk(b"icon", make_cur((0, 255, 0, 255)))]
    frame_list = chunk(b"LIST", b"fram" + b"".join(frames))
    header = chunk(b"anih", struct.pack("<9I", 36, 2, 2, 0, 0, 0, 0, 6, 0))
    rates = chunk(b"rate", struct.pack("<2I", 6, 12))
    body = b"ACON" + header + rates + frame_list
    return b"RIFF" + struct.pack("<I", len(body)) + body


def main() -> None:
    images, durations = parse_ani(make_ani())
    assert len(images) == 2, f"expected 2 frames, got {len(images)}"
    assert images[0].size == (32, 32)
    assert images[0].getpixel((0, 0)) == (255, 0, 0, 255)
    assert images[1].getpixel((0, 0)) == (0, 255, 0, 255)
    assert durations == [100, 200], f"unexpected durations: {durations}"
    packed = convert(make_ani())
    assert packed[:4] == b"KXAN"
    assert struct.unpack_from("<H", packed, 4)[0] == 2
    assert len(packed) == 6 + 2 * (2 + 32 * 32 * 4)
    print("ANI converter self-test passed: 2 RGBA frames, 100ms/200ms.")


if __name__ == "__main__":
    main()
