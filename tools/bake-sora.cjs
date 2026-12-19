// Original indexed pixel drawings. Run node tools/bake-sora.cjs from the repo.
// No image inputs. The only rasterizer here writes integer pixels to an empty grid.
const {execFileSync} = require('node:child_process')
const {join} = require('node:path')
const W = 192, H = 144, width = W*4
const rgba = Buffer.alloc(width*H*9*4)
const palette = {}
for (const [keys,hex] of [
  ['012345678','13112c 201c3e 302e56 404577 606399 8199ca b5dcee d8f3ff ffffef'],
  ['abcdefg','2a183e 412057 632579 88309a b949bd e48cde ffceec'],
  ['ijklmno','32172e 5d2c38 925039 c17a40 f5b955 ffdf92 fff4cb'],
  ['pqrstuv','1e2346 253866 1f5380 3288ae 59c7de 97f4f7 e8ffff'],
  ['wxy','862437 c03b39 ef6746'],
  ['ABCDE','803449 d26550 ff9766 ffca90 ffebbb'],
]) hex.split(' ').forEach((h,i)=>palette[keys[i]]=parseInt(h,16))

let frame = 0
const R = Math.round
function dot(x,y,key) {
  x=R(x); y=R(y)
  if (key==='.') return
  if (x<1||x>=W-1||y<1||y>=H-1||palette[key]===undefined) throw Error([frame,x,y,key])
  const pos=((y+(frame>>2)*H)*width+x+(frame%4)*W)*4
  rgba.writeUInt32BE(palette[key]*256+255,pos)
}
function stroke(key,x,y,...points) {
  for(let i=0;i<points.length;i+=2){
    const u=points[i],v=points[i+1],d=Math.max(1,Math.abs(u-x),Math.abs(v-y))
    for(let j=0;j<=d;j++) dot(x+(u-x)*j/d,y+(v-y)*j/d,key)
    x=u; y=v
  }
}
function stamp(x,y,...rows) {
  rows.forEach((row,j)=>[...row].forEach((key,i)=>dot(x+i,y+j,key)))
}
// Each row of control points defines a cross-section of a shaded ribbon.
// The first and last swatch are edges. Bends are drawn along the local normal.
function band(ramp,...points) {
  for(let n=1;n<points.length;n++) {
    const [x,y,r]=points[n-1], [u,v,s]=points[n]
    const len=Math.hypot(u-x,v-y)||1
    const samples=Math.ceil(2*len)
    for(let j=0;j<=samples;j++) {
      const t=j/samples, radius=r+(s-r)*t
      for(let k=-radius;k<=radius+0.01;k+=0.25) {
        const a=(k/radius+1)*0.5
        dot(x+t*(u-x)+k*(v-y)/len,y+t*(v-y)-k*(u-x)/len,
          ramp[Math.min(ramp.length-1,Math.floor(a*ramp.length))])
      }
    }
  }
}
// Each key specifies pelvis, sternum, rise, elbow, two fingertips,
// book centre, book opening and the hand below the floating book.
const cast=[
 [93,92,1,108,65,122,56,63,51,12,67,69],
 [93,92,3,110,65,122,50,60,46,14,65,67],
 [93,92,0,111,56,121,38,58,39,16,63,62],
 [94,92,-2,112,48,119,28,56,35,16,60,58],
 [95,92,-3,111,41,113,21,55,33,16,59,56],
 [95,93,-3,112,39,115,19,54,32,16,59,55],
 [96,96,-2,116,43,126,28,54,34,16,60,57],
 [96,99,-1,120,50,139,48,55,37,16,62,60],
 [96,100,1,119,57,135,69,56,41,15,63,63],
 [96,99,1,117,59,130,74,58,45,13,64,66],
 [95,97,0,115,60,126,72,59,49,10,65,68],
 [94,95,0,113,62,124,69,60,54,6,66,70],
 [93,94,2,112,64,124,65,62,57,2,67,71],
 [93,93,3,111,66,123,62,63,57,2,68,72],
 [93,92,1,110,66,123,60,64,55,6,68,71],
 [93,92,0,110,65,123,58,64,53,10,68,70],
]
function pose(i){
  if(i<16){
    const a=i*Math.PI/8
    return [93,92,-R(1-Math.cos(a)),110,64-R(2*Math.sin(a)),123+R(2*Math.sin(a)),
      56+R(3*Math.cos(a)),64+R(Math.sin(a)),51+R(2*Math.cos(a-.6)),11,68,69+R(Math.cos(a))]
  }
  if(i<32) return cast[i-16]
  return [[90,84,3,104,58,115,49,57,47,8,62,65],
          [91,88,4,108,63,117,56,59,49,9,65,68],
          [92,92,3,108,68,118,65,61,54,12,66,71],
          [94,97,0,117,53,134,50,59,45,14,64,63]][i-32]
}
function leg(x,y,k,ky,f,fy,near) {
  const m=R((x+k)/2), n=R((y+ky)/2)
  band(near?'123334322110':'01122322110',[x,y,6],[m,n,6],[k,ky,4])
  stroke('2',m-2,n,k+2,ky-3)
  stroke('4',m-3,n-2,m-1,n+1)
  // Knee creases and leather seams follow the joints in every pose.
  stamp(m-4,n-3,'.34.2..1.','43.32.11.','2..212.1.','.12.1.2..','...1.3...','....32.1.')
  stamp(k-4,ky-7,'..4.32..','.53.2.1.','42..1..2','..21.34.')
  const a=R((k+f)/2),b=R((ky+fy-6)/2)
  band(near?'1232iij101':'0121ij101',[k,ky,4],[a,b,4],[f,fy-6,2])
  stamp(k-4,ky-3,'...34..1.','.43532..1','342221110','1ijkjjii1','.lkji..2.','..i..22..')
  stamp(a-3,b-1,'42..i..','2..ij.1','.1jk.1.','..i.12.')
  stamp(a-3,b-5,'..4.i..','43..ij.','3..ij.2','..ji.21')
  stamp(f-3,fy-15,'2..j.1.','42i.2..','..ji1..','.31.1..','3..j...')
  const flying=frame>=18 && frame<=28
  stamp(f-3,fy-10,'42..i..','..ijj2.','.2ki11.','3..11..')
  if(flying){
    // Heel folds back and the toe follows through below it.
    stamp(f-3,fy-7,'..3ij1.','.42ji2.','132213.','121i14.','11ijj25','01iijk3','.0iijj4','..01ijk','...01ij','....011')
    if(near) stamp(f+2,fy-2,'45.','2kl','1ij','.11')
    return
  }
  stamp(f-4,fy-8,'.4321ii.','.2iijki.','.3jki11.','.221..2.','13211243..','1221i1256..','12iiijjklj1.','1111111ii110','0000..000000')
  stamp(f-3,fy-8,'..ij1.','.2kj1.','3ij11.','.42..2')
  if(near) stamp(f-3,fy-6,'64..i..','2..j...','..i.1..')
}
// The shoulder stays pinned. The free edge, low fold and return are
// separate drawn landmarks, including the delayed lift on the descent.
const drape=[
 [53,108,63,121,78,116],[51,105,62,120,77,117],
 [50,107,61,119,76,118],[51,111,63,121,77,118],
 [50,112,64,122,78,117],[46,109,62,121,78,115],
 [40,103,58,118,77,114],[35,92,52,112,75,111],
 [32,82,48,104,72,108],[33,77,48,96,71,105],
 [35,76,51,93,72,102],[38,80,54,97,74,105],
 [42,90,56,106,74,110],[46,101,58,114,75,115],
 [49,109,60,119,77,116],[52,110,63,121,78,116]
]
// Hand-keyed facets across the lining, from the shadow of the seam
// down to the return. Rows remain attached to the weave as it opens.
const silk=[
  'pqqrqqpp11011ppppqqqpp111011',
  'qrsrqqp11011ppqqrrqpp1111101',
  'rssrqp11101ppqrrrqqpp11pp111',
  'rsrqqp1101ppqrrsrqqp11pqp110',
  'srqqpp101ppqrrsrqqpp1pqqp110',
  'rqqpp101ppqrrsrqqppppqrqp111',
  'rqp1101ppqrrsrqqppppqrrqp111',
  'qqp11pppqqrsrqqpp1pqrrqp1110',
  'qpp11ppqqrrqqp11ppqrrqp11101',
  'pqpp1pqqrrqqpp1ppqrrqp1110pp',
  'pqqppqrrrqqp11ppqrrqp1110ppq',
  'pqrqqrsrqqpp1ppqrrqp1110ppqq',
  'pqrrsrqqpp11ppqrqqp1111ppqqp',
  '1pqrqqpp11ppqqrrqp111ppqqpp1',
  '11pqqpp11ppqqrqqp111ppqqpp11',
  '111pp111ppqrrqqp111ppqqpp111',
]
function cloak(h,x,y,t,a){
  const {sin,cos,PI}=Math
  const phase=t<0?a:t*.42
  const [lx,ly,mx,my,rx,ry]=drape[t] || [53+R(3*sin(a)),109+R(3*cos(a)),63+R(3*sin(a-.7)),120+R(2*cos(a-.9)),75,116+R(2*cos(a-1.6))]
  const gust=t<0?0:[0,2,6,10,14,19,22,23,20,17,12,8,3,0,-2,-1][t]
  function cloth(u,v){
    const r=1-v, q=1-u
    const fold=sin(PI*u)
    const hemX=q*q*lx+2*u*q*mx+u*u*rx
    const hemY=q*q*ly+2*u*q*(my+6)+u*u*ry+2*sin(8*u-phase)
    const wave=sin(phase-5*v-2*u)
    return [r**3*(x-15+u*22)+3*r*r*v*(x-24-2*sin(phase)+u*30)+
      3*r*v*v*(h-27-gust+u*(28+gust*.55))+v**3*hemX+v*v*(3*wave-5*q**3*sin(v*PI))+8*v**14*q**4,
      r**3*(y+u*4)+3*r*r*v*(y+20-gust*.55+u*4)+
      3*r*v*v*(92-gust*(1.4-u)+u*3)+v**3*hemY+v*v*fold*wave*3]
  }
  // A single outer shell turns up over its embroidered teal lining.
  for(let i=0;i<=210;i++){
    const v=i/210
    for(let j=0;j<=112;j++){
      const u=j/112
      const [px,py]=cloth(u,v)
      const fold=u+sin(PI*u)*(.1*sin(phase-4*v)+.1*cos(v*6+u*3))
      const seam=.71+.12*sin(3.7*u+1.1)+.055*cos(phase-u*5)
      const velvet='3433222211100011223322111100122110'
      const row=silk[R(15*Math.max(0,(v-seam)/(1-seam)))]
      let c=v>seam ? row[R((row.length-1)*(.6*u+.4*fold))] : velvet[R(fold*(velvet.length-1))]
      if(v>.98)c=u<.17?'r':u<.35?'q':u<.59?'p':'1'
      else if(Math.abs(v-seam)<.009)c=u<.27?'l':u<.48?'k':'2'
      else if(u<.04 && v<.72)c=v>.42&&v<.51?'6':'4'
      if(v<seam-.04 && v>.35 && Math.abs(fold-.55+.2*(v-.5))<.024)c='3'
      dot(px,py,c)
    }
  }
  // Embroidered breaks are pinned to the local folds, never to screen space.
  for(const [u,v,rows] of [
    [.10,.43,['53.2','42..','..1.','3...']],
    [.21,.58,['...3.','..32.','.21.1','31..2','1.12.']],
    [.08,.67,['..4.','43..','2.1.','..2.']],
    [.43,.51,['..32.','.32.1','21.1.','..1.2']],
    [.33,.73,['...2','..31','.32.','2..1']],
    [.64,.80,['..r.','.sq.','rq.p']],
    [.47,.90,['r.q.','..pr','.qr.']],
    [.32,.94,['.q.r','..rq','.rp.']],
    [.73,.77,['.3..','3..q','..qp']],
  ]){
    const [cx,cy]=cloth(u,v).map(R)
    stamp(cx-1,cy-1,...rows)
  }
  const [lipX,lipY]=cloth(.14,.79).map(R)
  stamp(lipX-1,lipY-2,'..2..3.','.31.2..','kj..1..','.mlj..q','..iqrs.')
  const [ridgeX,ridgeY]=cloth(.12,.52).map(R)
  stamp(ridgeX-1,ridgeY-2,'..41.','.42..','5..1.','32..2','..12.')
  const path=[[.21,.88],[.39,.93],[.58,.85],[.74,.9]].map(([u,v])=>cloth(u,v).map(R))
  // Part of the stitching disappears into the deeper fold.
  stroke('r',...path.flat())
  const [ax,ay]=path[0], [bx,by]=path[1]
  stroke('s',ax,ay,R((ax+bx)/2),R((ay+by)/2))
  for(const [px,py] of path) dot(px,py,'n')
  const [cx,cy]=path[2]
  stamp(cx-2,cy-2,'..s..','..t..','stvus','..t..','..s..')
}
function face(x,y){
  // Short silver locks, reflected blue along the temple and a warm profile.
  stamp(x-11,y-12,
    '.............6.........',
    '..........578..........',
    '.......678886654.......',
    '....68788676787565.....',
    '...75678655668774365...',
    '..6764587746455665.....',
    '.765534567653234556....',
    '5654254354634321234....',
    '.454322423342AAAB2.....',
    '..32521AB32AABCCCi.....',
    '.4331BCDB32BB111CB.....',
    '53.22BCCA2BCD6s1DC.....',
    '..3212AB2ABCCDEDCDE....',
    '.32..3kAABBCDDEDDC.....',
    '....1lm.iABCCDDABD.....',
    '.....s..iAABCDCCDD.....',
    '....qut.iAABBCDDD......',
    '.....r..BAiiABBC.......',
    '.....b.....iiAAA.......',
    '.....c.................')
  if(frame===32 || frame===17 || frame===9)
    stamp(x+1,y-2,'BBCCCB','C211BC')
  dot(x-6,y+4,'7')
}
function tunic(h,x,y,b){
  band('11234456677665532101',[x,y,13],[x+1,y+7,12],[h,b,9])
  band('0pqrstrq1',[x-4,y-2,2],[x+6,y+13,2])
  band('1qrsturq1',[x+10,y+1,3],[x+5,y+10,3],[h-5,b,3])
  band('012332221101',[x-10,y-1,6],[x-7,y+12,6],[h-8,b+2,4])
  stamp(x-11,y-8,'122333iii.','2343221kl.','1232221ij.','.122211ij.','..122211j.','...12321i.','....12221.','.....1222.')
  stroke('k',x-5,y+4,x+1,y+15,x+8,y+11)
  stamp(x-2,y+12,'..kmk..','.krsqj.','qsuvtrp','qrtssrp','.pqrqp.','..kmj..','...l...','...k...')
  band('012332qpp101',[h,b,10],[h,b+8,12],[h-5,b+16,10])
  stroke('r',h-8,b+4,h-12,b+16,h-14,b+19)
  stroke('4',h+8,b+6,h+6,b+13)
  band('ijwxywjii',[h-9,b,4],[h+2,b-1,5],[h+10,b-3,4])
  stroke('k',h-8,b+3,h+4,b+2,h+9,b)
  stroke('r',h-9,b,h+6,b-1)
  stamp(h+3,b-4,'..kl...','prqqrs.','rqstkqr','qrrlqr.','.pjmi..','..ijw..')
  stamp(h-9,b-4,'..ki..21..','.ljwi..j..','jiw..wx.i.','.ixywj...j','..iwj.qrr.','.rq..j..i.','j..iw..x..','..jki.ij..')
  stamp(h-8,b+6,'..3..q..','.43.q..1','32..p.1.','..2.11..','.r..12..')
  stamp(h+3,b+5,'2..3..','.21.43','..13..','2.3..1')
  stamp(h+4,b+1,'kwji','jxi.','iwj.')

}
function book(x,y,w,t,flip){
  if(w<4){
    stamp(x-4,y-6,'..klkkkkj','.k766665i','ikjwwwwji','ikwwwwwwi','ikwxwmwwi','ikwwmnmwi','ikwwwmwwi','ikwwwwwwi','ikjwwwjji','ijjkkkjji','..111111.')
    return
  }
  for(const sign of [-1,1]){
    for(let j=0;j<=w;j++){
      const r=j/w, dx=x+j*sign
      const top=y-R(6*r+1.8*Math.sin(r*Math.PI)), height=R(10-r*2)
      const cols=sign<0?'kjwxwwijji':'kjwxyxwwji'
      for(let k=0;k<=height;k++) dot(dx,top+k,cols[Math.min(k,9)])
      stroke('7',dx,top-2,dx,top)
      dot(dx,top-2,t>=0&&t<10?'v':'8')
      if(j%4===2)dot(dx,top-1,'5')
      dot(dx,top+1,'l')
    }
    if(w>8){
      const edge=x+sign*w
      stamp(edge-(sign>0?3:0),y-9,'..67','7886','65.4','k.lj','mi.j','j.wi','.x.i')
      dot(edge,y-2,'l')
      stroke('j',x+2*sign,y+3,x+5*sign,y+1)
    }
    if(w>8) stamp(x+sign*R(w*.6)-2,y-2,'..l..','.jmj.','lmoml','..k..')
  }
  stroke('i',x,y+1,x,y+10)
  stroke('k',x-1,y+2,x-1,y+9)
  if(flip>=0){
    const turn=flip*Math.PI/5
    for(let j=0;j<w;j++){
      const u=j/w, dx=x+R(j*Math.cos(turn)),dy=y-2-R(u*(7+7*Math.sin(turn)))
      stroke('6',x,y-1,dx,dy)
      stroke('8',x,y-3,dx,dy-2)
    }
  }
  if(t>=0&&t<=9){
    for(let k=0;k<3;k++){
      const v=(t*3+7*k)%21
      const dx=x+R(8*Math.sin(v*.24+k*2)), dy=y-12-v
      if(dy>3)stamp(dx-1,dy-2,...['.u.','t.t','.s.','..s'].slice(0,3+k%2))
    }
  }
}
for(frame=0;frame<36;frame++){
  const [h,x,d,ex,ey,px,py,bx,by,w,hx,hy]=pose(frame)
  const y=48+d,b=75+R(Math.max(d,0)*.4), t=frame>=16&&frame<32?frame-16:-1
  const a=frame*Math.PI/8
  const lift=t<0?0:[0,0,.2,.5,.8,1,1,1,1,.95,.82,.55,.25,0,0,0][t]
  const drift=t<0?0:[0,0,1,2,3,4,4,5,5,4,3,2,1,0,0,0][t]
  cloak(h,x,y,t,a)
  leg(h-5,b+6,86-R(drift*.4),103,83-2*drift,131-R(lift*4)-(lift>0?1:0),false)
  leg(h+5,b+6,104+R(drift*.6),104-R(lift*3),104-drift,131-R(lift*10),true)
  const up=t>=2&&t<=7
  band('01233221101',[x+8,y+(up?-2:1),6],[ex,ey,4])
  band('1234554321',[ex,ey,4],[px-3,py+2,2])
  if(up && t<7){
    stroke('4',x+11,y-3,ex+2,ey)
    stamp(px-5,py-6,'...D.D','...D.D','...C.C','...CDC','..BCDC','.BCDCA','..BCB.','..jk..','.ki...')
  }else if(t===7){
    stamp(px-4,py-2,'..BCDDDD','jBCD....','iACCDDD.','..AB....')
  }else if(t>=8&&t<=11){
    stamp(px-4,py-2,'jBCDD.','iABCCC','...B.C','...C.D','...D.D')
  }else stamp(px-4,py-3,'.........D','..C....DE.','..BDCCDE..','.CDEEDDCA.','jCCBBBA...','ijAA......')
  tunic(h,x,y,b)
  band('1233322211101',[x-10,y+2,7],[x-13,y+12,6],[x-12,y+20,5])
  stamp(x-16,y-2,'..456543..','.56543332.','43..322211','2..232111.','1.32211...','..21..3...')
  stamp(x-16,y-3,'...6765..','..763.35.','.653.52..','43.54.32.','2.42.1.1.','.31.2..j.')
  stamp(x-16,y+5,'23.1..','4..21.','.31..2','..1.3.','3.12..','21...i')
  stamp(x+4,y+4,'..r.65','..q45.','.3s..q','.s..q.','t..q..')
  stamp(x-7,y+9,'34.1..','2.1.2.','..12..','.2.i.k','1..k..')
  stamp(ex-3,ey-2,'..3..1.','.43.22.','32..1..','.1.3..2','..4.2..')
  const elbowX=x-12-R(5*lift)
  band('1233221110',[x-10,y+5,5],[elbowX,y+20,4])
  band('1234554321',[elbowX,y+20,4],[hx+4,hy+2,3])
  stamp(elbowX-4,y+16,'..43..2','53..1..','2.13..2','.34..1.','...2...')
  stamp(hx+2,hy-1,'..l..','.kj..','ji..2','i..34')
  stamp(hx-7,hy-3,'D..D.......','.EC.C...D..','..DEDCCDl..','...DEDCBjk.','....CCBik..','......ji...')
  const nx=x+1
  band('1iABBBAi1',[nx,y-10,4],[x+2,y,4])
  stamp(x-4,y-5,'112ij..AABAi','1221k.3456ij','1232ik3453kl','.1122ik53jl.','..1123ikjl..','...1123ij...','....1221....')
  face(nx,y-12)
  if(lift>.4)stamp(nx-14,y-22,'.....5677','..567765','...4456.','..34....')
  book(bx-6,by,w,t,t>=0&&t<6?t:frame>=5&&frame<=10?frame-5:-1)
}
// Compare both boots on the breathing poses, excluding the moving train.
for(let col=1;col<16;col++){
  for(let y=110;y<H;y++){
    const start=(y*width+82)*4, offset=(col%4*W+(col>>2)*H*width)*4
    if(!rgba.subarray(start,start+42*4).equals(rgba.subarray(start+offset,start+offset+42*4)))
      throw Error('Unintended boot movement in idle frame '+col+' at row '+y)
  }
}
execFileSync('ffmpeg',['-loglevel','error','-y','-f','rawvideo','-pixel_format','rgba',
  '-video_size',width+'x'+(9*H),'-i','pipe:0','-frames:v','1',
  join(__dirname,'../afk_sh/data/cast-sora.png')],{input:rgba})

