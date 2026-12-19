"""Render the review in isolation. All Rust intermediates live in a temporary folder."""
from pathlib import Path
from tempfile import TemporaryDirectory
from subprocess import run
import os
os.chdir(Path(__file__).resolve().parent)
src=Path('../../approved-art/heroes/bram/main.rs').read_text()
# Keep the artist's face, costume, cloth, walk and anticipation. Change weapon keys only.
a=src.index('        let (sx, sy)')
b=src.index('        self.stamp(sx',a)
src=src[:a]+'''        let (sx,sy) = if SKILL==1 && (34..=42).contains(&f) {
            (25,14)
        } else if SKILL>=3 && (32..=45).contains(&f) {
            (21,17)
        } else { match f {
            24..=32 => (22,13+bend),
            33..=35 => (21,16),
            36..=42 => (19,16),
            _ => (20,16),
        }};
'''+src[b:]
src=src.replace('= match f {\n            24..=27 => (5,', '''= match f {
            32..=42 if SKILL==0 => (6,22,-6,7),
            32..=42 if SKILL==1 => (6,21,-8,-4),
            34 if SKILL==2 => (23,14,8,-10),
            35 if SKILL==2 => (26,21,10,7),
            36 if SKILL==2 => (28,22,10,4),
            37 if SKILL==2 => (26,16,10,-9),
            38 if SKILL==2 => (25,14,7,-10),
            39..=40 if SKILL==2 => (28,19,10,0),
            32..=45 if SKILL>=3 => (5,15,-2,-12),
            24..=27 => (5,''').replace('if (36..=38).contains(&f)', 'if SKILL==2 && (36..=38).contains(&f)')
src=src.replace('self.x = 5 + dx;', '''let (dx,lean,step,bend,dy) = if SKILL>=3 && (32..=45).contains(&f) {
            (0,0,1,0,0)
        } else if SKILL==0 && (32..=45).contains(&f) {
            (0,1,2,bend,if f<=35 {dy} else {0})
        } else {(dx,lean,step,bend,dy)};
        self.x = 5 + dx;''')
with TemporaryDirectory() as folder:
    tmp=Path(folder)
    for z in range(4):
        rs=tmp/'pose.rs'
        rs.write_text(f'const SKILL:i32={z};\n'+src)
        run(['rustc','--edition=2021',rs,'-o',tmp/'pose'],check=True)
        (tmp/f'{z}.rgba').write_bytes(run([tmp/'pose','-1'],capture_output=True,check=True).stdout)
    run(['ffmpeg','-loglevel','error','-i','../chibi-night/forest.png','-vf','scale=180:90:flags=area','-f','rawvideo','-pix_fmt','rgba',tmp/'forest.rgba'],check=True)
    with (tmp/'frames.rgba').open('wb') as out:
        run(['node','render.cjs',tmp],stdout=out,check=True)
    run(['ffmpeg','-loglevel','error','-y','-f','rawvideo','-pix_fmt','rgba','-s','180x90','-r','24','-i',tmp/'frames.rgba','-vf','scale=1440:720:flags=neighbor','-g','24','-pix_fmt','yuv420p','-crf','12','-movflags','+faststart','bram.mp4'],check=True)
