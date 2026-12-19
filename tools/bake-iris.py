"""Compile Iris layers and local FX from the approved R7 motion sources."""
import json, math, os, re, sys
from pathlib import Path
from PIL import Image, ImageDraw

root = Path(__file__).resolve().parents[1]
work = root/'records/iris/live-r8'
os.chdir(work)
sys.path[:0] = [str(root), str(work/'src'), str(work.parent/'chibi-r7/src')]
import combat as f
from fatal import fatal
from portrait import portrait

colors, rows, frames, clips = {}, {}, {}, {}
slots = dict(tail='hair', arm='armor', legs='armor', glove='armor', near='armor',
             cloth='scarf', **{'arm-front':'armor'})
def add(name, layers, anchor=None):
    image = next(iter(layers.values()))
    w,h = image.size
    lines = [[' ']*w for _ in range(h)]
    for key, layer in layers.items():
        if not layer.getbbox(): continue
        slot = slots.get(key,key)
        l,t,r,b = layer.getbbox()
        for y in range(t,b):
            for x in range(l,r):
                *rgb,a = layer.getpixel((x,y))
                if not a: continue
                ink = '#'+bytes(rgb).hex()+('' if a==255 else f'{a:02x}')
                fixed = max(rgb)<63 or (key in ('arm','arm-front','near') and rgb[0]>rgb[2]+30)
                code = (ink, '' if fixed else slot, 'b' if sum(rgb)<425 else 'h')
                lines[y][x] = chr(65+colors.setdefault(code,len(colors)))
    ids=[]
    for line in lines:
        s = re.sub(r'(.)\1{2,}',lambda m:str(len(m[0]))+m[1],''.join(line).rstrip())
        ids.append(rows.setdefault(s,len(rows)))
    key = (w,tuple(ids),tuple(anchor or []))
    clips.setdefault(name,[]).append(frames.setdefault(key,len(frames)))

for t in range(64):
    face=portrait(t)
    add('face',face,[25,12-round(.72*math.sin(math.pi*t/32))])
    if t==0:
        for k,v in face.items(): v.save('layers/'+k+'.png')
    run,m=f.body('run',t%16)
    runner={k:v.crop((1,1,51,38)).resize((32,32),0) for k,v in run.items()}
    add('trail',runner,[round((m['head'][0]-1)*.64),round((m['head'][1]-1)*.86)])
for name in ('idle','hit','victory','death','block','run'):
    for t in range(dict(hit=36,block=36,run=16).get(name,48)):
        L,m=f.body(name,t)
        add(name,L,m['head'])
release=[28,26,30,23,28,31,27]
for i,r in enumerate(release):
    for t in range(52):
        L,m=f.action(i,t,'')
        for e in range(4):
            if e: f.quiver.nock(L,m,e-1,t)
            add(f'shot{i}{e}',L,m['head'])
    for d in range(-18,26):
        z=Image.new('RGBA',(180,110))
        if i:
            f.power.signature(z,i,97,61,d,0)
            if i in (3,5,6) and 0<=d<12:f.power.shock(z,i,97,61,d,0)
            if i in (1,2) and 0<=d<10:f.power.kinetic(z,i,97,61,d,0)
            if i==4:f.fx.mark(z,97,61,d)
            if i!=5:f.fx.impact(z,i,97,61,d,0)
            elif d>=-5:fatal(Image.new('RGBA',z.size),z,d+36,5,False)
        elif 0<=d<9:f.burst(z,97,61,d,1,'q')
        add(f'impact{i}',{'fx':z.crop((57,5,137,85))})
        z=Image.new('RGBA',(180,110))
        if i:
            f.power.release_fx(z,i,d+36-r,5)
            if i!=5:f.fx.charge(z,i,d+36,r)
            elif d<-5:fatal(Image.new('RGBA',z.size),z,d+36,5,False)
        add(f'charge{i}',{'fx':z.crop((26,12,90,76))})
for e in range(3):
    for d in range(78):
        z=Image.new('RGBA',(36,48))
        if e==0:f.elements.flame(z,18,37,d,8+max(0,8-d*2))
        if e==1 and d<64:f.elements.frost(z,18,28,d,False)
        if e==2 and d<60:f.elements.charged(z,18,28,d,10,False,True,False)
        add(f'aura{e+1}',{'fx':z})
    for n in range(-12,13):
        z=Image.new('RGBA',(40,40))
        f.quiver.arrow(z,e,(20,20),n*math.pi/24,16,n)
        add(f'arrow{e+1}',{'fx':z})
data=dict(colors=list(colors),rows=list(rows),frames=list(frames),clips=clips,release=release,
          tips=[[x-37,y-71] for x,y in map(f.launch,range(7))])
print(len(colors),len(rows),len(frames))
(root/'afk_sh/iris-data.js').write_text('window.IrisData='+json.dumps(data,ensure_ascii=False,separators=(',',':'))+'\n')
