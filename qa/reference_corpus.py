"""Reproduce the QA-001 PNG fixtures without reading any image input."""

import argparse
import io
import struct
import sys
import zipfile
import zlib
from pathlib import Path


CORPUS = Path(__file__).with_name("corpus") / "reference-v1"
WIDTH = 48
HEIGHT = 32


def _ifd(entries, offset):
    """Encode a little-endian TIFF image file directory and its out-of-line data."""
    directory = bytearray(struct.pack("<H", len(entries)))
    data = bytearray()
    data_offset = offset + 2 + len(entries) * 12 + 4
    for tag, field_type, count, value in entries:
        directory.extend(struct.pack("<HHI", tag, field_type, count))
        if len(value) <= 4:
            directory.extend(value.ljust(4, b"\0"))
        else:
            directory.extend(struct.pack("<I", data_offset + len(data)))
            data.extend(value)
            if len(data) % 2:
                data.append(0)
    return bytes(directory) + b"\0" * 4 + data


def _exif(date, gps):
    ifd0_offset = 8
    entries = [(0x0112, 3, 1, struct.pack("<H", 1)), (0x8769, 4, 1, bytes(4))]
    if gps:
        entries.append((0x8825, 4, 1, bytes(4)))
    exif_offset = ifd0_offset + len(_ifd(entries, ifd0_offset))
    exif_ifd = _ifd([(0x9003, 2, 20, date.encode("ascii") + b"\0")], exif_offset)
    entries[1] = (0x8769, 4, 1, struct.pack("<I", exif_offset))
    gps_ifd = b""
    if gps:
        gps_offset = exif_offset + len(exif_ifd)
        entries[2] = (0x8825, 4, 1, struct.pack("<I", gps_offset))
        gps_ifd = _ifd(
            [
                (0, 1, 4, b"\x02\x03\x00\x00"),
                (1, 2, 2, b"N\0"),
                (2, 5, 3, struct.pack("<6I", 48, 1, 39, 1, 0, 1)),
                (3, 2, 2, b"W\0"),
                (4, 5, 3, struct.pack("<6I", 2, 1, 1, 1, 30, 1)),
            ],
            gps_offset,
        )
    return b"II*\0" + struct.pack("<I", ifd0_offset) + _ifd(entries, ifd0_offset) + exif_ifd + gps_ifd


def _chunk(kind, payload):
    return struct.pack(">I", len(payload)) + kind + payload + struct.pack(">I", zlib.crc32(kind + payload))


def _png(date, palette, gps=False):
    sky, ground, subject = palette
    rows = bytearray()
    for y in range(HEIGHT):
        rows.append(0)  # PNG filter None
        for x in range(WIDTH):
            in_subject = (x - 30) ** 2 + (y - 14) ** 2 < 64 or (12 <= x < 23 and 17 <= y < 28)
            color = subject if in_subject else sky if y < 21 else ground
            rows.extend(color)
    return b"\x89PNG\r\n\x1a\n" + b"".join(
        [
            _chunk(b"IHDR", struct.pack(">IIBBBBB", WIDTH, HEIGHT, 8, 2, 0, 0, 0)),
            _chunk(b"eXIf", _exif(date, gps)),
            _chunk(b"IDAT", zlib.compress(rows, level=0)),
            _chunk(b"IEND", b""),
        ]
    )


def reference_images():
    return {
        "sources/local/sans-gps.png": _png(
            "2022:05:04 12:00:00", ((78, 123, 177), (72, 133, 87), (208, 192, 139))
        ),
        "sources/local/hors-periode.png": _png(
            "2021:06:07 12:00:00", ((114, 139, 179), (65, 110, 82), (198, 155, 98))
        ),
        "sources/nas/saint-malo.png": _png(
            "2022:08:03 12:00:00", ((77, 132, 183), (54, 100, 133), (214, 197, 138)), gps=True
        ),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", action="store_true", help="write a reproducible ZIP to stdout")
    args = parser.parse_args()
    if args.archive:
        buffer = io.BytesIO()
        with zipfile.ZipFile(buffer, "w") as archive:
            manifest = (CORPUS / "manifest.json").read_text(encoding="utf-8")
            entries = {"manifest.json": manifest.encode("utf-8"), **reference_images()}
            for name, data in entries.items():
                member = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
                member.create_system = 3
                member.external_attr = 0o100644 << 16
                archive.writestr(member, data)
        sys.stdout.buffer.write(buffer.getvalue())
        return
    for name, image in reference_images().items():
        if (CORPUS / name).read_bytes() != image:
            raise SystemExit(f"Image divergente : {name}")
    print(f"{len(reference_images())} images de référence reproductibles")


if __name__ == "__main__":
    main()
