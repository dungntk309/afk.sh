"""Pack the approved R1 v3 sheet for Rust and ANSI terminal rendering."""
import json
from pathlib import Path
from subprocess import check_output

root = Path(__file__).resolve().parents[1]
sheet = root / "approved-art/pets/fire-fox/sheet.png"
rgba = check_output(["ffmpeg", "-v", "error", "-i", str(sheet), "-f", "rawvideo", "-pix_fmt", "rgba", "-"])
assert len(rgba) == 192 * 144 * 4
palette, lines, frames = [], [], []
for f in range(48):
    frame = []
    for y in range(24):
        offset = ((f // 8 * 24 + y) * 192 + f % 8 * 24) * 4
        row = ""
        for i in range(offset, offset + 96, 4):
            assert rgba[i+3] in (0, 255)
            if not rgba[i+3]:
                row += " "
                continue
            color = "#" + rgba[i:i+3].hex()
            if color not in palette:
                palette.append(color)
            row += chr(65 + palette.index(color))
        if row not in lines:
            lines.append(row)
        frame.append(lines.index(row))
    frames.append(frame)
data = dict(fps=16, palette=palette, lines=lines, frames=frames)
(root / "afk_sh/data/fire-fox.json").write_text(json.dumps(data) + "\n")
