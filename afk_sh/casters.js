// Gallery masks are indexed by skin. Equipment never changes the approved colors.
function caster(data, hero, ground) {
  const {clips, frames, rows, colors, tips} = data
  const {min, max, floor, round} = Math
  const cache = new Map(), decoded = new Map()
  function cell(name, time, look, dye) {
    const seq = clips[name]
    const id = seq[max(0,floor(time)) % seq.length]
    // Palette-only callers (including the wardrobe preview) have no look ID.
    const tint = dye?.[0]?.join(',')
    const first = hero === 2 ? '255,95,95' : '238,238,238'
    const second = hero === 2 ? '135,135,255' : '255,255,215'
    const skin = look?.skin === hero*2 ? 1 : look?.skin === hero*2+1 ? 2 :
      tint === first ? 1 : tint === second ? 2 : 0
    const key = id*3+skin
    if (cache.has(key)) return cache.get(key)
    const [width, lines] = frames[id]
    const tile = document.createElement('canvas')
    tile.width = width
    tile.height = lines.length
    const pen = tile.getContext('2d')
    for (let y=0; y<lines.length; y++) {
      const n = lines[y]
      if (!decoded.has(n)) decoded.set(n, rows[n].replace(/(\d+)(.)/g, (_,count,ch)=>ch.repeat(+count)))
      const row = decoded.get(n)
      for (let x=0; x<row.length;) {
        const ch = row[x]
        let end = x+1
        while (row[end] === ch) end++
        if (ch !== ' ') {
          const ink = colors[ch.charCodeAt(0)-65]
          pen.fillStyle = ink[skin] || ink[0]
          pen.fillRect(x,y,end-x,1)
        }
        x = end
      }
    }
    if (cache.size >= 192) cache.delete(cache.keys().next().value)
    cache.set(key,tile)
    return tile
  }
  const pose = a => a.skill ? 'a'+(a.variant || 0) : 'attack'
  // Frame 36 is the simulation hit. Fit both halves to the battle action window.
  function phase(a) {
    const end = clips[pose(a)].length-1
    return floor(max(0,min(end,36+a.age*(a.age<0 ? 36/450 : (end-36)/500))))
  }
  function battle(c,look,dye,x,y,age,hit,t,low,info) {
    const {dead,death,action,victory,block} = info
    let name = 'idle', f = low ? 0 : t*.024
    if (dead) {
      name = 'death'
      f = low ? 999 : death*.046
    } else if (!low && victory >= 110) {
      name = 'victory'
      f = (victory-110)*.048
    } else if (!low && action && age >= -450 && age < 500) {
      name = pose(action)
      f = phase(action)
    } else if (!low && block >= -240 && block < 300) {
      name = 'block'
      f = 12+block*.05
    } else if (!low && hit < 300) {
      name = 'hit'
      f = 12+hit*.075
    }
    c.drawImage(cell(name,name === 'idle' ? f : min(clips[name].length-1,f),look,dye),x-ground,y-35)
  }
  function effects(c,a,x,y,tx,ty,step,anchors) {
    const f = phase(a), d = f-36
    if (hero === 2 ? d < -16 || d > 12 : d < -24 || d >= 36) return
    const [u,v] = tips[pose(a)][f]
    const sx = x+(u-ground)*.95, sy = y+(v-35)*.85
    const targets = a.targets?.length ? a.targets : [[tx,ty]]
    const scale = targets.length > 3 ? .48 : targets.length > 1 ? .68 : .9
    c.save()
    c.scale(step,step)
    c.imageSmoothingEnabled = false
    function stamp(key,n,x,y,ox,oy,z) {
      const img = cell(key,n)
      c.drawImage(img,round(x-ox*z),round(y-oy*z),img.width*z,img.height*z)
    }
    const i = a.variant || 0
    if (hero === 3) {
      const z = i === 1 || i === 4 ? a.element || 0 : 0
      if (a.skill && d < 9) stamp('charge'+i+z,d+24,sx,sy,24,24,.9)
      if (!a.skill || i === 1 || i === 4) {
        for (const [px,py] of targets) {
          if (d >= -9 && d < 0) {
            const q = 1+d/9
            stamp('spark',0,sx+(px-sx)*q,sy+(py-sy-(a.skill?24:0))*q-24*Math.sin(Math.PI*q),20,20,.6)
          }
          if (a.skill && d >= -10 && d < 18) stamp('impact'+i+z,d+10,px,py,40,55,i===4?.95:scale)
          if (!a.skill && d >= 0 && d < 17) stamp('spark',d,px,py,20,20,.9)
        }
      }
      if (d >= 0) {
        for (const slot of a.aid || []) {
          const point = anchors[slot]
          if (point) stamp('boon'+(a.skill?i:0),d,point[0],point[1],28,55,.9)
        }
      }
      c.restore()
      return
    }
    const e = a.element || [2,1,2,3,1,2][i]
    if (a.skill && d < -6) stamp('charge'+e,d+16,sx,sy,20,20,.9)
    if (a.skill && i === 5 && d >= -15 && d <= 8) {
      const cx = targets.reduce((sum,p)=>sum+p[0],0)/targets.length
      const cy = targets.reduce((sum,p)=>sum+p[1],0)/targets.length+10
      if (d < 0) {
        c.strokeStyle = '#7953ba'
        c.lineWidth = 1
        for (const [px,py] of targets) {
          c.beginPath()
          c.moveTo(px,py+5)
          c.lineTo(cx,cy)
          c.stroke()
        }
      }
      stamp('well'+e,d+15,cx,cy,52,32,targets.length>1?.7:.9)
    }
    let bx = sx, by = sy
    for (const [px,py] of targets) {
      if (!a.skill) {
        if (d >= 0 && d < 12) stamp('spark',d,px,py,20,20,.9)
        if (d >= -9 && d < 0) {
          const q = 1+d/9
          stamp('spark',0,sx+(px-sx)*q,sy+(py-sy)*q-25*Math.sin(Math.PI*q),20,20,.55)
        }
      } else if (i === 1 && d < 0) {
        if (d >= -12) {
          const q = 1+d/12
          stamp('ball'+e,d+16,sx+(px-sx)*q*q,sy+(py-sy)*q*q-32*Math.sin(Math.PI*q*q),20,20,.9)
        }
      } else {
        if (i === 3 && d >= -5 && d <= 6) {
          const q = min(1,(d+6)/6)
          c.strokeStyle = ['','#ff9638','#64eaff','#c8a4ff'][e]
          c.lineWidth = 1
          c.beginPath()
          c.moveTo(bx,by)
          if (Math.abs(px-bx)>32) {
            const top = min(by,py)-19
            c.lineTo(bx+(px>bx?8:-8),top)
            for (let k=1;k<=9;k++) c.lineTo(bx+(px-bx)*k/9,top+3*Math.sin(k*17+d))
            bx = px
            by = top
          }
          for (let k=1;k<=9;k++) c.lineTo(bx+(px-bx)*q*k/9+(k===9?0:2*Math.sin(k*11+d)),by+(py-by)*q*k/9)
          c.stroke()
          bx = px
          by = py
        }
        stamp('impact'+i+e,d+16,px,py,52,53,scale)
      }
    }
    c.restore()
  }
  return {cell,battle,effects}
}
window.Elin = caster(window.ElinData,3,30)
window.Sora = caster(window.SoraData,2,32)
