import base64
import json
import os
import struct
import subprocess
import unittest
import zlib
from unittest.mock import patch

from afk_sh import battle_view, dots, engine


class NativeRenderer(unittest.TestCase):
    def test_no_browser_fallback(self):
        with patch.object(dots, "renderer", return_value=None), patch("subprocess.Popen") as run:
            with self.assertRaises(FileNotFoundError):
                dots.start()
            run.assert_not_called()

    @unittest.skipUnless(dots.BINARY.is_file(), "build renderer/Cargo.toml in release mode")
    def test_standalone_renderer(self):
        game = engine.new()
        frames = [dots.snapshot(game, *battle_view.state(game))]
        frames += [dots.shot(k % 10, k, 16) for k in range(16)]
        frames += [dots.showcase_shot(17), dict(frames[0], reduced=True, companion=[2, True])]
        frames += [
            dict(wardrobeLeft=40, clock=400, rank=4, bramSkin=skin, uniform=0)
            for skin in (None, 1)
        ]
        data = b"".join(json.dumps(s).encode() + b"\n" for s in frames)
        # Neither a browser nor a JS executable can be resolved via PATH.
        result = subprocess.run(
            [dots.BINARY], input=data, capture_output=True, timeout=30, env=dict(os.environ, PATH="")
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        lines = result.stdout.splitlines()
        self.assertEqual(len(lines), len(frames))
        for state, line in zip(frames, lines):
            image = base64.b64decode(line, validate=True)
            self.assertEqual(image[:8], b"\x89PNG\r\n\x1a\n")
            w, h = (640, 640) if "wardrobeLeft" in state else (1520, 630)
            self.assertEqual(struct.unpack(">II", image[16:24]), (w, h))
            chunks = bytearray()
            pos = 8
            while pos < len(image):
                length = int.from_bytes(image[pos : pos + 4], "big")
                if image[pos + 4 : pos + 8] == b"IDAT":
                    chunks.extend(image[pos + 8 : pos + 8 + length])
                pos += 12 + length
            pixels = zlib.decompress(chunks)
            self.assertEqual(len(pixels), h * (4 * w + 1))
            self.assertGreater(len(set(pixels)), 64)

    @unittest.skipUnless(dots.BINARY.is_file(), "build renderer/Cargo.toml in release mode")
    def test_reference_frames(self):
        """Frozen QuickJS output in input order, including palette and sprite cache changes."""
        import hashlib
        from pathlib import Path

        rows = json.loads(Path(__file__).with_name("render_frames.json").read_text(encoding="utf8"))
        payload = b"".join(json.dumps(state).encode() + b"\n" for state, _ in rows)
        out = subprocess.check_output(
            [dots.BINARY, "--frame-clock"], input=payload, env=dict(os.environ, PATH=""), timeout=30
        )
        for (state, digest), encoded in zip(rows, out.splitlines(), strict=True):
            self.assertEqual(hashlib.sha256(base64.b64decode(encoded)).hexdigest(), digest, state)
