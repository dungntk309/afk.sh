// Approved Bram animation cells. Both QuickJS and Canvas use the same layer masks.
window.Bram = (() => {
  const {frames, clips, colors, rows} = window.BramData
  const {round, min, max, floor, sin, cos, PI} = Math
  const cache = new Map(), decoded = new Map()
  const rarity = ['#d5dadf','#71ed8a','#67caff','#dc86ff','#ffbc39','#ff536c']
  const rgb = hex => [1,3,5].map(i=>parseInt(hex.slice(i,i+2),16))
  const hex = v => '#' + v.map(n=>min(255,max(0,round(n))).toString(16).padStart(2,'0')).join('')
  const skins = [
    {hair:'#bde9ff', armor:'#98d6fa', scarf:'#4776df', off:'#9ccfff', weapon:'#9aeaff', helm:'#c2efff'},
    {hair:'#ffe1ac', armor:'#ffb336', scarf:'#e34532', off:'#ffcc47', weapon:'#ffb926', helm:'#ffcb4c'}
  ]
  function wardrobe(look, dye) {
    const skin=look?.skin, gear=look?.equipment || {}
    const slots={...skins[skin]}
    if (dye) {
      slots.armor=hex(dye[0])
      slots.scarf=hex(dye[1])
    }
    for (const slot of ['armor','weapon','off','helm'])
      if (rarity[gear[slot]]) slots[slot]=rarity[gear[slot]]
    return slots
  }
  function shade(ink,tint) {
    const [r,g,b]=rgb(ink)
    const l=(r*0.35+g*0.5+b*0.15)/175
    return hex(rgb(tint).map((v,i)=>v*min(1,l)+(l>1?(255-v)*(l-1)*1.55:0)+[0,2,11][i]))
  }
  function canvas(w,h) {
    const c=document.createElement('canvas')
    c.width=w;c.height=h
    return c
  }
  function cell(name,f,look,dye) {
    const seq=clips[name], id=seq[((floor(f)%seq.length)+seq.length)%seq.length]
    const face=name==='face', road=name.startsWith('road')
    const skin=look?.skin
    const slots=wardrobe(look,dye)
    const sets=look?.equipment?.sets || {}
    const key=JSON.stringify([id,skin,slots,sets])
    if(cache.has(key))return cache.get(key)
    const [lines,head,shield]=frames[id]
    const out=canvas(road?128:name==='trail'?32:64,lines.length)
    const c=out.getContext('2d')
    // Meteor, Ancient Root and Cyclone share rarity colours on the raised
    // planes. The recessed enamel and blade bevel identify the equipped set.
    const enamel=['#fd824e','#4ed799','#66caff']
    const inks=colors.map(([ink,slot,code])=>{
      if(!slots[slot] || code==='k')return ink
      const accent=enamel[sets[slot]]
      const inset=slot==='weapon'?'bg':slot==='off'?'brta':slot==='armor'?'bm':''
      return shade(ink,accent && code && inset.includes(code)?accent:slots[slot])
    })
    for(let y=0;y<lines.length;y++){
      const n=lines[y]
      if(!decoded.has(n))decoded.set(n,rows[n].replace(/(\d+)(.)/g,(_,count,ch)=>ch.repeat(+count)))
      const row=decoded.get(n)
      for(let x=0;x<row.length;){
        const ch=row[x]
        let end=x+1
        while(row[end]===ch)end++
        if(ch!==' '){
          c.fillStyle=inks[ch.charCodeAt(0)-65]
          c.fillRect(x,y,end-x,1)
        }
        x=end
      }
    }
    // Skin-specific crest, inset gem, and the equipped helm's brow band.
    function stamp(x,y,pattern,ink){
      const ramp=['#211937',shade('#657fae',ink),ink,shade('#ffffef',ink)]
      pattern.split('/').forEach((line,j)=>[...line].forEach((v,i)=>{
        if(v!=='.'){c.fillStyle=ramp[+v];c.fillRect(x+i,y+j,1,1)}
      }))
    }
    if(face || head){
      const beat=floor(f)%64
      const [x,y]=face?[32,4-(beat>=6&&beat<=23||beat>=39&&beat<=55?1:0)]:head
      if(skin===0)stamp(x-8,y+4,'32..../.32.3./.1322./..1213/...12.',slots.helm)
      if(skin===1)stamp(x-9,y+3,'2....2/32..23/.3223./.1221./..32..',slots.helm)
      if(slots.helm){
        if(face)stamp(13,y+13,'..2222222222/22333222331./..1123221.../....121...../.....2......',slots.helm)
        else {
          const brow=['232223/.1321./..2...', '3...3./23232./.121..', '.23332/23211./.1....']
          stamp(x-6,y+6,brow[sets.helm] || brow[0],slots.helm)
        }
      }
      if(shield && slots.off){
        const marks=['.3./321/.1.', '3.3/.2./.1.', '332/..2/.21']
        const [sx,sy]=shield
        // The sword hand can pass in front of the boss during the slash.
        const visible=[4,5,6].every(j=>[3,4,5].every(i=>
          colors[decoded.get(lines[sy+j]).charCodeAt(sx+i)-65]?.[1]==='off'))
        if(visible)stamp(sx+3,sy+4,marks[sets.off] || marks[0],slots.off)
      }
      if(face && slots.off)stamp(55,58,'..3../.323./32121/.121./..1..',slots.off)
    }
    if(cache.size>=192)cache.delete(cache.keys().next().value)
    cache.set(key,out)
    return out
  }
  function pose(age,hit,t,low,info) {
    const {action,dead,death,block,victory,run}=info
    if(low)return [dead?'fall':'attack',dead?47:0]
    if(dead)return ['fall',min(47,12+floor(death*.024))]
    if(block>=-360 && block<410 && (hit>=410 || hit===block))
      return ['block',max(0,12+floor(block*.024))]
    if(hit>=0 && hit<380)return ['hit',12+floor(hit*.024)]
    if(victory>=110)return ['victory',min(47,floor((victory-110)*.06))]
    if(run)return ['run',floor(t*.024)%16]
    if(action && age>=-500 && age<=500)
      return [action.skill?'skill'+action.variant:'attack',36+floor(age*.024)]
    return ['attack',floor(t*.024)%24]
  }
  function battle(c,look,dye,x,y,age,hit,t,low,info) {
    const [name,f]=pose(age,hit,t,low,info)
    const attack=name==='attack'||name.startsWith('skill')
    const left=x-(attack?21:30)
    c.drawImage(cell(name,f,look,dye),left,y-34)
    if(!low && clips[name+'FX'])c.drawImage(cell(name+'FX',f),left,y-34)
  }
  // Triggers are emitted by combat resolution. No visual rerolls.
  function passive(c,events,positions,step){
    c.save()
    for(const [age,kind,owner,target] of events){
      if(age<0||age>=500||!positions[owner])continue
      const q=age/500, [x,y]=positions[owner], dest=positions[target]
      if(!dest)continue
      const [u,v]=dest
      if(kind==='block'||kind==='guardian')accent(c,step,kind,age,u+(kind==='block'?17:0),v)
      else if(kind==='thorns')accent(c,step,kind,age,u,101)
      else accent(c,step,kind,age,x,y)
      c.globalAlpha=1-q*q
      const dot=(a,b,col,w=1,h=1)=>{
        c.fillStyle=col;c.fillRect(round(a*step),round(b*step),w*step,h*step)
      }
      if(kind==='thorns'){
        for(let j=0;j<5;j++){
          const a=j*2*PI/5, r=9+q*14
          for(let k=0;k<6;k++){
            const px=u+cos(a)*(r+k),py=v+sin(a)*(r+k)
            if(k<4)dot(px-1,py-1,'#ae2751',3,3)
            dot(px,py,k>=4?'#fff3b4':'#ff7550',k<3?2:1,k<3?2:1)
          }
        }
      } else if(kind==='guardian'){
        // Strike-facing rim, compressed at contact. Keep the tether below
        // the party so it remains legible across the middle slot.
        const edge=u+15+round(2*min(1,q*5))
        for(let j=-14;j<=14;j++){
          const w=Math.abs(j)
          const p=edge-(w<7?0:w<11?1:2+2*(w-11))
          dot(p-1,v+j,'#2865bb',2)
          dot(p+1,v+j,w<5?'#f4ffff':'#79e3ff',w>10?2:1)
        }
        for(let j=-3;j<=3;j++){
          const w=3-Math.abs(j)
          dot(edge-w,v+j,'#fead39',2*w+1)
          if(w)dot(edge-w+1,v+j,'#fff4aa',2*w-1)
        }
        const n=max(1,round(Math.abs(x-u)/3))
        for(let j=0;j<=n;j++){
          const p=j/n
          dot(x+(u-x)*p,y+(v-y)*p+14+2*sin(PI*p),
              Math.abs(p-q)<.1?'#fff7bd':'#76c8ff',2)
        }
      } else if(kind==='resist'){
        for(let j=0;j<6;j++){
          const a=PI*j/3+q*.6
          const px=x+cos(a)*(17+6*q),py=y+sin(a)*(18+4*q)
          dot(px-1,py-1,'#3685e2',3,3)
          dot(px,py-2,'#58eade',1,5)
          dot(px-1,py,'#baffff',3)
          dot(px,py,'#ffffff')
        }
      } else if(kind==='undying'||kind==='onkill'){
        const rebirth=kind==='undying'
        for(const side of [-1,1]){
          const a=x+15*side,b=y+9-24*q+(side===1?3:0)
          dot(a-2,b-1,'#138579',5,3)
          dot(a-1,b-2,'#138579',3,5)
          dot(a-2,b,'#5cffb2',5);dot(a,b-2,'#e6ffe1',1,5)
          if(!rebirth)continue
          for(let feather=0;feather<3;feather++){
            const length=11-3*feather
            for(let j=0;j<length;j++){
              const px=x+side*(10+j),py=y-3+feather*4-j*(.7+.55*q)-6*q
              dot(px,py,'#c5632d',1,3)
              dot(px,py,feather===0?'#ffe689':'#ffad32',1,2)
              if(j<length-2)dot(px,py,'#fff9cd')
            }
          }
        }
      }
    }
    c.restore()
  }

  // Coordinates in battle pixels, time in milliseconds since impact.
  function accent(c,step,kind,d,x,y){
    if(d<0||d>=410)return
    const {sin,cos,PI,round,max,sqrt}=Math
    const t=d/410, e=sqrt(t), hot='#fffde4', gold='#ffb538', blue='#56cdff', mint='#66ffb0'
    c.save()
    c.globalAlpha=1-t*t
    // Ground waves have the most reach. Keep support effects within the party spacing.
    const scale = kind === 0 ? 2
      : kind === 5 || kind === 'undying' ? 1.325
      : kind === 'partyHeal' ? 1.175
      : kind === 3 || kind === 4 || kind === 'resist' || kind === 'guardian' || kind === 'onkill' ? 1.35
      : 1.5
    function p(a,b,color,w=1,h=1){
      const sx=kind===3||kind==='guardian'?1+(scale-1)*.46:scale
      const sy=kind===0||kind==='thorns'?scale:b>0?1:scale
      a*=sx;b*=sy
      if(y+b>103)return
      w=round(w*sx);h=round(h*sy)
      if(y+b+h>104)h=max(1,round(104-y-b))
      c.fillStyle=color
      c.fillRect(round(x+a)*step,round(y+b)*step,w*step,h*step)
    }
    function rays(n,r,ink,start,span){
      for(let j=0;j<n;j++){
        const a=start+span*j/n, length=r*(j%2 ? .65 : 1)*e
        for(let k=0;k<max(1,round(10*(1-t)**2));k++){
          const l=length-k
          p(cos(a)*l,sin(a)*l+8*t*t,k<2?hot:ink,k<3?1:2,1)
        }
      }
    }
    function hoop(rx,ry,b,ink){
      for(let j=0;j<72;j++){
        const a=j*PI/36
        if(j%18<14-9*t && !(ink===mint && b<0 && Math.abs(cos(a))<.72))p(rx*cos(a),b+ry*sin(a),j%18<3?hot:ink)
      }
    }
    if(kind===0||kind==='thorns'){
      const thorn=kind==='thorns'
      if(!thorn)for(const side of [-1,1])for(let j=0;j<20;j++){
        const r=5+32*e-j
        if(r<3)continue
        const b=-2-(1-t)*(1-t)*12*(1-j/20)**3
        p(side*r,b,'#c85431',1,3)
        p(side*r,b-1,j<7?hot:gold,1,2)
      }
      for(const s of [-1,1]){
        const r=round(31*e)
        for(let i=0;i<r;i++){
          if(i>r*.42)p(i*s,-1-round(3*(i/r)**5),thorn?'#ff5660':gold,1,2)
          if(i>r*.75)p(i*s,-2-round(3*(i/r)**5),hot)
        }
        for(let j=0;j<3;j++){
          const f=(d-j*32)/305
          if(f<0||f>=1)continue
          const a=s*(9+j*5+6*f)
          if(thorn){
            const h=round((20-j*4)*Math.min(1,f*5)*(1-f*f))
            for(let k=0;k<h;k++){
              const w=Math.ceil(4*(1-k/h)),u=a+s*k*.23
              p(u-w,-k,'#94234c',2*w)
              p(u-w,-k,'#ff5956',w)
              p(u-w,-k,hot)
            }
          }else{
            const h=4*f*(1-f)*(24-j*6), u=a+s*f*12
            p(u,-h,'#562c43',4,4);p(u,-h,'#cd7042',3,3);p(u,-h,hot,3)
          }
        }
      }
    }else if(kind===1||kind===2||kind==='block'){
      const block=kind==='block',r=block?18:32
      rays(block?7:12,r+6,block?blue:gold,-1.55,kind===2?2*PI:3.36)
      if(d<255){
        hoop(r*e*.68,r*e,0,kind===2?gold:blue)
        const h=round((block?10:17)*(1-d/255)**2)
        for(let j=-h;j<=h;j++){
          const w=round(h*.36*(1-Math.abs(j)/(h+1))**4)
          p(-w,j,hot,2*w+1);p(j,-w,hot,1,2*w+1)
        }
      }
    }else if(kind===3||kind==='guardian'){
      for(let j=-12;j<=12;j++){
        const u=round(sqrt(19*19-j*j))
        for(let i=0;i<7;i++)if((j+24+i)%8===0||(j+24-i)%8===0)
          p(u-i,j,Math.abs(j-24*t+9)<3?hot:blue)
      }
    }else if(kind===4||kind==='onkill'||kind==='partyHeal'){
      hoop(15+4*t,3,14-31*e,mint)
      if(kind===4)rays(7,16,gold,-2.8,2.8)
    }else if(kind==='resist'){
      hoop(14+12*e,15+9*e,0,'#4bf9ea')
    }else if(kind===5||kind==='undying'){
      if(kind===5)hoop(10,2,-19-6*e,gold)
      for(const s of [-1,1]){
        for(let j=0;j<4;j++){
          const len=round((18-j*3)*(1-t*t))
          for(let k=0;k<len;k++){
            const b=-4+j*4-k*(.32+e*.58)
            p(s*(9+k),b,kind===5?mint:gold,1,3);p(s*(9+k),b,hot)
          }
        }
        for(let j=0;j<3;j++)p(s*(10+j*4),11-34*t-j*5,gold,1,round(6*(1-t))+1)
      }
    }
    c.restore()
  }
  // The ring outlives the wing burst. Freeze its bob at contact, then split
  // the same ellipse into eight pieces with independent spin and gravity.
  function halo(c, {age, broken}, anchor, step) {
    if (!anchor || age < 0 || broken >= 320) return
    const held = age - (broken ?? 0)
    const [x, y] = anchor
    const cy = y - 25 - 7 * Math.sqrt(min(1, held / 410)) + sin(held / 190)
    const t = broken == null ? 0 : broken / 320
    const travel = 1 - (1 - t) ** 3
    c.save()
    c.globalAlpha = 1 - t * t
    function dot(u, v, ink, w = 1, h = 1) {
      c.fillStyle = ink
      c.fillRect(round(u) * step, round(v) * step, w * step, h * step)
    }
    for (let i = 0; i < 8; i++) {
      const a = (i + .5) * PI / 4
      const dx = cos(a), dy = sin(a)
      const u = x + dx * (13 + (i % 3 + 2) * 5 * travel)
      const v = cy + dy * (3 + 10 * travel) - 5 * travel + 20 * t * t
      const spin = (i % 2 ? 1 : -1) * t * (i + 4)
      for (let j = -5; j <= 5; j++) {
        if (t && Math.abs(j) > 5 - 4 * t) continue
        const b = a + j * PI / 40
        const du = 13 * (cos(b) - dx), dv = 3 * (sin(b) - dy)
        const px = u + du * cos(spin) - dv * sin(spin)
        const py = v + du * sin(spin) + dv * cos(spin)
        dot(px, py + 1, '#b96222')
        dot(px, py, cos(2*b - held/95) > .58 || (broken != null && t < .18) ? '#ffffef' : '#ffbf37')
      }
      if (t) dot(u + dx * 5 * travel, v + dy * 4 * travel, '#fff7a2')
    }
    c.restore()
  }
  // Follow the moving monster, independently of the caster's recovery pose.
  function enemyFX(c, events, anchors, mobs, boss, step, clock) {
    const r = boss ? 18 : 8, half = boss ? 14 : 7
    c.save()
    for (const [slot, el, start, end, pulses] of events) {
      const age = clock - start, left = end - clock
      if (age < 0 || left <= 0 || !mobs[slot - 3] || !anchors[slot]) continue
      const [x, aim] = anchors[slot]
      const y = aim + (boss ? 14 : 7)
      const phase = age / 100 + slot * 2
      const alpha = min(1, age / 110, left / 110)
      c.globalAlpha = alpha
      function dot(u, v, ink, w = 1, h = 1) {
        c.fillStyle = ink
        c.fillRect(round(x + u) * step, round(y + v) * step, w * step, h * step)
      }
      if (el === 1) {
        const pulse = pulses.reduce((p, at) => max(p, 1 - Math.abs(clock - at) / 155), 0)
        for (let j = -2; j <= 2; j++) {
          const h = round(half * (.33 + .62 * Math.abs(j) + .23 * sin(phase + j * 4) + pulse * .65))
          for (let k = 0; k < h; k++) {
            const f = k / h, w = Math.ceil((boss ? 6 : 3) * (1 - f))
            const u = j * r * .46 + f * (2 * sin(phase + f * 6) + j)
            dot(u - w, half - k, f > .7 ? '#f23e27' : '#ff721a', w * 2)
            if (f < .6) dot(u - w / 2, half - k, f < .2 ? '#fffacd' : '#ffcc32', w)
          }
          const rise = (age / 590 + (j + 2) * .37) % 1
          dot(j * r * .55 + sin(phase + j), half - rise * half * 2.9, '#ffba32', 1, 2)
        }
      } else if (el === 2) {
        // Faceted shell with a translucent centre so the enemy stays legible.
        for (let j = -half; j <= half; j++) {
          const f = j / half, w = round(r * (1.12 - max(0, Math.abs(f) - .52)))
          c.globalAlpha = alpha * .32
          dot(-w, j, '#5fefff', w * 2)
          c.globalAlpha = alpha
          for (const side of [-1, 1]) {
            dot(side * w, j, '#3182ef', 2)
            dot(side * w, j, side < 0 || j < 0 ? '#d8ffff' : '#64edff')
          }
          if (Math.abs(f) > .83) dot(-w, j, f < 0 ? '#baffff' : '#49bfff', w * 2)
          if (Math.abs(j - half * sin(phase * .6)) < 1) dot(-w + 1, j, '#ffffff', 4)
        }
        for (let i = -2; i <= 2; i++) {
          const u = i * r * .39, h = (i % 2 ? .32 : .58) * half
          for (let j = 0; j < h; j++) {
            const w = Math.ceil((1 - j / h) * r * .24)
            dot(u - w, half - j, '#268bfc', w * 2)
            dot(u - w, half - j, '#afffff', w)
          }
        }
      } else {
        const beat = floor(age / 76) + slot
        for (const side of [-1, 1]) {
          for (let j = 0; j <= half * 2; j++) {
            const f = j / (half * 2)
            const u = side * (r * (.64 + .48 * sin(f * PI)) + 3 * sin(j * .83 + beat * 5))
            dot(u - 1, j - half, '#903eff', 3, 2)
            dot(u, j - half, j % 5 ? '#fffab0' : '#ffffff', 1, 2)
          }
          const u = side * r * cos(phase), v = -half - 3 + 2 * side * sin(phase)
          dot(u - 2, v, '#ffe558', 5)
          dot(u, v - 2, '#ffffe2', 1, 5)
        }
        for (let j = -r; j <= r; j++) {
          const v = 2 * sin(j * .7 + beat) + j * (beat % 2 ? .43 : -.43)
          dot(j, v, '#a363ff', 1, 3)
          dot(j, v + 1, '#ffffff')
        }
      }
    }
    c.restore()
  }
  return {cell,battle,passive,pose,accent,halo,enemyFX}
})()
