// Iris animation cells. Both QuickJS and Canvas use the same layer masks.
window.Iris = (() => {
  const {release,tips,frames, clips, colors, rows} = window.IrisData
  const {round, min, max, floor, sin, cos, PI} = Math
  const cache = new Map(), decoded = new Map()
  const rarity = ['#d5dadf','#71ed8a','#67caff','#dc86ff','#ffbc39','#ff536c']
  const rgb = hex => [1,3,5].map(i=>parseInt(hex.slice(i,i+2),16))
  const hex = v => '#' + v.map(n=>min(255,max(0,round(n))).toString(16).padStart(2,'0')).join('')
  const skins = {
    2:{hair:'#a9f4ce',armor:'#56ca91',scarf:'#efad40',off:'#96bb58',weapon:'#ffcb56',helm:'#ffd865'},
    3:{hair:'#ecdaff',armor:'#ad86fa',scarf:'#685cdb',off:'#af96d5',weapon:'#dfedff',helm:'#b7f3ff'}
  }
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
    const face=name==='face'
    const skin=look?.skin
    const slots=wardrobe(look,dye)
    const sets=look?.equipment?.sets || {}
    const key=JSON.stringify([id,skin,slots,sets])
    if(cache.has(key))return cache.get(key)
    const [width,lines,head]=frames[id]
    const out=canvas(width,lines.length)
    const c=out.getContext('2d')
    const enamel=['#fd824e','#4ed799','#66caff']
    const inks=colors.map(([ink,slot,code])=>{
      const tint=code==='b' && enamel[sets[slot]] || slots[slot]
      return tint ? shade(ink,tint) : ink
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
    if(head.length && (skin===2 || skin===3)){
      const [x,y]=head
      const sigil=skin===2?['...2','.232','232.','21..']:['.32.','32..','32.2','.33.']
      sigil.forEach((line,j)=>[...line].forEach((v,i)=>{
        if(v!=='.'){
          c.fillStyle=[null,'#263455',slots.helm,'#ffffdc'][+v]
          c.fillRect(x-(face?9:6)+i,y+j,1,1)
        }
      }))
    }
    if(cache.size>=192)cache.delete(cache.keys().next().value)
    cache.set(key,out)
    return out
  }
  function phase(age,i){
    // Reserve 150 ms for flight even for the latest release pose.
    if (age>=0) return min(51,36+floor(age*.035))
    if (age>=-150) return release[i]+(36-release[i])*(age+150)/150
    return max(0,release[i]*(age+450)/300)
  }
  function battle(c,look,dye,x,y,age,hit,t,low,info){
    const {dead,death,action,victory}=info
    let name='idle', frame=low?0:t*.024
    if(dead){name='death';frame=low?47:min(47,death*.039)}
    else if(!low && victory>=110){name='victory';frame=min(47,(victory-110)*.05)}
    else if(!low && action && age>=-450 && age<455){
      name='shot'+(action.skill?action.variant+1:0)+(action.element||0)
      frame=phase(age,action.skill?action.variant+1:0)
    }else if(!low && hit<310){name='hit';frame=11+hit*.075}
    c.drawImage(cell(name,frame,look,dye),x-32,y-35)
  }
  // Coordinates are in battle units. The two canvases have different vertical scales.
  function effects(c, shots, actors, targets, mobs, boss, step, fieldHeight) {
    c.save()
    c.scale(step, step)
    c.imageSmoothingEnabled = false
    const sx = 1.5 * 304 / 480, sy = 1.5 * fieldHeight / 200
    const stamp = (name, frame, x, y, ox, oy, w=1, h=w) => {
      const tile = cell(name,frame)
      c.drawImage(tile,round(x-ox*w),round(y-oy*h),tile.width*w,tile.height*h)
    }
    for (const a of shots) {
      if (a.dot) continue
      const i = a.skill ? a.variant+1 : 0
      const f = phase(a.age,i), d = floor(a.age*.024)
      const origin = actors[a.actor]
      if (origin && a.age >= -450 && a.age < 0) {
        const [x,y] = origin
        if (i && f >= 18) stamp('charge'+i,f-18,x,y+15,11,59,sx,sy)
        if (f >= release[i]) {
          const progress = (a.age+150)/150
          const startX = x+tips[i][0]*sx, startY = y+15+tips[i][1]*sy
          const seen = new Map()
          for (const id of a.arrows) {
            if (!targets[id]) continue
            const n = seen.get(id)||0
            if (n >= 3) continue
            seen.set(id,n+1)
            const [tx,ty] = targets[id]
            const endY = ty-(a.landed.includes(id)?0:19)
            const rain = i===3
            const lift = rain ? 25+n*6 : 6+n*9
            const dx = tx-startX, dy = endY-startY
            const spread = rain ? (n-1)*5 : 0
            const u = startX+(dx+spread)*progress
            const v = startY+dy*progress-4*lift*progress*(1-progress)
            const angle = Math.atan2(dy-4*lift*(1-2*progress),dx)
            if (a.element) {
              stamp('arrow'+a.element,12+max(-12,min(12,round(angle*24/PI))),u,v,20,20,rain ? .7 : 1)
            } else {
              for (let k=12;k>=0;k--) {
                c.fillStyle = k===0 ? '#fffde1' : k>8 ? '#a77aca' : ['#9cfaff','#70efff','#ffd272','#b4dbff','#ff7399','#ff743c','#92aeff'][i]
                c.fillRect(round(u-k*cos(angle)),round(v-k*sin(angle)),k<2?2:1,k<2?2:1)
              }
            }
          }
        }
      }
      for (const id of a.landed) {
        if (!targets[id] || (!mobs[id-3] && d>=4)) continue
        const [x,y] = targets[id]
        if (a.age>=-225 && d<26) stamp('impact'+i,(d<0?f-36:d)+18,x,y,40,56,boss?1:.65)
        if (d<0 || !mobs[id-3]) continue
        const size = boss ? 1.55 : .92
        if (a.element===1 && d<78) stamp('aura1',d,x,y+8*size,18,37,size)
        if (a.element===2 && d<64) stamp('aura2',d,x,y,18,28,size)
        const delay = a.flags.filter(([tag,j])=>tag==='delay' && j===id).length*100
        if (a.element===3 || i===6) {
          // The timer is resolved per target, including repeats and boss resistance.
          if (a.age<delay) stamp('aura3',floor(a.age*10/delay),x,y,18,28,size)
          else if (d<60) stamp('aura3',max(10,d),x,y,18,28,size)
        }
      }
    }
    c.restore()
  }
  return {cell,battle,effects}
})()
