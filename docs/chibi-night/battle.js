const c=document.querySelector('canvas'),g=c.getContext('2d'),W=1440,H=720
let on=[true,true,true,true,true,true,true],t=0,last=0,paused=matchMedia('(prefers-reduced-motion: reduce)').matches
const load=src=>new Promise(resolve=>{let im=new Image();im.onload=()=>resolve(im);im.src=src})
const ready=Promise.all(sources.map(load)).then(([bg,party])=>{
 const mask=document.createElement('canvas')
 mask.width=party.width;mask.height=party.height
 const m=mask.getContext('2d');m.drawImage(party,0,0)
 const im=m.getImageData(0,0,mask.width,mask.height),d=im.data
 for(let i=0;i<d.length;i+=4){
  const dist=Math.hypot(d[i]-60,d[i+1]-94,d[i+2]-104)
  d[i+3]=255*Math.min(1,Math.max(0,(dist-15)/32))
 }
 m.putImageData(im,0,0)
 const grass=document.createElement('canvas');grass.width=360;grass.height=180
 const a=grass.getContext('2d')
 let seed=43
 function rnd(){seed=seed*16807%2147483647;return seed/2147483647}
 for(let layer=0;layer<2;layer++)for(let x=0;x<360;x++){
  let h=Math.round((30*Math.pow(Math.abs(x-180)/180,4)+4+3*Math.sin(x/12)+rnd()*6)*(layer?.68:1))
  a.fillStyle=layer?'#090e20':'#10293a'
  a.fillRect(x,180-h,1,h)
  let lean=rnd()*2-1
  for(let j=0;j<h*.45;j++){
   a.fillStyle=(!layer&&j>h*.31)?'#20515b':layer?'#090e20':'#10293a'
   a.fillRect(x+Math.round(lean*j),180-h-j,1,1)
  }
 }
 function glow(x,y,r,color){
  const grad=g.createRadialGradient(x,y,0,x,y,r);grad.addColorStop(0,color);grad.addColorStop(1,'transparent');g.fillStyle=grad;g.fillRect(x-r,y-r,r*2,r*2)
 }
 const {sin,cos,PI,max,min,round}=Math,cl=x=>min(1,max(0,x)),ease=x=>cl(x)**2*(3-2*cl(x))
 const ramp=(start,d)=>ease((t-start)/d),pulse=(a,b,c,d)=>ramp(a,b-a)-ramp(c,d-c)
 const length=10.5, hits=[[1.65,0,'ĐỠ ĐÒN','#ffbd62'],[2.55,12,'−120','#ff9550'],[3.72,22,'−220','#ffe282'],[5.28,7,'−70','#82efff'],[5.51,7,'−70','#82efff'],[5.74,10,'−100','#82efff'],[6.85,0,'ĐỠ ĐÒN','#ffbd62'],[8.42,42,'−420','#fff595']]
 function box(x,y,w,h,col){g.fillStyle=col;g.fillRect(round(x),round(y),round(w),round(h))}
 function line(points,col,w=4){
  g.beginPath();for(let [x,y] of points)g.lineTo(x,y)
  g.lineWidth=w;g.strokeStyle=col;g.stroke()
 }
 function label(txt,x,y,size,color='#fff1cb'){
  g.font='800 '+size+'px system-ui';g.textAlign='center';g.lineJoin='round';g.lineWidth=6;g.strokeStyle='#0b0c21';g.strokeText(txt,x,y);g.fillStyle=color;g.fillText(txt,x,y)
 }
 function shade(x,y,w){g.fillStyle='#070818a8';g.beginPath();g.ellipse(x,y,w,14,0,0,7);g.fill()}
 // Symmetric, stepped armor plates, painted from the center out.
 const ink='#100c20', violet='#513364',rim='#9876ae',red='#fa4060'
 function plate(x,y,rows,colors){
  rows.forEach(([w,h,k])=>{box(x-w,y,w*2,h,colors[k]);y+=h})
 }
 function fist(x,y,wind){
  g.save();g.translate(x,y);g.scale(6,6)
  plate(0,-10,[[5,1,0],[8,3,0],[10,10,0],[8,4,0],[5,1,0]],[ink])
  plate(0,-9,[[5,1,2],[7,2,1],[8,2,0],[9,2,0],[9,2,1],[7,5,0],[6,2,3]],['#372446',violet,rim,'#211931'])
  for(let j=-6;j<=6;j+=4){box(j-2,-1,3,7,ink);box(j-2,-1,3,4,violet);box(j-2,-1,3,1,rim)}
  box(-7,-5,14,1,red);box(-4,-5,5,1,'#ffa884');glow(0,-5,wind?20:7,'#ff164887')
  g.restore()
 }
 function warden(x,y,attack,charge,flash){
  shade(x,581,145)
  g.save();g.translate(x,y);g.scale(7,7)
  for(let s of [-1,1]){
   g.save();g.scale(s,1)
   for(let i=0;i<6;i++){
    let h=round(12+4*sin(t*4+i)+i*1.7)
    box(i*3,3,4,h,ink);box(i*3,3,3,h-3,'#351e46');box(i*3,3,1,h-5,violet)
   }
   for(let edge of [true,false])for(let i=15;i>=0;i--){
    let off=round(13+10*sin(i*.14)),w=round(6-i*.32)
    if(edge){box(off-w-1,-11-i,2*w+2,3,ink);continue}box(off-w,-10-i,2*w,2,'#9e5c69')
    box(off-w,-10-i,w,2,i>8?'#ffe2a0':'#e99569')
   }
   g.restore()
  }
  plate(0,-19,[[7,2,0],[12,3,0],[15,5,0],[17,10,0],[15,6,0],[10,4,0],[6,2,0]],[ink])
  plate(0,-17,[[7,2,2],[11,2,1],[13,3,1],[15,3,0],[16,4,0],[15,4,3],[13,6,3],[8,3,0],[5,2,3]],['#332348',violet,rim,'#201831'])
  for(let s of [-1,1]){
   g.save();g.scale(s,1)
   for(let j=0;j<5;j++){
    box(2+j*2,-4-j,3,9,ink);box(2+j*2,-2-j,2,3,red);box(2+j*2,-2-j,2,1,'#fff1ab')
    box(2+j*2,-7-j,3,1,rim);box(3+j*2,10-j,2,1,violet)
   }
   box(12,-13,1,6,'#c69cca');box(14,-10,1,4,rim)
   glow(6,-2,9,'#ff23497a')
   g.restore()
  }
  plate(0,-22,[[1,3,0],[2,3,1],[3,5,1],[2,3,0],[1,2,0]],['#df774c','#ffc972'])
  plate(0,-17,[[1,1,0],[2,3,0],[1,1,0]],[red])
  for(let i=-2;i<=2;i++)box(i*2,5,1,4-Math.abs(i),'#ebbfa8')
  glow(0,13,11,'#f62772aa');plate(0,10,[[1,2,0],[3,3,0],[2,2,0],[1,1,0]],[red]);box(-1,12,2,3,'#ffe897')
  g.restore()
  fist(x+141,y+65+12*sin(t*4),false)
  if(attack<=.05)fist(x-131-attack*142+charge*54,y+60+attack*34-charge*85,charge>.1)
  if(flash)glow(x-60,y,210,'rgba(255,190,129,'+flash+')')
 }
 // Move the shield, bow and staff independently around the gripping hand.
 const heroes=[ [185,530,.34,509,496],[572,590,.386,403,500],[349,586,.33,463,493] ]
 function hero(n,step,lift,angle){
  let [x,y,s,cut,hand]=heroes[n]
  x+=step;shade(x+7,y,74)
  g.save();g.translate(x,y-lift);g.scale(s,s);g.translate(-330,-661)
  const top=[293,405,215][n],end=[640,642,637][n]
  function part(l,u,w,h){g.drawImage(mask,n*661+l,u,w,h,l,u,w,h)}
  part(0,0,661,top);part(0,top,cut,end-top);part(0,end,661,661-end)
  g.translate(cut,hand);g.rotate(angle);g.translate(-cut,-hand)
  part(cut,top,661-cut,end-top)
  g.restore()
 }
 function arc(x,y,X,Y,amp,col){
  let path=[]
  for(let j=0;j<=18;j++){
   let p=j/18,k=sin(PI*p)*amp*sin(j*2.49+Math.floor(t*22)*51)
   path.push([x+(X-x)*p+(Y-y)*k/800,y+(Y-y)*p-(X-x)*k/800])
  }
  line(path,col,12);line(path,'#fffad9',4)
 }
 function burst(x,y,u,col,count=20){
  if(u<0||u>.64)return
  g.save();g.globalAlpha=cl(1-u/.64)
  glow(x,y,117,col)
  for(let j=0;j<count;j++){
   let r=(140+j*37%300)*u,dx=cos(j*14)*r,dy=sin(j*14)*r+260*u*u
   box(x+dx,y+dy,4+j%8,5+j%9,j%2?col:'#fff3ce')
  }
  g.restore()
 }
 function draw(){
  const punch=pulse(1.42,1.65,1.8,2.21)+pulse(6.6,6.85,6.98,7.36)
  const charge=pulse(.58,1.25,1.42,1.65)+pulse(6,6.45,6.6,6.85)
  const guard=pulse(1.1,1.48,1.9,2.17)+pulse(6.31,6.65,7.1,7.42)
  const bash=pulse(2.22,2.55,2.69,3.2)
  const cast=pulse(4.02,4.84,5.75,6.22)+pulse(7.33,8.07,8.41,8.93)
  const aim=pulse(2.94,3.32,3.45,3.88)+pulse(7.24,8,8.42,8.91)
  let flash=0,shake=0,hp=100,trail=100
  for(let [at,damage] of hits){
   let kick=pulse(at-.015,at,at+.05,at+.24)
   if(damage)flash+=kick
   shake+=kick*(damage===42?14:5)
   hp-=damage*ramp(at,.09);trail-=damage*ramp(at+.12,.4)
  }
  g.save()
  g.translate(round(sin(143*t)*shake),round(cos(135*t)*shake*.6))
  g.drawImage(bg,-16,-8,W+32,H+16)
  g.save();g.scale(1,.22)
  for(let j=0;j<9;j++)glow(1700-((j*251+t*22)%2000),1900+320*sin(j*7+t*.35),430,'#9bfff843')
  g.restore()
  box(-16,-8,1472,736,'rgba(8,3,34,'+(.4*pulse(7.35,8.1,8.45,9))+')')
  const bx=1110+flash*24-38*punch,by=365+13*sin(t*3)
  g.save();g.globalAlpha=1-ramp(8.5,.54)
  warden(bx,by,punch,charge,flash*.88)
  g.restore()
  if(charge)glow(bx-90,by-34,charge*144,'#ff245dce')
  if(punch>.05){line([[980,428],[980-154*punch,450]],'#ff305a99',32);fist(bx-131-punch*142+charge*54,by+60+punch*34-charge*85,false)}
  let win=pulse(9.09,9.36,9.38,9.7)
  hero(0,-15*aim,aim*14+win*25,-.25*aim)
  hero(2,0,cast*42+win*26,.22*cast)
  hero(1,guard*45+bash*285,36*sin(PI*bash)+win*16,-.18*guard-.25*bash)
  if(guard>.01){
   g.save();g.globalAlpha=guard
   let path=Array.from({length:25},(_,i)=>[650+105*sin(i*PI/24),462-137*cos(i*PI/24)])
   line(path,'#ff802d80',24);line(path,'#ffdf87',7);g.restore()
  }
  if(bash>.05)glow(652+285*bash,501,124*bash,'#ff8b2be0')
  if(aim)glow(258,453,100*aim,'#ffe360ce')
  if(cast)glow(428,425,132*cast,'#4ce8ffff')
  for(let [start,end] of [[3.37,3.72],[8.09,8.42]]){
   if(t<start||t>end+.08)continue
   let p=cl((t-start)/(end-start)),x=261+795*p,y=448-80*p-182*sin(p*PI)
   let tail=[];for(let j=0;j<=22;j++){let q=p*j/22;tail.push([261+795*q,448-80*q-182*sin(q*PI)+sin(j*2.45)*sin(j*PI/22)*12])}line(tail,"#ffac26",10);line(tail,"#fffbd7",4)
   glow(x,y,80,'#ffdc45');line([[x-30,y-12],[x,y],[x-30,y+12]],'#fff6bc',8)
  }
  for(let j=0;j<3;j++){
   let start=4.56+.23*j,u=(t-start)/.72
   if(u<0||u>1)continue
   let path=[]
   for(let i=0;i<15;i++){
    let p=max(0,u-i*.016)
    path.push([428+(588+j*69)*p,417- (230+45*j)*4*p*(1-p)-32*p])
   }
   line(path,'#139dff99',17);line(path,'#a2fbff',6)
   let [x,y]=path[0];glow(x,y,71,'#39deff')
   g.save();g.translate(x,y);g.rotate(Math.atan2(y-path[2][1],x-path[2][0]))
   for(let k=-5;k<=5;k++)box(-28+Math.abs(k)*6,3*k,62-Math.abs(k)*12,3,k<0?'#efffff':'#62eaff')
   g.restore()
  }
  for(let i=0;i<7;i++){
   let h=pulse(5.2+i*.08,5.35+i*.08,6.02,6.47)
   if(!h)continue
   g.save();g.translate(932+52*i,570);g.rotate((i-3)*.12)
   for(let v=0;v<21;v++){
    let w=round((21-v)*1.45)
    box(-w,-v*h*9,w,10*h,'#349ddb');box(0,-v*h*9,w,10*h,'#7fe6ff');box(-w,-v*h*9,4,10*h,'#dcffff')
   }
   g.restore()
  }
  if(t>8.37&&t<8.8){
   for(let i=-1;i<=1;i++)arc(1070+i*204,-20,1100,507,95,i?'#6cceff':'#ffbc47')
   glow(1100,394,340,'#fff3ae')
  }
  for(let [at,damage,txt,col] of hits){
   let u=t-at,x=damage?1045:746,y=damage?380:455
   burst(x,y,u,col)
   if(u>=0&&u<.76){
    g.save();g.globalAlpha=1-ease((u-.49)/.27)
    label(txt,x+(damage===7?round((at-5.4)*560):0),(damage?230:310)-88*u,damage===42?68:36,col);g.restore()
   }
  }
  if(t>8.43)burst(1113,394,(t-8.43)*.55,'#df85ff',85)
  g.imageSmoothingEnabled=false;g.drawImage(grass,0,0,W,H);g.imageSmoothingEnabled=true
  for(let i=0;i<35;i++){
   let x=(i*521+t*12+35*sin(i+t*.6))%W,y=230+(i*173)%458+16*cos(t+i)
   g.globalAlpha=.48+.43*sin(i*7+t*1.7);glow(x,y,15,'#ffbc45aa');box(x,y,4,4,'#ffe79a')
  }
  g.restore()
  label('HỘ VỆ VỰC ĐÊM',720,54,26)
  box(454,70,532,22,ink);box(458,74,524,14,'#40233a')
  box(458,74,5.24*trail,14,'#ffda94');box(458,74,5.24*hp,14,'#e64260');box(458,74,5.24*hp,4,'#ff8490')
  for(let j=1;j<4;j++)box(458+j*131,74,3,14,ink)
  const cue=[[.46,'Rừng trăng'],[2.1,'Bram  ·  Thủ thế'],[2.98,'Bram  ·  Khiên lửa'],[4.12,'Iris  ·  Tên sét'],[6.13,'Sora  ·  Mưa băng'],[7.3,'Bram  ·  Thủ thế'],[8.94,'Liên kích  ·  Thiên lôi'],[11,'✦   CHIẾN THẮNG   ✦']].find(([end])=>t<end)[1]
  label(cue,720,675,30)
  if(t>=8.94){glow(1090,404,116,'#ffd26388');label('+ 120 vàng',1090,401,34,'#ffda65')}
  box(0,716,W*t/length,4,'#80ded4')
 }
 const [play,restart,speed]=document.querySelectorAll('button')
 const slider=document.querySelector('input')
 let rate=1
 function seek(v){t=v;slider.value=t;draw()}
 function status(){play.textContent=paused?'Phát':'Tạm dừng'}
 play.onclick=()=>{paused=!paused;status()}
 restart.onclick=()=>{paused=false;status();seek(0)}
 speed.onclick=()=>{rate=rate===1?.5:rate===.5?1.5:1;speed.textContent=rate+'×'}
 slider.oninput=()=>{paused=true;status();seek(+slider.value)}
 function frame(now){if(!paused)seek((t+min(80,now-last)*rate/1000)%length);last=now;requestAnimationFrame(frame)}
 window.seek=seek;status();seek(0)
 if(location.search!=='?render')requestAnimationFrame(frame)
})
