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
 function draw(){
  g.fillStyle='#3c5e68';g.fillRect(0,0,W,H)
  if(on[0])g.drawImage(bg,0,0,W,H)
  if(on[1]){
   g.save();g.scale(1,.22)
   for(let j=0;j<9;j++)glow(1700-((j*251+t*22)%2000),1900+320*Math.sin(j*7+t*.35),430,'#9bfff843')
   g.restore()
  }
  for(let [n,x,y,s] of [[0,370,546,.565],[2,1070,546,.565],[1,720,605,.665]]){
   if(!on[n+2])continue
   g.fillStyle='#08081cbb';g.beginPath();g.ellipse(x+12,y,231*s,25*s,0,0,Math.PI*2);g.fill()
   g.drawImage(mask,n*661,0,661,680,x-330*s,y-661*s,661*s,680*s)
   if(on[5]){
    let [dx,dy,col]=[[137,-405,'#ffb52e'],[166,-152,'#ff6620'],[182,-360,'#45e9ff']][n]
    g.globalCompositeOperation='lighter';glow(x+dx*s,y+dy*s,75+12*Math.sin(t*2+n),col+'66');g.globalCompositeOperation='source-over'
   }
  }
  if(on[6]){g.imageSmoothingEnabled=false;g.drawImage(grass,0,0,W,H);g.imageSmoothingEnabled=true}
  if(on[5])for(let i=0;i<37;i++){
   let x=Math.floor((i*521+t*12+35*Math.sin(i+t*.6))%W),y=Math.floor(230+(i*173)%458+16*Math.cos(t+i))
   g.globalAlpha=.48+.43*Math.sin(i*7+t*1.7)
   glow(x,y,15,'#ffbc45aa');g.fillStyle='#ffe79a';g.fillRect(x,y,4,4)
  }
  g.globalAlpha=1
 }
 const labels=['Rừng đêm','Sương','Iris','Bram','Sora','Ánh sáng','Cỏ tiền cảnh','Dừng']
 labels.forEach((text,i)=>{
  const b=document.createElement('button');document.querySelector('nav').append(b)
  function update(){b.textContent=i===7&&paused?'Tiếp tục':text;b.setAttribute('aria-pressed',i===7?paused:on[i])}
  b.onclick=()=>{if(i===7)paused=!paused;else on[i]=!on[i];update();draw()};update()
 })
 function frame(now){if(!paused){t+=Math.min(50,now-last)/1000;draw()}last=now;requestAnimationFrame(frame)}
 draw();requestAnimationFrame(frame)
})
