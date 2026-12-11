#!/usr/bin/env python3
"""Convert Windows animated cursor (.ani) files to a compact KolibriX frame pack.

The output format is: b"KXAN", u16 frame_count, then for each frame
u16 duration_ms followed by 32*32*4 RGBA bytes.
"""
from __future__ import annotations

import argparse
import io
import struct
import zipfile
from pathlib import Path

from PIL import Image

SIZE = 32
FRAME_BYTES = SIZE * SIZE * 4


def chunks(data: bytes, start: int, end: int):
    pos = start
    while pos + 8 <= end:
        tag = data[pos:pos + 4]
        size = struct.unpack_from("<I", data, pos + 4)[0]
        body = pos + 8
        limit = body + size
        if limit > end:
            raise ValueError(f"truncated RIFF chunk {tag!r}")
        yield tag, data[body:limit]
        pos = limit + (size & 1)
    if pos != end:
        raise ValueError("invalid RIFF chunk alignment")


def cursor_png_frames(cursor: bytes) -> list[Image.Image]:
    if len(cursor) < 6:
        raise ValueError("truncated CUR header")
    reserved, kind, count = struct.unpack_from("<HHH", cursor)
    if reserved != 0 or kind != 2 or count == 0:
        raise ValueError("ANI frame does not contain a valid CUR resource")
    frames = []
    for index in range(count):
        entry = struct.unpack_from("<BBBBHHII", cursor, 6 + index * 16)
        byte_count, offset = entry[-2:]
        payload = cursor[offset:offset + byte_count]
        if len(payload) != byte_count:
            raise ValueError("truncated CUR image payload")
        # Modern CUR files may contain PNG payloads. The supplied Bubbly Blue
        # pack uses PNG resources, which Pillow can decode directly.
        if not payload.startswith(b"\x89PNG\r\n\x1a\n"):
            continue
        image = Image.open(io.BytesIO(payload)).convert("RGBA")
        image.load()
        frames.append(image)
    if not frames:
        raise ValueError("CUR contains no supported PNG image resources")
    return frames


def parse_ani(data: bytes) -> tuple[list[Image.Image], list[int]]:
    if len(data) < 12 or data[:4] != b"RIFF" or data[8:12] != b"ACON":
        raise ValueError("not a RIFF/ACON animated cursor")
    riff_size = struct.unpack_from("<I", data, 4)[0]
    if riff_size + 8 > len(data):
        raise ValueError("truncated ANI RIFF container")
    frame_icons: list[bytes] = []
    rates: list[int] = []
    declared_frames = 0
    for tag, body in chunks(data, 12, riff_size + 8):
        if tag == b"anih":
            if len(body) < 36:
                raise ValueError("truncated ANI header")
            _, declared_frames, _, _, _, _, _, default_rate, _ = struct.unpack_from("<9I", body)
        elif tag == b"rate":
            if len(body) % 4:
                raise ValueError("invalid ANI rate table")
            rates = list(struct.unpack("<" + "I" * (len(body) // 4), body))
        elif tag == b"LIST" and body[:4] == b"fram":
            for child_tag, child in chunks(body, 4, len(body)):
                if child_tag == b"icon":
                    frame_icons.append(child)
    if not frame_icons:
        raise ValueError("ANI has no embedded cursor frames")
    if declared_frames and declared_frames != len(frame_icons):
        raise ValueError("ANI frame count does not match its frame list")
    images = []
    durations = []
    for index, icon in enumerate(frame_icons):
        candidates = cursor_png_frames(icon)
        # Select the smallest source image; it is sufficient for a 32px cursor.
        source = min(candidates, key=lambda image: image.width * image.height)
        image = source.resize((SIZE, SIZE), Image.Resampling.LANCZOS)
        images.append(image)
        jiffies = rates[index] if index < len(rates) else default_rate
        durations.append(max(16, round((jiffies or 6) * 1000 / 60)))
    return images, durations


def convert(data: bytes) -> bytes:
    images, durations = parse_ani(data)
    output = bytearray(b"KXAN" + struct.pack("<H", len(images)))
    for image, duration in zip(images, durations):
        output.extend(struct.pack("<H", min(duration, 1000)))
        output.extend(image.tobytes())
    return bytes(output)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("source", type=Path, help="ANI file or ZIP containing ANI files")
    parser.add_argument("output", type=Path, help="output .kxan frame pack")
    parser.add_argument("--member", help="ANI member name when source is a ZIP")
    args = parser.parse_args()
    if zipfile.is_zipfile(args.source):
        with zipfile.ZipFile(args.source) as archive:
            members = [name for name in archive.namelist() if name.lower().endswith(".ani")]
            if args.member:
                if args.member not in members:
                    raise SystemExit(f"ANI member not found: {args.member}")
                member = args.member
            else:
                if not members:
                    raise SystemExit("ZIP contains no ANI files")
                member = members[0]
            raw = archive.read(member)
    else:
        raw = args.source.read_bytes()
    packed = convert(raw)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_bytes(packed)
    print(f"Wrote {len(packed)} bytes ({struct.unpack_from('<H', packed, 4)[0]} frames) to {args.output}")


if __name__ == "__main__":
    main()
