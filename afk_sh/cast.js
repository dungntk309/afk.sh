// Battle sprites share a 192 x 144 cell with the ground at (96,132).
window.loadCast = async function (urls) {
  const maps = await Promise.all(
    urls.map(async (url) => {
      const image = new Image()
      image.src = url
      await image.decode()
      return image
    }),
  )
  const fieldCast = maps.push(window.drawFieldCast()) - 1
  window.initCast(maps, fieldCast)
}

window.initCast = function (maps, fieldCast) {
  const { floor, round, min, max, sin, cos, PI } = Math
  const clamp = (x) => max(0, min(1, x))
  const smooth = (x) => clamp(x) ** 2 * (3 - 2 * clamp(x))
  const heights = [117, 98, 108, 102, 94, 111, 116, 90, 118, 124]
  const heads = [
    [81, 13, 30],
    [80, 30, 33],
    [81, 20, 33],
    [75, 28, 40],
    [85, 36, 38],
    [78, 20, 48],
    [73, 14, 46],
    [74, 41, 38],
    [78, 13, 42],
    [75, 9, 48],
  ]
  const clip = (sheet, col, row) => [maps[sheet], 192 * col, 144 * row, 192, 144]
  const scholar = document.createElement('canvas')
  scholar.width = 192
  scholar.height = 144
  // The codex opens on the left. A small guide star orbits the right hand.
  const palms = [
    [122, 56],
    [122, 50],
    [121, 38],
    [119, 28],
    [113, 21],
    [115, 19],
    [126, 28],
    [139, 48],
    [135, 69],
    [130, 74],
    [126, 72],
    [124, 69],
    [124, 65],
    [123, 62],
    [123, 60],
    [123, 58],
    [115, 49],
    [117, 56],
    [118, 65],
    [134, 50],
  ]
  const ascending = (a, s) =>
    !s.reduced && !(s.victory >= 100) && a?.target >= 3 && a.skill && a.variant === 4
  function altitude(h, a, s) {
    if (window.Sora || h !== 2 || !ascending(a, s)) return 0
    return 20 * smooth((a.age + 438) / 248) * (1 - smooth((a.age - 30) / 263))
  }
  function originalHero(h, a, hit, s, i) {
    const d = a?.age ?? 999,
      skill = !!a?.skill,
      victory = s.victory
    const clock = s.reduced ? 0 : s.clock
    const pain = hit < 152 && Math.abs(d) > 78
    if (h < 2) {
      let r = 0,
        f = floor(clock / 105) % 8
      if (victory >= 100) {
        r = 5
        f = min(7, floor((victory - 100) / 55))
      } else if (pain) {
        r = 3
        f = 1 + floor(hit / 56)
      } else if (h === 1) {
        const rain = skill && a.variant === 2
        if (rain && d >= -445 && d < 220) {
          r = 4
          f = d < -300 ? 0 : d < -230 ? 1 : d < -160 ? 2 : d < 10 ? 3 : d < 100 ? 6 : 7
        } else if (d >= -320 && d < 180) {
          r = 2
          f = d < -247 ? 0 : d < -182 ? 1 : d < -135 ? 2 : d < 10 ? 3 : d < 65 ? 4 : d < 111 ? 5 : 6
        }
      } else if (skill && a.variant === 0 && d >= -390 && d < 300) {
        r = 4
        f =
          d < -270
            ? 0
            : d < -170
              ? 1
              : d < -50
                ? 2
                : d < 42
                  ? 3
                  : d < 100
                    ? 4
                    : d < 160
                      ? 5
                      : d < 240
                        ? 6
                        : 7
      } else if (skill && [1, 3, 5].includes(a.variant) && d >= -320 && d < 260) {
        r = 1
        f = d < -230 ? 1 : d < 164 ? 4 : 1
      } else if (d >= -265 && d < 275) {
        r = 2
        f =
          d < -180
            ? 0
            : d < -109
              ? 1
              : d < -41
                ? 2
                : d < 10
                  ? 3
                  : d < 68
                    ? 4
                    : d < 136
                      ? 5
                      : d < 221
                        ? 6
                        : 7
      }
      if (r === 0 && h === 1 && d >= -422 && d < 0) {
        r = 1
        f = min(7, floor((d + 422) / 15))
      }
      if (r === 0 && h === 1 && d >= 180 && d < 246) {
        r = 2
        f = 7
      }
      return clip(h, f, r)
    }
    const pose = pain
      ? 3
      : victory >= 100
        ? 0
        : d >= -65 && d < 100
          ? 2
          : d >= -270 && d < 205
            ? 1
            : 0
    if (h === 2) {
      if (i === undefined) return clip(8, 0, 0)
      // Author the stance on sixteenths. Event timing remains tied to the hit.
      const tick = floor((clock * 16) / 1000)
      let id = tick % 16
      const casting = ascending(a, s)
      if (s.reduced) id = [0, 34, 35, 32][pose]
      else if (victory >= 100) id = 2
      else if (casting && d >= -500 && d < 499) id = 16 + floor(((d + 501) * 16) / 1000)
      else if (hit < 240) id = hit < 110 ? 32 : 33
      else if (d >= -250 && d < 180) id = d < -100 ? 34 : 35
      const pen = scholar.getContext('2d')
      scholar.pose = id
      pen.clearRect(0, 0, 192, 144)
      pen.drawImage(...clip(8, id % 4, floor(id / 4)), 0, 0, 192, 144)
      if (id < 18 || id >= 30) {
        const phase = (id * PI) / 8
        const [px, py] =
          id < 16 ? [123 + round(2 * sin(phase)), 56 + round(3 * cos(phase))] : palms[id - 16]
        const [spark] = maps[fieldCast].animate(
          0,
          px - 96 + round(3 * cos(phase)),
          131 - py + 12 + round(2 * sin(phase)),
          tick * 62.5,
          id === 17 ? 1 : 0,
        )
        pen.drawImage(spark, 0, 0)
      }
      return [scholar, 0, 0, 192, 144]
    }
    return clip(2 + floor((h - 2) / 4), pose, (h - 2) % 4)
  }
  // Recolour only the requested cell. Keep atlas pixels immutable and leave
  // outlines, warm skin tones and highlights intact across all animation poses.
  const dyes = new Map()
  const ramp = (n) =>
    n >= 232
      ? Array(3).fill(8 + (n - 232) * 10)
      : [36, 6, 1].map((d) => [0, 95, 135, 175, 215, 255][floor((n - 16) / d) % 6])
  function dress(h, palette) {
    if (!palette) return dyes.delete(h)
    const key = palette.join()
    if (dyes.get(h)?.key !== key) {
      dyes.set(h, { key, colors: palette.map(ramp), frames: new Map() })
    }
  }
  function hero(h, a, hit, s, i) {
    const frame = originalHero(h, a, hit, s, i)
    const dye = dyes.get(h)
    if (!dye) return frame
    const [map, u, v] = frame
    // Sora's codex and star share a dynamic canvas, so include the animation tick.
    const key =
      map === scholar ? 's' + scholar.pose + ':' + floor((s.clock * 16) / 1000) : u + ':' + v
    if (dye.frames.has(key)) return dye.frames.get(key)
    const tile = document.createElement('canvas')
    tile.width = 192
    tile.height = 144
    const pen = tile.getContext('2d', { willReadFrequently: true })
    pen.drawImage(...frame, 0, 0, 192, 144)
    const pixels = pen.getImageData(0, 0, 192, 144),
      data = pixels.data
    for (let j = 0; j < data.length; j += 4) {
      if (!data[j + 3]) continue
      const r = data[j],
        g = data[j + 1],
        b = data[j + 2],
        light = (max(r, g, b) + min(r, g, b)) / 510
      if (light < 0.11 || light > 0.93 || (r > g && g > b && g > r * 0.52 && r > 120)) continue
      const target = dye.colors[Number(r > g * 1.35 || g > b * 1.35)]
      const mix = min(0.87, (light - 0.11) * 6, (0.93 - light) * 6)
      for (let k = 0; k < 3; k++) {
        const tint =
          target[k] * min(1, light * 1.6) + (max(0, light - 0.625) * (255 - target[k])) / 0.375
        data[j + k] = round(data[j + k] * (1 - mix) + tint * mix)
      }
    }
    pen.putImageData(pixels, 0, 0)
    const result = [tile, 0, 0, 192, 144]
    if (dye.frames.size >= 48) dye.frames.delete(dye.frames.keys().next().value)
    dye.frames.set(key, result)
    return result
  }
  function portrait(c, h, x, y, w, l) {
    const [map, u, v] = hero(h, null, 999, { clock: 0 })
    const [a, b, d] = heads[h]
    c.imageSmoothingEnabled = false
    c.drawImage(map, u + a, v + b, d, round((d * 16) / 15), x, y, w, l)
  }
  function paint(c, frame, x, y, scale) {
    c.drawImage(
      ...frame,
      round(x - 96 * scale),
      round(y - 132 * scale),
      round(192 * scale),
      round(144 * scale),
    )
  }
  // Logical battle pixels, with age zero at the simulation's contact tick.
  function bramFX(c, a, x, y, tx, ty, allies, step) {
    const d = a.age, z = a.variant || 0
    if (d < -400 || d >= 560) return
    // The cast owns the element even if a reaction replaces its combat label.
    const palette = z < 3 && [
      null,
      ['#ff5426', '#ffcd47', '#c52a42'],
      ['#3bcfff', '#bbffff', '#3951bd'],
      ['#aa71ff', '#fff998', '#6336d7'],
    ][a.element]
    const [gold, light, edge] = palette || ['#ffb53e', '#fff3a8']
    const ice = palette ? gold : '#56caff', white = '#fffef1'
    const q = clamp(d / 360), charge = smooth((d + 320) / 300)
    c.save()
    c.globalAlpha = charge * (1 - smooth((d - 200) / 340))
    function pixel(u, v, ink, w = 1, h = w) {
      c.fillStyle = ink
      c.fillRect(round(u) * step, round(v) * step, max(1, round(w)) * step, max(1, round(h)) * step)
    }
    function line(u, v, b, e, ink, w = 1) {
      const n = max(1, Math.ceil(max(Math.abs(b - u), Math.abs(e - v))))
      for (let j = 0; j <= n; j++) pixel(u + (b - u) * j / n, v + (e - v) * j / n, ink, w)
    }
    function arc(u, v, rx, ry, start, span, ink) {
      const n = max(1, Math.ceil(max(rx, ry) * span))
      for (let j = 0; j <= n; j++) {
        const angle = start + span * j / n
        pixel(u + rx * cos(angle), v + ry * sin(angle), ink)
      }
    }
    function spark(u, v, ink, r) {
      pixel(u - r, v, ink, 2 * r + 1, 1)
      pixel(u, v - r, ink, 1, 2 * r + 1)
      pixel(u, v, white)
    }
    const foot = y - 1
    function impact(u, v, elapsed, index = 0) {
      if (elapsed < 0 || elapsed >= 380) return
      const t = elapsed / 380, spread = Math.sqrt(t)
      const size = z === 0 ? (a.targets?.length > 5 ? .46 : .63) : 1
      const base = z === 0 ? foot : min(100, v + 11)
      if (a.element === 3) {
        // A forked leader, one shorter return stroke, then residual arcs.
        const pulse = elapsed < 90 ? 0 : 1
        if (elapsed < 155) {
          let px = u, py = v
          for (let j = 1; j <= 7; j++) {
            const offset = [0, 6, -3, 8, 2, 11, -4, 1][j]
            const bx = u + ((index % 2 ? -1 : 1) * offset + (index % 3 - 1) * j + pulse * sin(j) * 7) * size
            const by = v - j * (pulse ? 5 : 8) * size
            line(px - 1, py, bx - 1, by, edge, 3)
            line(px, py, bx, by, white)
            if (j === 3 || j === 5) {
              const end = bx + (j === 3 ? -17 : 16) * size
              line(bx, by, end, by - 5, gold)
              line(end, by - 5, end - 3, by - 13, light)
            }
            px = bx
            py = by
          }
        }
        for (const side of [-1, 1]) {
          const b = u + side * spread * 29 * size
          line(b, v, b - side * 5, v - 7, gold)
          line(b - side * 5, v - 7, b + side * 2, v - 5, light)
          line(b + side * 2, v - 5, b - side, v - 12 + 6 * t, gold)
        }
      } else {
        for (let j = -2; j <= 2; j++) {
          if (a.element === 2 && !j) continue
          const x0 = u + j * size * (7 + 4 * spread)
          const peak = (j ? 32 - 5 * Math.abs(j) : 15) * size
          if (a.element === 1) {
            const h = peak * (1 - t) * (.95 + .25 * sin(12 * t + j * 4 + index))
            for (let k = 0; k < h; k++) {
              const r = k / h, w = Math.ceil(5 * size * (1 - r))
              const b = x0 + r * (2 * j + 3 * sin(7 * r - 13 * t + j))
              const y0 = base - k - t * (14 + 3 * j)
              pixel(b - w, y0, r > .76 ? edge : gold, w * 2, 1)
              if (r < .65) pixel(b - w / 2, y0, r < .29 ? white : light, w, 1)
            }
          } else {
            const h = peak * (.35 + .65 * smooth(elapsed / 75)) * (1 - smooth((elapsed - 150) / 150))
            for (let k = 0; k < h; k++) {
              const r = k / h, w = Math.ceil(3 * size * min(1, (1 - r) * 2.6))
              const b = x0 + j * k * .24
              pixel(b - w, base - k, edge, w * 2, 1)
              pixel(b - w, base - k, r > .62 ? light : gold, w, 1)
              pixel(b - w, base - k, white)
            }
          }
        }
      }
      for (let j = 0; j < 8; j++) {
        const b = u + (j % 2 ? -1 : 1) * (6 + spread * (12 + j * 3)) * size
        const h = (16 + (j * 13) % 26) * size
        const y0 = v - h * (a.element === 1 ? spread : 3 * t * (1 - t))
        if (j % 3) pixel(b, y0, j % 2 ? gold : light, 1, 2)
        else spark(b, y0, light, 1)
      }
    }
    if (palette) {
      if (z === 0) {
        const targets = a.targets?.length ? a.targets : [[tx, ty]]
        targets.forEach(([u, v], i) => impact(u, v, d, i))
      } else impact(tx, ty, d)
    } else if (z === 0) {
      for (const [u] of a.targets?.length ? a.targets : [[tx, ty]]) window.Bram.accent(c, step, z, d, u, foot)
    } else if(z<3)window.Bram.accent(c,step,z,d-(z===2?85:0),tx-(z===1?5:0),ty+(z===1?4:0))
    else for(const [u,b,rev] of allies)window.Bram.accent(c,step,z===5&&!rev?'partyHeal':z,d,u,b-15)
    if (z === 0) {
      const reach = d < 0 ? 12 - 7 * charge : 9 + 21 * Math.sqrt(q)
      arc(x, foot, reach, 3, 0, 2 * PI, light)
      if (!palette && d >= 0) for (const [u, v] of a.targets?.length ? a.targets : [[tx, ty]]) {
        // Split basalt facets erupt together, then the fragments fall.
        for (let j = -1; j <= 1; j++) {
          const h = (j ? 7 : 12) * smooth((d + 25) / 95) * (1 - smooth((d - 95) / 195))
          for (let k = 0; k < h; k++) {
            const b = u + j * (7 + k * 0.42)
            const w = Math.ceil(4 * (1 - k / h))
            pixel(b - w, foot - k, '#563958', w * 2, 1)
            pixel(b - w, foot - k, '#bc7040', w, 1)
            pixel(b - w, foot - k, k > h - 3 ? light : gold)
          }
          const angle = d / 85 + j * 2 * PI / 3
          spark(u + 9 * cos(angle), v - 14 + 2 * sin(angle), light, 1)
          for (const side of [-1, 1])
            pixel(u + side * (4 + (13 + j * 4) * q), foot - 2 - (18 + j * 6) * 4 * q * (1 - q), gold, 2)
        }
      }
    } else if (z === 1) {
      const b = d < 0 ? x + 6 + 8 * smooth((d + 150) / 150) : tx - 18 + 5 * smooth(q)
      const v = d < 0 ? foot - 12 : ty + 4
      if (d < 80) for (let j = -2; j <= 2; j++)
        pixel(x - 12 - 26 * charge + j * j * 3, foot - 10 + j * 3, j ? ice : white, 22 * charge * (1 - smooth(d / 100)), 1)
      for (let j = 0; j < 3; j++)
        arc(b, v, 12 + j + q * 4, 15 + q * 6, -1.42, 2.84, [ice, white, gold][j])
      if (d >= 0) for (let j = -2; j <= 2; j++)
        line(tx + q * 19, v + j * q * 12, tx + q * 19 + 6, v + j * (q * 12 + 3), light)
    } else if (z === 2) {
      for (let j = 0; j < 3; j++) {
        const f = (d + 135 - 88 * j) / 185
        if (f < 0 || f >= 1) continue
        const angle = [0.76, -0.76, 0.08][j]
        for (let k = -37; k <= 37; k++) {
          const t = (k + 37) / 74
          if (t > f * 2.2 || t < f * 1.8 - 0.86) continue
          const u = tx + k * cos(angle), v = ty + k * sin(angle) + k * k / 380
          const w = (1 - k * k / 1369) * (j === 2 ? 7 : 4)
          if(v>101)continue
          pixel(u, v - w / 2, gold, 1, w + 1)
          pixel(u, v, j === 1 ? white : light, 1, w / 2)
        }
      }
    } else for (const [u, floorY, revived] of allies) {
      const tint = z === 3 ? ice : z === 4 ? gold : '#52ffc0'
      const r = 5 + 14 * charge + 3 * q
      arc(u, floorY - 2, r, 3, 0, PI * 2, tint)
      if (z === 3) {
        const v = floorY - 15
        arc(u, v, r, r, -PI * charge, 2 * PI * charge, ice)
        for (const side of [-1, 1]) {
          const angle = side * PI / 2 + d / 180
          arc(u, v, r + 1, r + 1, angle, 1.1, white)
          spark(u + r * cos(angle), v + r * sin(angle), white, 2)
        }
      } else {
        const v = floorY - 32 - charge * 6 - q * 10
        if (z === 4) {
          // Gilded sword and ascending hilt.
          for (let j = 0; j < 12; j++)
            pixel(u - min(2, j), v - 11 + j, gold, min(5, 1 + j * 2), 1)
          pixel(u, v - 10, white, 1, 11)
          pixel(u - 5, v, light, 11, 2)
          pixel(u, v + 2, gold, 1, 4)
        } else {
          if (revived && d >= 0) {
            for (const side of [-1, 1])
              pixel(u + side * 10, floorY - 38 * q - 4, light, 2, 10 * (1 - q))
          }
          spark(u, v, tint, 4)
        }
        for (let j = 0; j < 4; j++)
          spark(u + (j % 2 ? 1 : -1) * (11 + j), floorY - 4 - ((d + 320 + 83 * j) % 320) / 11, '#65ffb6', 2)
      }
    }
    c.restore()
  }
  function actor(c, h, i, a, hit, s, tx, ty, home, col, melee, step, allies, fx, front) {
    const d = a?.age ?? 999,
      skill = !!a?.skill,
      level = s.ranks[i],
      t = s.clock
    const block = h <= 3 ? s.triggers?.find(([age, kind, slot]) =>
      slot === i && kind === 'block' && age >= -360 && age < 410)?.[0] : null
    const dead = !s.hp[i]
    const react = h === 0 && (dead || hit < 240 || (block != null && block < 240))
    const active = !react && melee && !(h === 0 && skill && (a.variant === 0 || a.variant >= 3))
    const push = s.reduced || h === 0 ? 0 : 1 - smooth(hit / 200)
    const wind = smooth((d + 315) / 108) * (1 - smooth((d + 187) / 110))
    const depart = active ? smooth((d + 195) / 175) * (1 - smooth((d - 64) / 240)) : 0
    const gap = [32, 0, 0, 0, 22, 0, 25, 0, 30, 30][h]
    const travel = depart * max(0, tx - home - gap)
    const channeling = !window.Sora && h === 2 && ascending(a, s)
    const drift = channeling ? 1.5 * smooth((d + 430) / 245) * (1 - smooth((d - 45) / 235)) : 0
    const x = home + drift + travel - 4 * push - wind * (active ? 3 : 1)
    const ground = 102 - depart * max(0, 75 - ty)
    const stomp = h === 0 && skill && a.variant === 0 && !s.reduced
      ? 6 * smooth((d + 260) / 155) * (1 - smooth((d + 105) / 105)) : 0
    const leap = stomp + sin(PI * depart) * [2, 0, 0, 0, 6, 0, 4, 0, 10, 2][h]
    const air = h === 8 || h === 5
    const hover = air ? 4 + (s.reduced ? 0 : 1.3 * sin(t * 0.005 + i)) : 0
    const arc = altitude(h, a, s) / 20
    const y = ground - leap - hover - arc * 20
    if (s.actorAnchors) s.actorAnchors[i] = [x, y - 15]
    const frame = s.paintHero ? null : hero(h, a, hit, s, i)
    const draw = () => {
      c.save()
      c.imageSmoothingEnabled = false
      const X = round(x * step),
        Y = round(y * step)
      if (!s.paintHero) {
        const combat = h === 1 && (dyes.has(h) ? originalHero(h, a, hit, s, i)[2] : frame[2]) !== 0
        const shadow = combat ? 80 : air ? 40 : active && depart > 0.4 ? 85 : 55
        c.fillStyle = '#05081bbd'
        c.beginPath()
        c.ellipse(X, ground * step - 4, shadow * (1 - 0.34 * arc), 8 - 3 * arc, 0, 0, PI * 2)
        c.fill()
      }
      if (h !== 0 && s.victory >= 0 && !s.reduced && s.hp[i]) {
        c.save()
        for (let j = 0; j < 14; j++) {
          const phase = clamp((s.victory - (j % 5) * 42) / 550)
          c.globalAlpha = sin(PI * phase)
          c.fillStyle = j % 2 ? col : '#ffe68c'
          const u = X + round(88 * sin(j * 11 + phase))
          const v = Y - round(phase * (150 + (j % 4) * 42))
          c.fillRect(u - 4, v, 10, 2)
          c.fillRect(u, v - 4, 2, 10)
        }
        c.restore()
      }
      if (level > 0) {
        c.save()
        c.globalAlpha = 0.22 + 0.1 * level
        c.strokeStyle = col
        c.lineWidth = 2
        for (let j = 0; j < level; j++) {
          const start = (j * 2 * PI) / level + (s.reduced ? 0 : t * 0.0008)
          c.beginPath()
          c.arc(X, Y - heights[h], 74 + level * 4, start, start + 3.6 / level)
          c.stroke()
          c.fillStyle = col
          c.fillRect(
            X + cos(start) * (74 + level * 4) - 3,
            Y - heights[h] + sin(start) * (74 + level * 4) - 3,
            6,
            6,
          )
        }
        c.restore()
      }
      if (s.paintHero) {
        const death = s.deaths?.[i] ?? hit
        c.globalAlpha = !dead ? 1 : h <= 3 ? 1 - smooth((death - 1200) / 300) : 1 - smooth(hit / 220)
        const info = h <= 3 ? {
          action: a, dead, death, block: block ?? -999, victory: s.victory,
          run: active && !s.reduced && d >= -190 && d < -95 && travel > 2,
        } : null
        s.paintHero(c, h, d, hit, t, X, Y, ground * step, s.reduced, dyes.get(h)?.colors, h === 0 && skill, info)
        c.restore()
        return
      }
      if (!s.reduced && travel > 0 && d > -160 && d < 44) {
        for (let j = 3; j > 0; j--) {
          c.globalAlpha = 0.26 / j
          paint(c, frame, X - j * 32, Y, 2)
        }
      }
      c.globalAlpha = s.hp[i] ? 1 : 1 - smooth(hit / 220)
      if (hit < 75 && !s.reduced) c.filter = 'brightness(165%)'
      paint(c, frame, X, Y, 2)
      c.restore()
    }
    if (active || skill) front.push(draw)
    else draw()
    if (s.paintHero && (h === 2 || h === 3)) {
      if (a && !dead && !s.reduced) {
        const art = h === 2 ? window.Sora : window.Elin
        if (art) front.push(() => art.effects(c,a,x,y,tx,ty,step,s.actorAnchors))
      }
      return
    }
    if (a && !(h === 0 && dead) && !(h === 1 && s.iris)) fx.push([h, { ...a, allies }, x, y - 1, tx, ty, col])
  }
  function monster(c, k, d, hit, clock, j, x, y, boss, twoRows, rear, step, low) {
    const flying = [4, 5, 7, 11, 12, 13].includes(k)
    const flap = flying && !low && floor(clock / 205 + j) % 3 === 1
    const pose =
      hit < 142 && Math.abs(d) > 65
        ? 3
        : d >= -80 && d < 100
          ? 2
          : (d >= -300 && d < 210) || flap
            ? 1
            : 0
    const frame =
      k <= 2
        ? low
          ? clip(fieldCast, pose, k + 1)
          : maps[fieldCast].animate(k + 1, pose, clock + j * 417)
        : clip(4 + floor(k / 4), pose, k % 4)
    const scale =
      k <= 2
        ? boss
          ? [4.8, 4.5, 3.9][k]
          : twoRows
            ? 2
            : 2.65
        : boss
          ? 2.28
          : twoRows
            ? rear
              ? 0.81
              : 0.86
            : 1.12
    paint(c, frame, round(x * step), round(y * step), scale)
  }
  window.pixelCast = { ramp, dress, hero, bramFX, actor, monster, portrait, heights, altitude, dye: (h) => dyes.get(h)?.colors }
}
