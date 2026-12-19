"""Bake the approved RGBA sheets into shared indexed rows for QuickJS and browsers."""
import argparse
import json
import re
import subprocess
import tempfile
import runpy
from pathlib import Path

from PIL import Image

parser = argparse.ArgumentParser()
mode = parser.add_mutually_exclusive_group()
mode.add_argument("--layers", type=Path, help="Export editable transparent material sheets")
mode.add_argument("--from-layers", type=Path, help="Repack a complete set of edited layer sheets")
args = parser.parse_args()
layers = args.layers
source_layers = args.from_layers.resolve() if args.from_layers else None
if layers:
    layers = layers.resolve()
    layers.mkdir(parents=True, exist_ok=True)

root = Path(__file__).resolve().parents[1]
hero = root / "approved-art/heroes/bram"
motion = hero / "motion"
art = runpy.run_path(str(motion / "build.py"))
palette = {v.lower(): k for k, v in art["P"].items()}
rows, frames, colors, clips = {}, {}, {}, {}
# Render a second pass with material IDs in place of ink. This preserves
# occlusion (e.g. a blade crossing the hair) even for identical silver pixels.
materials = ["base", "scarf", "armor", "hair", "off", "weapon"]


def rust_masks():
    source = (hero / "main.rs").read_text()
    # Reuse the approved pose substitutions without running its video exporter.
    changes = (hero / "skills/build.py").read_text()
    context = {"src": source}
    exec(changes[changes.index("a=src.index"):changes.index("with TemporaryDirectory")], context)
    result = {}
    with tempfile.TemporaryDirectory() as tmp:
        rs = Path(tmp) / "masks.rs"
        for z in range(-1, 4):
            code = source if z < 0 else context["src"]
            code = code[:code.index("fn frame(")]
            code = code.replace("pix: [u8; N],", "pix: [u8; N], layer: u8,")
            code = code.replace("as usize] = c\n", "as usize] = self.layer\n")
            code = code.replace("self.pix[i] = b'k'", "self.pix[i] = 0")
            for marker, layer in [
                ("// split silk", 1), ("// separate soles", 0),
                ("self.stamp(9+x/2", 2), ("self.stamp(\n            10 + x", 1),
                ("self.stamp(8+x", 3), ("self.stamp(7 + x", 2),
                ("self.stamp(sx", 4), ("// shoulder", 2),
                ("let n = a.abs()", 5), ("self.stamp(u - 1", 0),
                ("self.dot(gx, gy", 5), ("self.stamp(25, 17", 4),
            ]:
                assert code.count(marker) == 1, marker
                code = code.replace(marker, f"self.layer = {layer}; {marker}")
            rs.write_text(f"const SKILL:i32={z};\n" + code + """
fn main() {
    for f in 0..72 {
        let mut a = Frame {pix:[0;N], layer:0, x:0, y:0};
        a.bram(f);
        io::stdout().write_all(&a.pix).unwrap();
    }
}
""")
            exe = rs.with_suffix("")
            subprocess.run(["rustc", "--edition=2021", "-Awarnings", rs, "-o", exe], check=True)
            result[z] = Image.frombytes("L", (64, 40*72), subprocess.check_output([exe]))
    return result


def motion_masks():
    # Stamp the same transforms, including the tilted head during fall.
    code = (motion / "build.py").read_text()
    code = code[code.index("def sprite("):code.index("def scene(")]
    for marker, layer in [
        ("# Twin ribbons", 1), ("if moving:\n        # 8 frames", 0),
        ("stamp(x+9+lean", 2), ("stamp(cx+10,y+15", 1),
        ("if down and f>=22", 3), ("stamp(cx+7,y+17", 2),
        ("stamp(sx,sy", 4), ("if moving:\n        u=", 2),
        ("length=math.hypot", 5), ("stamp(u-1,v-1", 0),
        ("stamp(gx,gy", 5), ("# Navy cuirass", 2), ("for j in range(24):", 1),
        ("# Near pauldron", 2), ("# Foreshortened", 4),
        ("face=Image.new", 0), ("top=Image.new", 3),
    ]:
        assert code.count(marker) == 1, marker
        code = code.replace(marker, f"tag({layer})\n    {marker}")
    env = dict(art)
    inks = dict(art["P"])
    def tag(n):
        for key in inks:
            inks[key] = (n, 0, 0, 255)
    env.update(P=inks, tag=tag, outline=lambda im: im)
    source = (motion / "build.py").read_text()
    exec(source[source.index("def draw(im):"):source.index("def outline")] + code, env)
    return env


if not source_layers:
    rust = rust_masks()
    masks = motion_masks()


def material_map(name, f):
    if name == "attack" or name.startswith("skill"):
        strip = rust[-1 if name == "attack" else min(3, int(name[-1]))]
        return strip.crop((0, 40*f, 64, 40*f+40))
    frame = masks["portrait"](f) if name == "face" else masks["sprite"](name, f)
    return frame.getchannel("R")


def bake(im, kind, mask=None, sheets=None, origin=None):
    pixels = im.load()
    w, h = im.size
    body = mask is not None
    head = off = None
    if kind == "body":
        # Match the top silver lock and the two-pixel boss of the bronze shield.
        for y in range(h - 1):
            for x in range(w - 1):
                if mask.getpixel((x, y)) == 3 and pixels[x, y][:3] == (198, 239, 255) and pixels[x+1, y][:3] == (255, 255, 239):
                    if head is None or (x >= 12 and head[0] < 12):
                        head = x, y
                if mask.getpixel((x, y)) == 4 and pixels[x, y][:3] == (255, 242, 180) and pixels[x+1, y][:3] == (255, 206, 103):
                    if off is None and x+1 < w and y+1 < h and pixels[x, y+1][:3] == (255, 206, 103):
                        off = x - 4, y
        if head is None:
            # Bowed head in the last few frames of the fall.
            box = mask.point(lambda v: 255 if v == 3 else 0).getbbox()
            head = ((box[0] + box[2]) // 2, box[1])
    lines = []
    for y in range(h):
        line = []
        for x in range(w):
            rgba = pixels[x, y]
            if not rgba[3]:
                line.append(" ")
                continue
            ink = "#%02x%02x%02x" % rgba[:3]
            code = palette.get(ink, "")
            layer = materials[mask.getpixel((x, y))] if body else "base"
            if not source_layers and layer == "hair" and code not in "nbmsiw":
                layer = "base"
            if not source_layers and body and code in "RrfaH" and layer != "off":
                layer = "scarf"
            if sheets:
                sheets[layer].putpixel((origin[0]+x, origin[1]+y), rgba)
            idx = colors.setdefault((ink, layer, code), len(colors))
            line.append(chr(65 + idx))
        key = "".join(line).rstrip()
        lines.append(rows.setdefault(key, len(rows)))
    key = (tuple(lines), head, off)
    return frames.setdefault(key, len(frames))


def sheet(name, path, w, h, kind="body", crop=None):
    im = Image.open(path).convert("RGBA")
    seq = []
    sheets = {}
    body = kind in ("body", "portrait")
    tw, th = (64, 40) if crop else (w, h)
    size = (im.width // w * tw, im.height // h * th)
    if layers and body:
        sheets = {m: Image.new("RGBA", size) for m in materials}
    if source_layers and body:
        composite = Image.new("RGBA", size)
        ids = Image.new("L", size)
        for n, material in enumerate(materials):
            if name == "face" and material == "weapon":
                continue
            path = source_layers / f"{name}-{material}.png"
            layer = Image.open(path).convert("RGBA")
            alpha = layer.getchannel("A")
            if layer.size != size or any(alpha.histogram()[1:255]):
                raise ValueError(f"{path}: expected {size} with binary alpha")
            composite.alpha_composite(layer)
            ids.paste(n, (0, 0, *size), alpha)
    for y in range(0, im.height, h):
        for x in range(0, im.width, w):
            f = len(seq)
            u, v = x // w * tw, y // h * th
            if source_layers and body:
                box = u, v, u + tw, v + th
                tile, mask = composite.crop(box), ids.crop(box)
            else:
                tile = im.crop((x, y, x+w, y+h))
                mask = material_map(name, f) if body else None
                if crop:
                    tile = crop(tile, f)
            seq.append(bake(tile, kind, mask, sheets, (u, v)))
    for material, sheet_image in sheets.items():
        if sheet_image.getbbox():
            sheet_image.save(layers / f"{name}-{material}.png")
    clips[name] = seq


def skill(tile, f):
    # Remove the staging dash. The live actor travels to its actual target.
    stride = [0, 4, 12, 23, 34, 34, 34, 34, 34, 34, 34, 24, 12, 4, 0]
    x = [32, 66, 66, 90, 90, 90][z] - 21
    if z in (1, 2) and 32 <= f <= 46:
        x += stride[f - 32]
    jump = [0, 2, 4, 3][f-32] if z == 0 and 32 <= f <= 35 else 0
    return tile.crop((x, 40-jump, x+64, 80-jump))


def strike():
    # Use the approved Rust renderer's transparent v3 stroke, without its dummy or scenery.
    source = (hero / "main.rs").read_text()
    start = source.index("    a.bram(f);")
    end = source.index("        if style > 0", start)
    source = source[:start] + """    let mut out = [0u8; N * 4];
    {
        let q = f - 36;
""" + source[end:]
    start = source.index("        for i in 0..N {", start)
    end = source.index("    for (i, c) in a.pix", start)
    with tempfile.TemporaryDirectory() as tmp:
        rs = Path(tmp) / "stroke.rs"
        rs.write_text(source[:start] + "    }\n" + source[end:])
        exe = rs.with_suffix("")
        subprocess.run(["rustc", "--edition=2021", "-Awarnings", rs, "-o", exe], check=True)
        pixels = subprocess.check_output([exe, "3"])
    cells = Image.frombytes("RGBA", (64, 40 * 72), pixels)
    clips["attackFX"] = [bake(cells.crop((0,y,64,y+40)), "fx") for y in range(0,40*72,40)]


strike()
sheet("attack", hero / "sheet.png", 64, 40)
for z in range(6):
    sheet("skill"+str(z), hero / "skills" / f"0{z+1}-sheet.png", 180, 90, crop=skill)
for name in ("run", "block", "hit", "fall", "victory"):
    sheet(name, motion / (name+".png"), 64, 40)
    sheet(name+"FX", motion / (name+"-fx.png"), 128, 40, "fx",
          lambda tile, _: tile.crop((34, 0, 98, 40)))
sheet("trail", motion / "trail.png", 32, 32)
sheet("face", motion / "blink.png", 64, 64, "portrait")
for route in range(3):
    clips["road"+str(route)] = [bake(art["scene"](route, f).convert("RGBA"), "bg") for f in range(64)]
def compress(row):
    return re.sub(r"(.)\1{2,}", lambda m: str(len(m[0])) + m[1], row)


data = dict(rows=[compress(r) for r in rows], frames=list(frames), colors=list(colors), clips=clips)
(root / "afk_sh/bram-data.js").write_text(
    "// Generated by tools/bake-bram.py from approved-art/heroes/bram.\nwindow.BramData="
    + json.dumps(data, ensure_ascii=False, separators=(",", ":")) + "\n"
)
