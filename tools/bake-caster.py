"""Pack approved gallery masks and target-relative effects for the shared renderer."""
import base64
import io
import json
import os
import re
import sys
from pathlib import Path

from PIL import Image, ImageDraw

root = Path(__file__).resolve().parents[1]
hero = sys.argv[1]
folder = root / 'approved-art/heroes' / hero
os.chdir(folder)
sys.path.insert(0, str(folder / 'src'))
data = json.JSONDecoder().raw_decode(Path('index.html').read_text().split('const data=')[1])[0]
colors, rows, frames, clips, tips = {}, {}, {}, {}, {}


def add(key, image, mask=False):
    w, h = image.size
    lines = []
    pixels = image.load()
    for y in range(h):
        line = []
        for x in range(w):
            r, g, b, alpha = pixels[x, y]
            if not alpha:
                line.append(' ')
                continue
            if mask:
                code = chr(r)
                ink = bytes(data['colors'][code]).hex()
                change = hero != 'sora' or code not in 'cCTW' or g or (code in 'CT' and y > 40)
                inks = tuple('#' + (m.get(code, ink) if change else ink) for m in data['maps'])
            else:
                inks = ('#' + bytes((r,g,b)).hex() + ('' if alpha == 255 else f'{alpha:02x}'),)
            line.append(chr(65 + colors.setdefault(inks, len(colors))))
        s = re.sub(r'(.)\1{2,}', lambda m: str(len(m[0])) + m[1], ''.join(line).rstrip())
        lines.append(rows.setdefault(s, len(rows)))
    frame = (w, tuple(lines))
    clips.setdefault(key, []).append(frames.setdefault(frame, len(frames)))


for rig, code in data['code'].items():
    if rig.startswith('p') and rig != 'portrait':
        continue
    anim = next(a for a in data['animations'] if a['rig'] == rig)
    sheet = Image.open(io.BytesIO(base64.b64decode(code))).convert('RGBA')
    w,h = anim['cell']
    for t in range(anim['frameCount']):
        x,y = t%8*w,t//8*h
        add('face' if rig == 'portrait' else rig, sheet.crop((x,y,x+w,y+h)), True)
    if rig.startswith('a') or rig == 'attack':
        tips[rig] = [a['weapon' if hero == 'sora' else 'book' if rig in ('a0','a3') else 'gem'] for a in anim['anchors']]


def sora_fx():
    import power as fx
    # Keep the launch and target on separate tiles so the arena can move either.
    for element in range(1,4):
        p = fx.colors[element]
        for t in range(-16,13):
            charge = Image.new('RGBA',(40,40))
            if t < -6:
                fx.power(ImageDraw.Draw(charge),0,(20,20),[(202,53)],t,p,True)
            add(f'charge{element}',charge)
            # Isolate the shared vortex from the per-enemy rings and fragments.
            if -15 <= t <= 8:
                well = Image.new('RGBA',(260,100))
                fx.power(ImageDraw.Draw(well),5,(60,31),[(202,59)],t,p,True)
                add(f'well{element}',well.crop((150,33,254,97)))
            for i in range(6):
                layer = Image.new('RGBA',(260,96))
                # The chain itself is drawn between live targets, never from a baked origin.
                fx.power(ImageDraw.Draw(layer),i,(202,53) if i == 3 else (60,31),[(202,53)],t,p,True)
                if i == 5:
                    # Keep the gallery's fixed vortex centre outside the target tile.
                    layer = Image.new('RGBA',(260,96))
                    fx.power(ImageDraw.Draw(layer),i,(60,31),[(60,53)],t,p,True)
                    if t < 0:
                        layer = Image.new('RGBA',(260,96))
                    layer = layer.crop((8,0,112,92))
                else:
                    layer = layer.crop((150,0,254,92))
                add(f'impact{i}{element}',layer)
            ball = Image.new('RGBA',(40,40))
            if -12 <= t < 0:
                q = 1+t/12
                fx.comet(ImageDraw.Draw(ball),20,20,1.7*q*q,.55*q*q,round(5+5*q),p,False)
            add(f'ball{element}',ball)
    for t in range(12):
        im = Image.new('RGBA',(40,40))
        fx.spark(ImageDraw.Draw(im),20,20,t,fx.ice)
        add('spark',im)


def elin_fx():
    import battle as fx
    for i,v in enumerate([1,2,4,3,5,4]):
        for t in range(-24,72 if i in (2,5) else 36):
            if t >= 0:
                im = Image.new('RGBA',(56,88))
                fx.boon(ImageDraw.Draw(im),28,55,t,i,v)
                add(f'boon{i}',im)
            if t < 9:
                for z in (range(4) if i in (1,4) else [0]):
                    im = Image.new('RGBA',(48,48))
                    p = fx.pals[z] if i in (1,4) else [fx.sea,None,fx.gold,fx.gold,None,fx.ice][i]
                    fx.charge(ImageDraw.Draw(im),24,24,t,p,v)
                    add(f'charge{i}{z}',im)
            if i in (1,4) and -10 <= t < 18:
                for z,p in enumerate(fx.pals):
                    im = Image.new('RGBA',(80,88))
                    fx.strike(ImageDraw.Draw(im),40,55,t,p,z,i,1,5)
                    add(f'impact{i}{z}',im)
    for t in range(17):
        im = Image.new('RGBA',(40,40))
        fx.spark(ImageDraw.Draw(im),20,20,t,fx.gold,1)
        add('spark',im)


if hero == 'sora':
    sora_fx()
else:
    elin_fx()
out = dict(colors=list(colors), rows=list(rows), frames=list(frames), clips=clips, tips=tips)
(root / f'afk_sh/{hero}-data.js').write_text('window.' + hero.title() + 'Data=' +
    json.dumps(out, ensure_ascii=False, separators=(',', ':')) + '\n')
