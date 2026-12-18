// Render the project's own offline canvas. Only battle data crosses stdin.
const { chromium } = require('playwright-core')
const { pathToFileURL } = require('node:url')
const readline = require('node:readline')

// Executed in battle-dots.html, sharing its palette, poses and animation clock.
function install() {
  active = false
  step = 5
  canvas.width = 304 * step
  canvas.height = 126 * step
  cache.clear()
  const originalBeats = beats.slice()
  // Reuse the exported basic-attack track, keyed by time relative to contact.
  const track = frames.map(
    (f, n) =>
      events
        .filter((e) => e[1] === 0 && e[4] !== 'Cháy')
        .map((e) => [(n + 1) * 40 - e[0], f[0][0]])
        .sort((a, b) => Math.abs(a[0] + 95) - Math.abs(b[0] + 95))[0],
  )
  const idleFrames = track.map(([ms, id], n) => [ms, id, n]).filter(([ms]) => ms < -340 || ms > 180)
  const attackFrames = track.filter(([ms]) => ms >= -340 && ms <= 180)

  const castArt = window.pixelCast
  const { schemes } = window.ArenaArt
  // The terminal adds a status strip below the web renderer's 563px playfield.
  const field = document.createElement('canvas')
  field.width = canvas.width
  field.height = 563
  const fieldPen = field.getContext('2d')
  fieldPen.imageSmoothingEnabled = false
  const yRatio = field.height / canvas.height
  function paintHero(ctx, hero, age, hit, clock, x, y, ground, low, dye) {
    Chibi.actor(ctx, hero, age, hit, clock, x, y * yRatio, ground * yRatio, low, dye)
  }
  const { sin, cos, round, max, min, abs, PI } = Math
  const TAU = 2 * PI
  const namesOfFoes = [
    'Sói',
    'Bọ đá',
    'Ma cây',
    'Thủy quái',
    'Dơi',
    'Bóng đêm',
    'Gấu',
    'Ưng',
    'Kỵ sĩ',
    'Rồng',
    'Viêm Ma Vương',
    'Băng Hậu',
    'Lôi Thần',
    'Thiên Kỵ Sa Ngã',
    'Cự Nhân Rune',
    'Bát Kỳ Xà Vương',
  ]
  const places = [
    'Đồi Sương',
    'Khe Nứt',
    'Rừng Tro',
    'Hồ Sao',
    'Tháp Câm',
    'Đảo Đêm',
    'Vực Băng',
    'Cổng Mây',
    'Thành Kính',
    'Nhật Thực',
  ]
  const off = '#0b1126',
    gold = '#ffdd94',
    white = '#faffff'
  function meter(x, y, w, v, col, h = 1.8) {
    box(x - 0.4, y - 0.4, w + 0.8, h + 0.8, '#040818')
    box(x, y, w, h, '#222c43')
    if (v > 0) {
      box(x, y, w * clamp(v), h, col)
      box(x, y, w * clamp(v), 0.35, '#ffffff91')
      if (v < 1) box(x + w * clamp(v) - 0.32, y, 0.32, h, white)
    }
    if (w >= 40) for (let k = 1; k < 5; k++) box(x + (w * k) / 5, y, 0.35, h, '#030a2288')
  }
  // Shape the blow around the contact frame without moving the camera or the UI.
  function burst(x, y, ms, color, strong, angle, compact = false) {
    if (ms < 0 || ms > 330) return
    const p = ms / 330,
      r = 1 - (1 - p) ** 3,
      span = compact ? 9 : strong ? 29 : 13
    c.save()
    c.globalAlpha = (1 - p) ** 1.45
    c.globalCompositeOperation = 'lighter'
    if (ms < 90) {
      flare(x, y, span * 0.61 * (1 - ms / 105), color)
      cut(x, y, span * 0.75, angle, white)
    }
    if (strong) ring(x, y, 2 + r * span, 0.56, color, 1.5 - p)
    for (let k = 0; k < (strong ? 21 : 9); k++) {
      const a = angle + sin(k * 43) * 1.38 + (k % 3 === 0 ? PI : 0)
      const dist = span * (0.42 + (k % 7) / 8) * r
      const u = x + cos(a) * dist,
        v = y + sin(a) * dist + 12 * p * p
      streak(
        u,
        v,
        u + cos(a) * (1 - p) * 6,
        v + sin(a) * (1 - p) * 6,
        k % 4 ? 0.68 : 1.4,
        k % 3 ? color : white,
      )
    }
    c.restore()
  }
  function arc(x, y, r, a, span, col) {
    for (let i = 0; i < 19; i++) {
      const q = a + (i * span) / 19
      streak(
        x + r * cos(q),
        y + r * sin(q),
        x + r * cos(q + span / 19),
        y + r * sin(q + span / 19),
        0.4 + i * 0.11,
        i > 15 ? white : col,
      )
    }
  }
  function counter(k, d, x, y, tx, ty, col, big, compact) {
    const p = ease((d + 290) / 295),
      q = ease(d / 285),
      r = compact ? 0.42 : big ? 1 : 0.66
    const u = mix(x, tx, p),
      v = mix(y, ty, p) - 12 * sin(PI * p)
    c.save()
    c.globalAlpha = ease((d + 340) / 120) * (1 - q)
    switch (k) {
      case 0:
        for (let m = -1; m <= 1; m++) cut(u + 5 * m, v, 15 * r, -1.15, m ? col : white)
        break
      case 1:
        for (let m = -2; m <= 2; m++) {
          const a = tx + 8 * m,
            b = ty - (55 - abs(m) * 10) * (1 - p) + m * m
          poly('#993e54', [a - 5, b], [a - 3, b - 7], [a + 4, b - 5], [a + 6, b + 2], [a, b + 6])
          streak(a - 3, b - 7, a + 4, b - 5, 2, col)
        }
        break
      case 2:
        for (let m = 0; m < 6; m++) {
          const a = x - ((x - tx) * m) / 5,
            h = clamp(p * 6 - m) * 32 * r
          if (h > 0) {
            poly('#5c362e', [a - 4, 101], [a + 4, 101], [a + 1, 101 - h * 0.6], [a - 7, 101 - h])
            streak(a - 4, 101, a - 7, 101 - h, 1, col)
          }
        }
        break
      case 3:
        for (let m = 0; m < 6; m++)
          arc(u + 6 * m, v + 6 * sin(m), 14 * r, -0.7, PI * 1.35, m % 2 ? col : '#3aa8ff')
        break
      case 4:
        for (let j = 0; j < 4; j++) ring(u + 8 * j, v, 6 + j * 3, 0.9, col, 0.9)
        break
      case 5:
        for (let j = 0; j < 22; j++) {
          const a = (j / 22 + p) % 1
          flare(mix(tx, x, a), mix(ty, y, a) + sin(a * 12 - d * 0.01) * 11, 2.5, col)
        }
        break
      case 6:
        for (let j = -3; j <= 3; j++) {
          const a = tx + j * 7,
            h = (38 - abs(j) * 6) * p
          poly('#5298ff', [a - 5, 100], [a + 4, 100], [a - 3, 100 - h])
          poly('#c7ffff', [a - 5, 100], [a - 1, 98], [a - 3, 100 - h])
        }
        break
      case 7:
        for (let j = -2; j <= 2; j++) {
          const radius = compact ? 6 : 14
          cut(u + (compact ? 8 + 2 * j * j : 4 * j * j), v + j * (compact ? 4 : 9), radius, j * 0.12 - 0.25, col)
        }
        break
      case 8:
        ring(tx, ty, (compact ? 10 : 19) * (1 - q), 1, col, 1.2)
        cut(tx, ty, (compact ? 11 : 32) * p, 1.57, col)
        cut(tx, ty, (compact ? 12 : 24) * p, 0, white)
        break
      case 9:
        for (let j = 0; j < 12; j++) {
          const f = j / 12,
            w = mix(x, u, f)
          poly(
            j % 2 ? '#ff7532' : '#ffcf42',
            [x, y],
            [w, v + 17 * f * sin(12 * f + p * 6)],
            [w - 9, v + 9 * f * cos(j)],
          )
        }
        break
      case 10:
        for (let j = -3; j <= 3; j++) {
          const a = tx + 7 * j
          poly(
            '#ff4f32',
            [a - 6, 100],
            [a + 6, 100],
            [a + sin(j + d * 0.02) * 7, 100 - p * (65 - 11 * abs(j))],
          )
          flare(a, 93 - p * 20, 5, col)
        }
        break
      case 11:
        for (let j = 0; j < 16; j++) {
          const a = j * 2.4 + p * 3,
            b = 8 + (1 - p) * 34
          cut(tx + cos(a) * b, ty + sin(a) * b, 8, a, j % 2 ? white : col)
        }
        break
      case 12:
        for (let m = -1; m <= 1; m++) {
          let a = tx + m * 24
          for (let j = 0; j < 8; j++) {
            const b = tx + m * (7 - j) * 3 + 5 * sin(j * 6.8 + d * 0.04 + m)
            streak(a, ty - 56 + j * 7, b, ty - 49 + j * 7, m ? 1 : 2, m ? col : white)
            a = b
          }
        }
        break
      case 13:
        for (let m = -1; m <= 1; m += 2) cut(tx + m * 22 * (1 - p), ty, 40, m * 0.84, col)
        break
      case 14:
        for (let m = 0; m < 6; m++) {
          const a = (m * PI) / 3 + p,
            b = 24 * (1.4 - p) + 6
          streak(
            tx + b * cos(a),
            ty + b * sin(a),
            tx + b * cos(a + (PI * 2) / 3),
            ty + b * sin(a + (PI * 2) / 3),
            1.2,
            col,
          )
        }
        break
      case 15:
        for (let m = -2; m <= 2; m++) {
          const a = mix(x, tx, p),
            b = v + m * 12 * (1 - p)
          ring(a, b, 3, 0.8, '#86ff79', 2)
          streak(a, b, a + 16, b + m * 2, 1, '#5ada8e')
        }
    }
    c.restore()
  }
  function castFX(k, a, x, y, tx, ty, col) {
    const d = a.age,
      p = clamp((d + 300) / 300),
      q = clamp(d / 360)
    if (k >= 10) return counter(k - 10, d, x, y - 23, tx, ty, col, a.skill || tx - x < -65, a.soraTarget)
    const z = a.variant || 0
    c.save()
    c.globalAlpha = d < 0 ? ease((d + 420) / 180) : 1 - ease((d - 110) / 270)
    if (k === 2 && z === 4 && a.skill && a.target >= 3) {
      // Meteor strikes the actual event targets together. Rune changes tint the trail.
      const tint = ['#ffce87', '#ff8042', '#65dcff', '#bba2ff'][a.element ?? 1] || gold
      const targets = a.targets?.length ? a.targets : [[tx, ty]]
      const size = targets.length > 3 ? 0.7 : 1
      // The page releases runes. The star gathers overhead and drops on cue.
      if(d>=-500 && d<-65){
        const f=clamp((d+500)/435)
        c.save()
        c.globalAlpha*=sin(PI*f)
        for(let n=0;n<7;n++){
          const angle=n*TAU/7+f*2.7
          const u=x+21*cos(angle),v=y-27+6*sin(angle)-f*7
          const ink=n%2?'#ffe8a2':'#6ae7f6'
          const dx=1.35*cos(angle),dy=1.35*sin(angle)
          streak(u-dx,v-dy,u+dy,v-dx,.32,ink)
          streak(u+dy,v-dx,u+dx,v+dy,.32,ink)
          if(n%2) streak(u+dx,v+dy,u-dy,v+dx,.3,ink)
          flare(u-dx,v-dy,.95,ink)
        }
        c.restore()
      }
      if(d>=-390 && d<0){
        const gather=clamp((d+390)/195)
        const flight=clamp((d+195)/195)
        const sky=26
        const mx=tx-4*(1-flight),my=mix(sky,ty,flight**1.65)
        const angle=.2+gather*PI*.94+flight*.52
        const radius=1+gather*11
        if(flight>0){
          for(let n=-1;n<=1;n++){
            const len=(my-sky)*(.86-.22*abs(n))
            streak(mx+n*4-len*.09,my-len,mx+n*2,my,1.3,tint)
            streak(mx+n*3-len*.05,my-len*.78,mx+n*2,my,.65,'#ffe9ab')
          }
        }else{
          ring(mx,my,4+gather*10,.34,'#7deff9',.5)
          for(let n=0;n<6;n++){
            const theta=angle+n*TAU/6
            flare(mx+cos(theta)*radius*1.35,my+sin(theta)*radius*.85,1.4,'#fff3b7')
          }
        }
        for(const [ratio,color] of [[1,tint],[.81,'#ffda62'],[.53,'#fffdeb']]){
          const points=Array.from({length:8},(_,i)=>{
            const r=radius*ratio*(i%2 ? .32 : 1),theta=angle+i*PI/4
            return [mx+r*cos(theta),my+r*sin(theta)]
          })
          poly(color,...points)
        }
      } else if(d>=0 && d<210) {
        const u=ease(d/210)
        for(let j=0;j<9;j++){
          const angle=j*TAU/9+.18
          const r=4+u*(j%2?12:18)
          const dx=cos(angle),dy=sin(angle)
          const px=tx+r*dx,py=ty+r*dy+u*u*4
          const w=(1-u)*1.8
          poly(j%2?tint:'#ffeaa1',[px+dx*2*w,py+dy*2*w],[px-dy*w,py+dx*w],
            [px-2*dx*w,py-2*dy*w],[px+dy*w,py-dx*w])
        }
      }
      for (const [ex, ey] of targets) {
        if (d < 0 && d >= -330) {
          const u = clamp((d + 330) / 330)
          ring(ex, ey + 10, 8 - 3 * u, 0.24, tint, 0.55)
        } else if (d >= 0 && d < 285) {
          const u = ease(d / 285)
          c.save()
          c.globalAlpha *= 1 - u
          ring(ex, ey + 10, (5 + u * 9) * size, 0.3, tint, 1)
          flare(ex, ey, (1 - u) * size * 10, tint)
          flare(ex, ey, (1 - u) * size * 5, '#fff2b5')
          for (let m = -1; m <= 1; m++)
            box(ex + m * u * 9, ey + 6 - u * (10 + 5 * cos(ex + m)), 0.8, 1.4, tint)
          c.restore()
        }
      }
      c.restore()
      return
    }
    if (k === 1 && a.target >= 3) {
      const rain = a.skill && z === 2
      const glow = z === 5 ? '#95d8ff' : z === 4 ? '#ffb678' : '#63ffc5'
      const targets = a.targets?.length ? a.targets : [[tx, ty]]
      if (rain && d >= -350 && d < -140) {
        const u = ease((d + 350) / 210)
        for (let m = 0; m < 3; m++)
          streak(
            x + 12 + u * (32 + 8 * m),
            y - 36 - u * 41,
            x + 16 + u * (32 + 8 * m),
            y - 42 - u * 41,
            1,
            glow,
          )
      }
      for (const [ex, ey] of targets) {
        const total = rain ? 3 : a.skill && z === 0 ? 3 : 1
        for (let m = 0; m < total; m++) {
          const dt = d + (total - 1 - m) * 31
          const duration = rain ? 195 : 155
          if (dt < -duration || dt > 10) continue
          const r = clamp((dt + duration) / duration)
          const dx = rain ? ex - 23 + m * 5 : x + 16,
            dy = rain ? 14 : y - 24
          const u = mix(dx, ex, r),
            v = mix(dy, ey, r) - sin(PI * r) * (rain ? 0 : 2 + m * 3)
          const angle = Math.atan2(ey - dy, ex - dx)
          for (let part = 0; part < 4; part++) {
            c.globalAlpha = 0.75 - part * 0.17
            streak(
              u,
              v,
              u - cos(angle) * (10 + part * 5),
              v - sin(angle) * (10 + part * 5),
              0.4 + part * 0.22,
              glow,
            )
          }
          c.globalAlpha = 1
          cut(u, v, 8, angle, white)
          flare(u, v, 1.5, glow)
        }
      }
      if (a.skill && d > 0 && d < 220) ring(tx, ty, 4 + q * 19, 0.72, glow, 1 - q)
      c.restore()
      return
    }
    if (k === 0 && a.skill) {
      if (z >= 3) {
        const tint = ['#87dfff', '#ffdb79', '#79ffcd'][z - 3]
        for (const i of a.allies) {
          const u = centers[i]
          ring(u, 98, 23, 0.2, tint, 1)
          if (z === 3) {
            ring(u, 66, 29, 1.14, tint, 1)
            arc(u, 66, 31, d * 0.006, 1.8, tint)
          } else {
            for (let j = 0; j < 7; j++) {
              const v = 97 - (((d + 550 + j * 141) * 0.08) % 65)
              const b = u + sin(j * 21) * 19
              streak(b, v, b, v + 7, 0.6, tint)
              flare(b, v, 2, tint)
            }
            if (z === 5) {
              const v = 63 - 18 * q
              streak(u, v - 10, u, v + 15, 2, tint)
              streak(u - 7, v, u + 7, v, 2, white)
            }
          }
        }
      } else if (z === 0) {
        const radius = 14 + q * 130
        ring(x + 13, 99, radius, 0.14, gold, 1.5)
        for (let j = 0; j < 15; j++) {
          const b = x + 11 + j * 8
          const rise = sin(PI * clamp((d - j * 10) / 220)) * (8 + (j % 4) * 4)
          if (rise > 0) poly(j % 2 ? gold : '#cf7638', [b, 102], [b + 6, 102 - rise], [b + 5, 102])
        }
      } else if (z === 1) {
        ring(x + 16, 73, 23, 0.98, '#89eaff', 1.4)
        for (let j = 0; j < 5; j++) streak(x - 14, 52 + j * 10, x - 46 * p, 55 + j * 10, 0.85, gold)
      } else {
        for (let j = 0; j < 3; j++) {
          const f = clamp((d + 120 - j * 67) / 134)
          if (f > 0 && f < 1)
            cut(tx, ty + j * 6 - 6, 34 * sin(f * PI), j === 1 ? -0.85 : 0.85, j === 1 ? white : gold)
        }
      }
      c.restore()
      return
    }
    const ox = tx - 235,
      oy = ty - 75
    if (a.skill && a.target < 3) {
      for (let j = 0; j < 5; j++) {
        const b = tx + sin(j * 3) * 14
        flare(b, ty + 22 - (((d + 540) * 0.067 + 11 * j) % 50), 3, col)
      }
      ring(tx, ty + 27, 21, 0.26, col, 1.7)
      ring(tx, ty, 24, 0.98, col, 0.8)
      c.restore()
      return
    }
    if (a.skill && d >= -460 && d < 390) {
      c.save()
      c.translate(ox * step, oy * step)
      const style = [
        [6, 0, 8, 0, 0, 0],
        [1, 1, 1, 1, 1, 1],
        [2, 2, 6, 8, 2, 5],
        [3, 8, 3, 3, 8, 3],
        [4, 7, 4, 4, 5, 4],
        [5, 5, 5, 7, 5, 4],
        [6, 4, 6, 4, 0, 6],
        [7, 0, 7, 7, 6, 7],
        [8, 8, 8, 1, 8, 8],
        [9, 4, 0, 9, 5, 9],
      ][k][z]
      spellArt(style, d, x - ox, y - oy, col, forms[a.actor])
      c.restore()
    }
    if (d < 0 && a.skill) {
      const r = 16 * (1 - p) + 5
      ring(x, y - 22, r, 0.9, col, 0.65)
      for (let m = 0; m < 9; m++) {
        const u = m * 2.4 + d * 0.007
        box(x + r * cos(u), y - 22 + r * sin(u), 1, 1.2, m % 2 ? white : col)
      }
    }
    if (k < 10 && closeRange(k)) {
      const tilt = [-0.9, 0, 0, 0, 0.45, 0, 1, 0, 1.5, -0.08][k] + 0.14 * z
      if (d >= -110 && d < 185) {
        if (k === 9 || k === 8) cut(tx, ty, 32 * (1 - q), tilt, col)
        else arc(tx - 12, ty, 18 + z, tilt - 2, 2.6 * ease((d + 110) / 150), col)
        if (k === 4 || k === 6) arc(tx + 7, ty, 14, tilt + 1.1, 2.1, col)
      }
    } else if (d >= -280 && d <= 40 && !a.skill) {
      const type = [0, 1, 2, 3, 0, 4, 0, 5, 0, 0][k]
      const r = ease((d + 290) / 290),
        n = 1 + (type === 1 || type === 10 || type === 5 ? 2 : 0)
      for (let m = 0; m < n; m++) {
        const lift = ([0, 12, 26, 10, -14, 18, 6, 19, 15, -9, 18, 4, 1][type] + (m - 1) * 8) * sin(PI * r)
        const u = mix(x, tx, r),
          v = mix(y - 23, ty, r) - lift
        const dir = tx < x ? -1 : 1
        if (type === 11) {
          for (let i = 0; i < 10; i++)
            streak(
              mix(x, tx, i / 10),
              mix(y - 23, ty, i / 10) + 3 * sin(i * 13 + p * 4),
              mix(x, tx, (i + 1) / 10),
              mix(y - 23, ty, (i + 1) / 10) + 3 * sin((i + 1) * 13 + p * 4),
              1,
              col,
            )
        } else if (type === 1 || type === 10 || type === 6) {
          cut(u, v, 9, 0.28 * (2 * r - 1) * dir, col)
          streak(u, v, u - dir * 12, v - 3 * r, 0.55, white)
        } else if (type === 4 || type === 9) {
          ring(u, v, 4, 0.95, col, 1.6)
          ring(u, v, 6, 0.35, white)
        } else if (type === 8) {
          for (let i = 0; i < 8; i++) box(u + i, v + sin(i + 4 * p) * 3, 2, 2, i % 2 ? white : col)
        } else if (type === 3 || type === 5) {
          for (let j = 0; j < 5; j++)
            flare(u + 3 * cos(p * 5 + j * 1.26), v + 3 * sin(p * 5 + j * 1.26), 2, col)
        } else {
          const b = type === 12 ? 14 : type === 7 ? 6 : 9
          poly(col, [u, v - b * 0.5], [u - dir * b * 2, v - 2], [u, v + b * 0.5], [u + dir * 4, v])
          flare(u, v, 5, white)
        }
      }
    }
    if (a.skill && d >= 0 && d < 310) {
      for (let m = 0; m < z + 1; m++) {
        const angle = (m * TAU) / (z + 1) + q * 1.6
        flare(tx + (10 + q * 10) * cos(angle), ty + 12 * sin(angle), 3 * (1 - q), col)
      }
    }
    c.restore()
  }
  function render(s) {
    const { heroes, ranks, hp, mobs, zone, boss, clock, actions, hits } = s
    const reduced = s.reduced === true
    c.save()
    s.paintHero = paintHero
    const gap = min(37, 106 / max(1, mobs.length - 1))
    const left = 286 - (mobs.length - 1) * gap
    const offset = Chibi.march(left, clock / 1000, boss, reduced)
    const spot = (j) => boss ? [255, 102] : [left + j * gap + offset, j % 2 ? 99 : 102]
    const kind = (j) => s.kind ?? (boss ? zone : (zone + (j % 3)) % 10)
    const closest = (list) => list.reduce((a, b) => (!a || abs(a.age) > abs(b.age) ? b : a), null)
    const cast = (i) => closest(actions.filter((a) => a.actor === i))
    const hurt = (i) =>
      hits.find(([age, target, n]) => target === i && n < 0 && age >= 0 && age < 240)?.[0] ?? 999
    const featured = closest(actions.filter((a) => a.skill && a.age >= -450 && a.age < 460))
    const activeSlots = [2, 1, 0].filter((i) => heroes[i] >= 0)
    for (let i = 0; i < 3; i++) {
      team[i] = max(0, heroes[i])
      if (heroes[i] >= 0) castArt.dress(heroes[i], s.palettes?.[i])
      forms[i] = ranks[i]
      names[i] = roster[team[i]]
      accent[i] = colorsByHero[team[i]]
      centers[i] =
        activeSlots.length === 3
          ? [155, 92, 31][i]
          : activeSlots.length === 2
            ? ([69, 140][activeSlots.indexOf(i)] ?? 98)
            : 94
    }
    const lift = (j) => Chibi.flightHeight(kind(j), clock, j, reduced) * 126 / 200
    const actorSpot = (i) => {
      if (i < 3) return [centers[i], 102]
      const [x, y] = spot(i - 3)
      return [x, y - lift(i - 3)]
    }
    const anchor = (i) => {
      const [x, y] = actorSpot(i)
      return [x, y - (i < 3 ? 15 : boss ? 28 : 14)]
    }
    c.save()
    c.imageSmoothingEnabled = false
    const contacts = hits.map(([age, target, value, src]) => [
      -age / 1000, null, null, null, src, [[target, value]], cast(src)?.skill,
    ])
    BattleWorld.draw(fieldPen, zone, performance.now(), reduced, contacts, 0,
      Array.from({length: 3 + mobs.length}, (_, i) => actorSpot(i)), heroes)
    c.drawImage(field, 0, 0)
    c.restore()
    const mobAnchors = []
    const effects = [],
      front = []
    c.save()
    c.imageSmoothingEnabled = false
    c.beginPath()
    c.rect(0, 13 * step, canvas.width, 93 * step)
    c.clip()
    mobs.forEach((life, j) => {
      const i = j + 3,
        k = kind(j),
        a = cast(i),
        d = a?.age ?? 999,
        hit = hurt(i)
      if (!life && hit >= 220) return
      const [x, y] = spot(j)
      const scale = boss ? 1.32 : 0.58
      const color = schemes[k][4]
      const wind = ease((d + 300) / 185) * (1 - ease((d + 120) / 89))
      const go = ease((d + 120) / 110) * (1 - ease((d - 55) / 240))
      const push = 1 - ease(hit / 238)
      const up = lift(j)
      const dash =
        a && a.target < 3 && [0, 4, 6, 7, 8, 13, 14].includes(k)
          ? max(0, x - centers[a.target] - (boss ? 52 : 29)) * go
          : 0
      const u =
        x -
        dash +
        scale * (4 * wind - go * [11, 4, 5, 7, 10, 6, 9, 13, 8, 9, 5, 4, 6, 10, 4, 8][k] + push * 5)
      const ground = dash > 0 ? y + go * (102 - y) : y
      const v = ground - up - scale * (go * (up ? 9 : 3) + push * 3)
      mobAnchors[i] = [u, v - (boss ? 28 : 14)]
      c.save()
      if (!life) c.globalAlpha = push
      Chibi.monster(c, k, d, hit, clock, j, u, (v + up) * yRatio, boss, offset, reduced, -1)
      c.restore()
      const bar = min(16, gap - 3)
      if (!boss && life && life < 1) meter(u - bar / 2, ground + 1, bar, life, '#ff7976', 0.88)
      if (a && life) effects.push([k + 10, { ...a, soraTarget: team[a.target] === 2 }, u, v + (boss ? 0 : 8), ...anchor(a.target), color])
    })
    for (const i of activeSlots) {
      const h = team[i],
        a = cast(i),
        d = a?.age ?? 900,
        hit = hurt(i)
      if (!hp[i] && hit >= 220) continue
      const targetPoint = h === 2 && a?.variant === 4 ? id => mobAnchors[id] || anchor(id) : anchor
      const [tx, ty] = targetPoint(a?.target ?? 3)
      const home = centers[i],
        col = accent[i],
        melee = closeRange(h) && a?.target >= 3
      castArt.actor(
        c,
        h,
        i,
        a && { ...a, targets: a.targets?.map(targetPoint) },
        hit,
        s,
        tx,
        ty,
        home,
        col,
        melee,
        step,
        activeSlots,
        effects,
        front,
      )
    }
    for (const draw of front) draw()
    if (!reduced) for (const fxArgs of effects) castFX(...fxArgs)
    const seen = new Set()
    const meteors = actions.filter(a => heroes[a.actor] === 2 && a.variant === 4 && a.skill)
    // Display the newest damage when multiple heroes hit one target in quick succession.
    for (const [age, i, n, actor, crit] of [...hits].reverse()) {
      if (age < 0 || age > 430 || seen.has(i)) continue
      seen.add(i)
      const meteor = meteors.some(a => a.actor === actor && a.age === age && i >= 3)
      const [x, y] = (meteor && mobAnchors[i]) || anchor(i)
      const strong = crit || actions.some((a) => a.actor === actor && a.skill && abs(a.age - age) < 20)
      const col = n > 0 ? '#62ffa3' : actor < 3 ? accent[actor] : schemes[kind(actor - 3)]?.[4] || gold
      const group = i >= 3 && hits.filter(v => v[0] === age && v[3] === actor && v[2] < 0).length >= 3
      // Meteor already has its own contact flash at each target.
      const soraHit = i < 3 && heroes[i] === 2
      if (n < 0 && !reduced && !meteor)
        burst(x + (soraHit ? 6 : 0), y, age, col, strong && !group, i < 3 ? PI - 0.36 : -0.42, soraHit)
      if (n > 0 && !reduced) {
        ring(x, y + 24, 12 + age / 22, 0.26, col, 1)
        for (let j = 0; j < 5; j++) flare(x + sin(j * 5) * 12, y + 18 - ((age / 8 + j * 11) % 33), 2, col)
      }
      const total = hits.filter((v) => v[0] === age && v[1] === i).reduce((sum, v) => sum + v[2], 0)
      const size = ((strong ? 6.4 : 4.9) + 1.6 * (1 - ease(age / 150))) * (group ? 0.76 : 1)
      const str = total > 0 ? '+' + total : total ? (crit ? '✦ ' : '') + abs(total) : 'MISS'
      c.save()
      c.globalAlpha = 1 - ease((age - 255) / 175)
      const altitude = soraHit && castArt ? castArt.altitude(2,cast(i),s) : 0
      const v = max(20, y - altitude - (i < 3 || boss ? 29 : 12) - (reduced ? 0 : 12 * ease(age / 280)))
      const tint = total > 0 ? '#78ffad' : crit ? '#ffe271' : i < 3 ? '#ff9884' : white
      PixelHUD.floating(c, str, x * step, v * step, step * size / 7, tint, group ? gap * step - 4 : 300)
      c.restore()
    }
    c.restore()
    c.restore()
    PixelHUD.draw(c, s, featured, names, places[zone])
  }
  window.renderGame = (state) => {
    if (state.wardrobeLeft) return bramHD.wardrobe(state)
    if (state.demo) {
      team.splice(0, 3, 9, 4, 7)
      forms.fill(4)
      centers.splice(0, 3, 169, 96, 31)
      names[3] = 'Gấu Thủ Lĩnh'
      team.forEach((h, i) => {
        names[i] = roster[h]
        accent[i] = colorsByHero[h]
      })
      beats.splice(0, 3, ...originalBeats)
      time = state.time
      draw()
    } else render(state)
    return canvas.toDataURL('image/png').split(',')[1]
  }
}

async function run() {
  const browser = await chromium.launch({ channel: 'chrome', args: ['--disable-background-networking'] })
  try {
    const page = await browser.newPage({
      viewport: { width: 1560, height: 980 },
      reducedMotion: 'no-preference',
    })
    await page.route(/^https?:/, (r) => r.abort())
    await page.goto(pathToFileURL(process.argv[2]).href)
    await page.addScriptTag({ path: require('node:path').join(__dirname, 'arena-art.js') })
    const path = require('node:path')
    await page.addScriptTag({ path: path.join(__dirname, 'bram-hd.js') })
    const atlas = require('node:fs').readFileSync(path.join(__dirname, 'data/bram-vanguard.png'))
    await page.evaluate((url) => window.loadBram(url), 'data:image/png;base64,' + atlas.toString('base64'))
    await page.addScriptTag({ path: path.join(__dirname, 'sprites.js') })
    await page.addScriptTag({ path: path.join(__dirname, 'cast.js') })
    await page.addScriptTag({ path: path.join(__dirname, 'pixel-hud.js') })
    for (const file of ['world.js', 'chibi.js'])
      await page.addScriptTag({ path: path.join(__dirname, '..', 'mobile', 'src', file) })
    const maps = ['bram', 'iris', 'dusk', 'dawn', 'wild', 'night', 'lords', 'myth', 'sora'].map(
      (name) =>
        'data:image/png;base64,' +
        require('node:fs')
          .readFileSync(path.join(__dirname, 'data', 'cast-' + name + '.png'))
          .toString('base64'),
    )
    await page.evaluate((urls) => window.loadCast(urls), maps)
    await page.evaluate(install)
    for await (const line of readline.createInterface({ input: process.stdin })) {
      const image = await page.evaluate((data) => window.renderGame(data), JSON.parse(line))
      if (!process.stdout.write(image + '\n'))
        await new Promise((resolve) => process.stdout.once('drain', resolve))
    }
  } finally {
    await browser.close()
  }
}
run().catch((err) => {
  console.error(err)
  process.exitCode = 1
})
