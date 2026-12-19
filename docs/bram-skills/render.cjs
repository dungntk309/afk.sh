const fs=require('fs'),bramFX=require('./fx.cjs')
const read=name=>fs.readFileSync(process.argv[2]+'/'+name+'.rgba')
const art=[0,1,2,3].map(read),forest=read('forest')
const {round,min,max}=Math
function canvas(w,h,buf=Buffer.alloc(w*h*4)){
  return {buf,w,h,getContext(){return this},save(){},restore(){this.globalAlpha=1},globalAlpha:1,
    fillRect(x,y,width,height){
      const color=parseInt(this.fillStyle.slice(1),16)
      for(let i=max(0,x);i<min(w,x+width);i++)for(let j=max(0,y);j<min(h,y+height);j++){
        const k=4*(i+j*w)
        for(let ch=0;ch<3;ch++)buf[k+ch]=round(buf[k+ch]*(1-this.globalAlpha)+((color>>(16-ch*8))&255)*this.globalAlpha)
        buf[k+3]=255
      }
    }}
}
global.window=global
global.document={createElement:()=>canvas(32,32)}
require('../../mobile/src/chibi.js')
for(let z=0;z<6;z++)for(let f=0;f<72;f++){
  const c=canvas(180,90,Buffer.from(forest)),q=f-36,foot=74,beat=Math.floor(f/12)%2
  function stamp({buf,w,h},x,y,flash=0){
    for(let i=0;i<w*h;i++){
      const a=x+i%w,b=y+Math.floor(i/w)
      if(a<0||a>=180||b<0||b>=90||!buf[4*i+3])continue
      const k=(b*180+a)*4
      for(let j=0;j<3;j++)c.buf[k+j]=min(255,buf[i*4+j]+flash)
    }
  }
  function shadow(x,r){
    c.fillStyle='#090e23';c.fillRect(x-r,foot,2*r,2);c.fillRect(x-r+3,foot-1,2*r-6,4)
  }
  const base=z===0?32:z<3?66:90
  const advance=[0,4,12,23,34,34,34,34,34,34,34,24,12,4,0]
  const dx=z===1||z===2?(advance[f-32]||0):0
  const targets=[],allies=[]
  if(z<3)for(const home of z===0?[83,119,155]:[137]){
    const hit=z===2?min(...[-2,0,3].map(t=>q>=t?q-t:90)):q
    const recoil=[0,3,5,4,2,1][hit]||0,x=home+recoil
    const rise=z===0?recoil:0
    shadow(x,11)
    stamp(Chibi.beast(0,hit>=0&&hit<5?3:beat,-1,z!==0),x-16,foot-30-rise,hit===0?110:0)
    targets.push([x,foot-14-rise])
  }
  if(z>=3)for(const [x,id] of [[34,1],[146,2]]){
    if(z===5&&id===1&&q<0)continue
    const revive=z===5&&id===1
    shadow(x,11)
    stamp(Chibi.hero(id,0,beat),x-16,foot-30,revive&&q<4?130-30*q:0)
    allies.push([x,foot,revive])
  }
  const center=base+dx+((z===1||z===2)?([0,2,5,8,10,10,10,10,10,10,10,9,6,3,0][f-32]||0):0)
  shadow(center,12)
  const jump=z===0?([0,2,4,3][f-32]||0):0
  stamp({buf:art[min(z,3)].subarray(f*64*40*4),w:64,h:40},base-21+dx,foot-34-jump)
  allies.push([base,foot,false])
  bramFX(c,{age:q*1000/24,variant:z,targets},center+(z===1&&q>6?110-center:0),foot+1,...(targets[0]||[base,foot-14]),allies,1)
  fs.writeSync(1,c.buf)
}
