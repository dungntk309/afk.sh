  function bramFX(c, a, x, y, tx, ty, allies, step) {
    const d = a.age, z = a.variant || 0
    if (d < -400 || d >= 560) return
    const gold = '#ffb53e', light = '#fff3a8', ice = '#56caff', white = '#fffef1'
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
    if (z === 0) {
      const reach = d < 0 ? 12 - 7 * charge : 9 + 21 * Math.sqrt(q)
      arc(x, foot, reach, 3, 0, 2 * PI, light)
      if (d >= 0) for (const [u, v] of a.targets?.length ? a.targets : [[tx, ty]]) {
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
      const b = d < 0 ? x + 6 : x + 3 + 8 * smooth(q)
      const v = foot - 12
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
        for (let k = -25; k <= 25; k++) {
          const t = (k + 25) / 50
          if (t > f * 2.2 || t < f * 1.8 - 0.86) continue
          const u = tx + k * cos(angle), v = ty + k * sin(angle) + k * k / 200
          const w = (1 - k * k / 625) * (j === 2 ? 5 : 3)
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
          if (revived && d >= 0) for (const side of [-1, 1]) for (let j = 0; j < 3; j++)
            line(u + side * 4, v + 2 + j * 2, u + side * (14 - j * 2), v - 4 + j * 4, j ? tint : white, 2)
        }
        for (let j = 0; j < 4; j++)
          spark(u + (j % 2 ? 1 : -1) * (11 + j), floorY - 4 - ((d + 320 + 83 * j) % 320) / 11, '#65ffb6', 2)
      }
    }
    c.restore()
  }
const {min,max,round,sin,cos,PI}=Math
const clamp=x=>min(1,max(0,x))
const smooth=x=>clamp(x)**2*(3-2*clamp(x))
module.exports=bramFX
