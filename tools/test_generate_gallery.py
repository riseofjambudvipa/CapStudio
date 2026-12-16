# SPDX-License-Identifier: Apache-2.0
"""Unit tests for tools/generate_gallery.py."""

from __future__ import annotations

import struct
import sys
import tempfile
import unittest
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import generate_gallery as gg


def make_png_bytes(width: int, height: int) -> bytes:
    """Build a valid minimal RGB PNG with accurate IHDR/IDAT/IEND CRCs."""

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    raw_scanlines = b"".join(b"\x00" + (b"\x10\x14\x22" * width) for _ in range(height))
    idat = zlib.compress(raw_scanlines, level=1)
    return gg.PNG_SIGNATURE + chunk(b"IHDR", ihdr) + chunk(b"IDAT", idat) + chunk(b"IEND", b"")


class GenerateGalleryTests(unittest.TestCase):
    def test_validate_png_accepts_real_desktop_mobile_and_minimum_dimensions(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name, w, h in (
                ("desktop.png", 1440, 900),
                ("mobile.png", 390, 844),
                ("minimum.png", 120, 240),
            ):
                p = root / name
                p.write_bytes(make_png_bytes(w, h))
                got_w, got_h, sha = gg.validate_png(p)
                self.assertEqual((got_w, got_h), (w, h))
                self.assertEqual(len(sha), 64)

    def test_validate_png_rejects_empty_fake_corrupt_and_undersized_files(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)

            empty = root / "empty.png"
            empty.write_bytes(b"")
            with self.assertRaisesRegex(ValueError, "empty or truncated"):
                gg.validate_png(empty)

            fake_magic = root / "fake.png"
            fake_magic.write_bytes(b"NOT_A_REAL_PNG_FILE_CONTENT_PADDING_1234567890")
            with self.assertRaisesRegex(ValueError, "magic bytes"):
                gg.validate_png(fake_magic)

            corrupt_crc = bytearray(make_png_bytes(160, 260))
            corrupt_crc[29] ^= 0xFF  # flip IHDR CRC byte
            bad_crc_file = root / "bad_crc.png"
            bad_crc_file.write_bytes(bytes(corrupt_crc))
            with self.assertRaisesRegex(ValueError, "corrupt CRC"):
                gg.validate_png(bad_crc_file)

            truncated = root / "truncated.png"
            truncated.write_bytes(make_png_bytes(160, 260)[:-16])
            with self.assertRaisesRegex(ValueError, "truncated|missing required"):
                gg.validate_png(truncated)

            undersized = root / "tiny.png"
            undersized.write_bytes(make_png_bytes(100, 100))
            with self.assertRaisesRegex(ValueError, "below minimum"):
                gg.validate_png(undersized)

    def test_generate_gallery_outputs_html_markdown_and_filters_invalid(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            inp = root / "collected"
            out = root / "gallery"
            summary = root / "step_summary.md"

            (inp / "screenshots-linux").mkdir(parents=True)
            (inp / "screenshots-web").mkdir(parents=True)
            (inp / "screenshots-linux" / "linux_home.png").write_bytes(make_png_bytes(1280, 720))
            (inp / "screenshots-web" / "web_mobile_390x844.png").write_bytes(make_png_bytes(390, 844))
            (inp / "screenshots-web" / "corrupt_fake.png").write_bytes(b"placeholder text")

            entries, rejected = gg.generate_gallery(
                input_dir=inp,
                output_dir=out,
                commit_sha="abc1234deadbeef",
                summary_file=summary,
            )
            self.assertEqual(len(entries), 2)
            self.assertEqual(len(rejected), 1)
            self.assertIn("corrupt_fake.png", rejected[0][0])

            html_text = (out / "index.html").read_text(encoding="utf-8")
            md_text = (out / "README.md").read_text(encoding="utf-8")
            summary_text = summary.read_text(encoding="utf-8")

            self.assertIn("abc1234deadbeef", html_text)
            self.assertIn('data-platform="linux"', html_text)
            self.assertIn("1280&times;720", html_text)
            self.assertIn("390&times;844", html_text)
            self.assertIn("SHA-256:", html_text)
            self.assertNotIn("corrupt_fake.png", html_text)

            self.assertIn("| Linux | `linux_home.png` | `1280x720`", md_text)
            self.assertIn("| Web | `web_mobile_390x844.png` | `390x844`", md_text)
            self.assertIn("## Rejected Files", md_text)
            self.assertEqual(md_text.strip(), summary_text.strip())


if __name__ == "__main__":
    unittest.main()
