"""Lossless indexed grid previews for the standalone gallery."""

import base64
import struct
import zlib

from afk_sh import gallery, pixel


def png(grid):
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))

    palette = {
        i: bytes.fromhex(gallery.xterm(i)) + b"\xff"
        for i in set().union(*map(set, grid))
        if i is not None
    }
    palette[None] = bytes(4)
    raw = b"".join(b"\0" + b"".join(palette[i] for i in row) for row in grid)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", len(grid[0]), len(grid), 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def portrait(h, n, t, skin=None):
    grid = pixel.sprite(h, n, 96, 144, skin, 0, (None,) * 4, *pixel.preview_pose(t, h))
    data = base64.b64encode(png(grid)).decode()
    return f'<img class="form" alt="" src="data:image/png;base64,{data}">'


def sheet(count=None):
    """Static companion to the animated gallery, one hero per row."""
    from afk_sh import forms

    grid = []
    for h, names in enumerate(forms.NAMES[:count]):
        poses = [pixel.sprite(h, n, 96, 144, None, 0, (None,) * 4, 0, 0) for n in range(len(names))]
        for row in zip(*poses):
            scan = [233 if x is None else x for part in row for x in part for _ in range(2)]
            grid.extend((scan, scan))
    return png(grid)
