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
    if (h !== 2 || !ascending(a, s)) return 0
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
  function actor(c, h, i, a, hit, s, tx, ty, home, col, melee, step, allies, fx, front) {
    const d = a?.age ?? 999,
      skill = !!a?.skill,
      level = s.ranks[i],
      t = s.clock
    const active = melee && !(h === 0 && skill && a.variant >= 3)
    const push = s.reduced ? 0 : 1 - smooth(hit / 200)
    const wind = smooth((d + 315) / 108) * (1 - smooth((d + 187) / 110))
    const depart = active ? smooth((d + 195) / 175) * (1 - smooth((d - 64) / 240)) : 0
    const gap = [32, 0, 0, 0, 22, 0, 25, 0, 30, 30][h]
    const travel = depart * max(0, tx - home - gap)
    const channeling = h === 2 && ascending(a, s)
    const drift = channeling ? 1.5 * smooth((d + 430) / 245) * (1 - smooth((d - 45) / 235)) : 0
    const x = home + drift + travel - 4 * push - wind * (active ? 3 : 1)
    const ground = 102 - depart * max(0, 75 - ty)
    const leap = sin(PI * depart) * [2, 0, 0, 0, 6, 0, 4, 0, 10, 2][h]
    const air = h === 8 || h === 5
    const hover = air ? 4 + (s.reduced ? 0 : 1.3 * sin(t * 0.005 + i)) : 0
    const arc = altitude(h, a, s) / 20
    const y = ground - leap - hover - arc * 20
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
      if (s.victory >= 0 && !s.reduced && s.hp[i]) {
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
        c.globalAlpha = s.hp[i] ? 1 : 1 - smooth(hit / 220)
        s.paintHero(c, h, d, hit, t, X, Y, ground * step, s.reduced, dyes.get(h)?.colors)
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
    if (a) fx.push([h, { ...a, allies }, x, y - 1, tx, ty, col])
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
  window.pixelCast = { dress, hero, actor, monster, portrait, heights, altitude, dye: (h) => dyes.get(h)?.colors }
}
