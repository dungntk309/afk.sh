// Art for the colour canvas. All geometry is authored on a small pixel lattice.
window.ArenaArt = (() => {
  const { sin, cos, PI, round, abs, min, max } = Math,
    tau = 2 * PI
  const ink = '#080e25',
    snow = '#fff4d7'
  const schemes = [
    ['#23275a', '#46569c', '#869fee', '#c8edff', '#ffb545'],
    ['#382346', '#753e54', '#bb7262', '#ffc786', '#ff632f'],
    ['#301e39', '#713945', '#c37043', '#ffe491', '#9bfa45'],
    ['#102758', '#105d91', '#19b9cc', '#bafff6', '#ff79d7'],
    ['#2b184f', '#673397', '#bb57cd', '#ffbbf2', '#ff5f8c'],
    ['#20163f', '#46328b', '#7766db', '#d3c0ff', '#61ffde'],
    ['#22295e', '#37529c', '#76b5f6', '#d4fcff', '#20eeff'],
    ['#42203e', '#8e3c41', '#de8035', '#ffebae', '#ffe96d'],
    ['#252650', '#41478b', '#81a8d2', '#defaff', '#40ebff'],
    ['#430e34', '#8e1732', '#dc4431', '#ffb24a', '#fff55d'],
    ['#390831', '#911e39', '#ef4a26', '#ffdf66', '#ffac37'],
    ['#182158', '#3b6cd0', '#7edcee', '#edffff', '#90faff'],
    ['#2c1454', '#5a388f', '#c277ef', '#f7caff', '#ffe73b'],
    ['#331c46', '#793962', '#b4828c', '#ffe898', '#ff414f'],
    ['#112d40', '#255663', '#508991', '#aafeee', '#19ffd9'],
    ['#142141', '#246257', '#4bba78', '#caffae', '#ffcc46'],
  ]
  const sprites = new Map()
  function sheet(w, h) {
    const s = document.createElement('canvas')
    s.width = w
    s.height = h
    return s
  }
  function beast(k, frame, pose) {
    const key = k * 100 + pose * 12 + frame
    if (sprites.has(key)) return sprites.get(key)
    const s = sheet(104, 96),
      b = s.getContext('2d', { willReadFrequently: true })
    const [deep, shade, base, rim, hot] = schemes[k]
    const t = (frame * tau) / 12,
      d = round(2 * sin(t)),
      flap = round(13 * cos(t))
    const drive = [0, -5, 11, 4, -2][pose],
      rise = [0, 4, -5, -2, 2][pose]
    function path(col, ...pts) {
      b.fillStyle = col
      b.beginPath()
      for (let i = 0; i < pts.length; i += 2) b.lineTo(round(pts[i]), round(pts[i + 1]))
      b.closePath()
      b.fill()
    }
    function line(col, w, ...pts) {
      b.beginPath()
      b.strokeStyle = col
      b.lineWidth = w
      b.lineJoin = 'bevel'
      for (let i = 0; i < pts.length; i += 2) b.lineTo(round(pts[i]), round(pts[i + 1]))
      b.stroke()
    }
    function oval(col, x, y, w, h = w) {
      b.fillStyle = col
      b.beginPath()
      b.ellipse(round(x), round(y), w, h, 0, 0, tau)
      b.fill()
    }
    function jewel(x, y, r, col = hot) {
      path(ink, x - r, y, x, y - r * 1.4, x + r, y, x, y + r * 1.4)
      path(col, x - r + 1, y, x, y - r, x + r - 1, y, x, y + r)
      path(snow, x - r * 0.55, y, x, y - r * 0.8, x, y + 0.5)
    }
    function thorn(x, y, u, v, r, col = base) {
      path(deep, x - r, y + 1, u, v, x + r, y)
      path(col, x - r + 1, y, u, v, x, y + 3)
      line(rim, 1.6, x - r + 1, y, u, v)
    }
    function claw(x, y, r) {
      oval(deep, x, y - 3, r + 1, 5)
      oval(base, x - 2, y - 5, r, 4)
      for (let i = -1; i <= 1; i++)
        path(rim, x + i * r * 0.6 - 2, y - 5, x + i * r * 0.6 - 5, y + 1, x + i * r * 0.6 + 1, y - 3)
    }
    function face(x, y, w) {
      path(ink, x - w, y - 6, x + w, y - 7, x + w - 3, y + 6, x, y + 10, x - w + 1, y + 4)
      for (let a of [-1, 1]) {
        const u = x + w * 0.58 * a
        path(hot, u - 5 * a, y + 2, u + 5 * a, y - 3, u + 3 * a, y + 2, u, y + 4)
        oval(snow, u, y + 1, 1.6)
      }
    }
    function wing(x, y, a, bat = false) {
      b.save()
      b.translate(x, y)
      b.scale(a, 1)
      const j = flap + drive * 0.5
      path(deep, 0, 0, 14, -17 - j * 0.6, 39, -24 - j, 36, 17 - j, 23, 11 - j * 0.3, 4, 16)
      if (bat) {
        for (let m = 0; m < 3; m++) {
          path(shade, 3, 3, 16, -14 - j * 0.6, 39 - m * 9, 14 - m * 3 - j * 0.5)
          line(base, 2, 16, -14 - j * 0.6, 39 - m * 9, 14 - m * 3 - j * 0.5)
        }
        path(base, 0, 0, 13, -20 - j * 0.6, 41, -26 - j, 15, -14 - j * 0.6)
        line(rim, 2, 0, -2, 13, -20 - j * 0.6, 40, -26 - j)
      } else
        for (let m = 0; m < 8; m++) {
          const v = 22 - m * 6 - j,
            u = 36 + 4 * sin(m * 0.53)
          path(m % 2 ? base : shade, 0, 0, 9, -8, u, v, 21, v + 11, 4, 13)
          line(rim, 2, 5, -3, u - 1, v)
        }
      b.restore()
    }
    function shell(x, y, r) {
      path(
        deep,
        x - r,
        y - 3,
        x - r * 0.45,
        y - r,
        x + r * 0.4,
        y - r,
        x + r,
        y,
        x + r * 0.5,
        y + r * 0.72,
        x,
        y + r,
        x - r * 0.8,
        y + r * 0.4,
      )
      path(shade, x - r, y - 3, x - r * 0.45, y - r, x + r * 0.4, y - r, x + r, y, x, y + r * 0.42)
      path(base, x - r, y - 3, x - r * 0.45, y - r, x + r * 0.4, y - r, x, y - 1)
      line(rim, 2, x - r, y - 3, x - r * 0.45, y - r, x + r * 0.4, y - r)
    }
    function plume(x, y, r, phase) {
      const wave = sin(phase + t) * r * 0.44
      path(
        shade,
        x - r,
        y,
        x - r * 0.6,
        y - r * 1.6,
        x,
        y - r * 1.1,
        x + wave,
        y - r * 2.9,
        x + r,
        y - r,
        x + r * 0.8,
        y,
      )
      path(base, x - r * 0.8, y, x + wave, y - 2 * r, x + r * 0.7, y)
      path(hot, x - r * 0.46, y, x + wave * 0.5, y - r, x + r * 0.4, y)
    }
    // Grounded silhouettes have independent foot plants and torso windup.
    if (k === 0 || k === 6 || k === 9) {
      const bear = k === 6,
        dragon = k === 9
      for (let a of [42, 72]) {
        line(deep, 10, a, 57, a + 5, 72, a - 2, 87)
        claw(a - 4, 88, 6)
      }
      b.save()
      b.translate(-drive * 0.45, d + rise)
      if (dragon) wing(53, 38, 1, true)
      else if (!bear) {
        const y = 25 + round(6 * sin(t))
        path(shade, 70, 52, 86, 44, 98, y, 99, 48, 92, 59, 74, 63)
        path(rim, 87, 44, 98, y, 98, 45, 92, 51, 91, 45)
      }
      oval(deep, 57, 55, 32, bear ? 24 : 17)
      path(shade, 21, 52, 33, 29, 56, 34, 76, 39, 88, 55, 71, 64, 43, 58, 39, 73)
      path(base, 26, 49, 34, 29, 62, 36, 83, 45, 62, 43, 40, 49, 34, 65)
      for (let m = 0; m < (bear ? 7 : 5); m++) {
        const x = 30 + m * 7
        thorn(
          x,
          40 + m,
          x + (dragon ? 13 : 7),
          bear ? 14 + (m % 2) * 9 + m * 2 : 25 + m * 3,
          6,
          bear ? hot : base,
        )
      }
      if (!bear)
        for (let m = 0; m < 4; m++)
          path(rim, 21 + m * 4, 44, 26 + m * 4, 44, 30 + m * 4, 58, 23 + m * 4, 52)
      b.save()
      b.translate(-drive * 0.48, 0)
      thorn(22, 38, 19, 15, 8)
      thorn(35, 36, dragon ? 56 : 40, dragon ? 11 : 17, 9)
      path(deep, 8, 53, 17, 36, 31, 30, 46, 40, 35, 58, 31, 70, 17, 64, 6, 61)
      path(base, 13, 48, 20, 33, 32, 32, 44, 42, 32, 40, 23, 48)
      path(rim, 5, 52, 19, 47, 30, 50, 20, 57, 10, 57)
      path(ink, 4, 51, 12, 51, 9, 56, 5, 55)
      const jaw = pose === 2 ? 8 : 2
      path(ink, 9, 57, 26, 54, 24, 59 + jaw, 14, 60 + jaw)
      line(base, 3, 12, 60 + jaw, 23, 59 + jaw, 30, 54)
      for (let m of [12, 20, 24]) path(snow, m, 56, m + 3, 55, m + 1, 60)
      path(ink, 15, 41, 33, 40, 22, 49, 16, 47)
      path(hot, 17, 43, 29, 42, 21, 46, 18, 46)
      oval(snow, 20, 44, 1.4)
      b.restore()
      b.restore()
      for (let x of [34, 77]) {
        const foot = x - (x === 34 ? drive * 1.6 : 0),
          y = 88 - (x === 34 && pose === 2 ? 15 : 0)
        path(deep, x - 9, 52 + d, x + 8, 51, x + 4, 69, foot + 6, y, foot - 6, y, foot - 3, 73, x - 9, 64)
        path(base, x - 9, 52 + d, x + 1, 56, foot - 3, 73, foot - 6, y - 4, x - 5, 67)
        line(rim, 2, x - 8, 53 + d, x - 5, 62, foot - 4, 70)
        claw(foot - 2, y, bear ? 9 : 7)
      }
    } else if (k === 1) {
      for (let a of [-1, 1])
        for (let m = 0; m < 3; m++) {
          const x = 52 + a * (37 - m * 5),
            y = 50 + m * 7 + sin(t + m) * 4
          line(deep, 6, 51 + a * 17, 60, x, y, x + a * 6, 84 - m * 3)
          line(base, 3, 52 + a * 14, 56, x, y, x + a * 4, 73)
          jewel(x, y, 4)
        }
      b.translate(-drive, d + rise)
      shell(54, 54, 27)
      shell(52, 43, 20)
      for (let m = 0; m < 3; m++) thorn(45 + 9 * m, 33, 40 + 12 * m, 12 + (m % 2) * 5, 7)
      face(45, 61, 17)
      jewel(48, 42, 9)
      for (let a of [-1, 1]) thorn(46 + 15 * a, 69, 46 + 8 * a, 82 + drive * 0.5, 6, rim)
    } else if (k === 2) {
      for (let a of [-1, 1]) {
        line(deep, 14, 51 + a * 10, 59, 51 + a * 14, 80, 51 + a * 24, 88)
        for (let j = 0; j < 3; j++)
          line(base, 3, 50 + a * 13, 73, 50 + a * (12 + j * 6), 86, 42 + a * (12 + j * 6), 90)
      }
      b.translate(-drive * 0.5, d + rise)
      for (let a of [-1, 1]) {
        const y = 44 + 5 * sin(t + a) + drive * a
        line(deep, 10, 52 + a * 11, 56, 52 + a * 28, 65, 52 + a * 34, y)
        line(base, 4, 52 + a * 11, 54, 52 + a * 28, 62, 52 + a * 34, y)
        for (let i = -1; i < 2; i++)
          line(shade, 3, 52 + a * 34, y, 52 + a * 34 + i * 6, y - 8, 52 + a * 34 + i * 7, y - 15)
        oval('#548239', 52 + a * 33, y - 13, 7, 5)
      }
      path(deep, 29, 32, 71, 29, 67, 59, 75, 75, 51, 69, 31, 75, 37, 56)
      for (let i = 0; i < 5; i++)
        line(i % 2 ? base : shade, 4, 34 + i * 8, 32, 38 + i * 6, 58, 34 + i * 9, 70)
      face(48, 48, 15)
      jewel(49, 62, 5)
      for (let i = 0; i < 8; i++) {
        const x = 21 + i * 8,
          y = 19 + abs(i - 4) * 3 + round(sin(t + i) * 2)
        oval('#164537', x, y, 12, 11)
        oval('#39813f', x, y - 4, 11, 8)
        oval('#86bf48', x - 2, y - 7, 8, 5)
        jewel(x, y, 3)
      }
    } else if (k === 3 || k === 15) {
      const count = k === 15 ? 5 : 1
      oval(deep, 51, 80, 36, 10)
      oval(base, 51, 78, 29, 6)
      for (let i = count - 1; i >= 0; i--) {
        const x = round(46 + 32 * sin(i * 2.5) + 5 * cos(t + i) - drive),
          y = round(24 + i * 8 + 4 * sin(t + i) + rise)
        for (let q = 15; q >= 0; q--) {
          const f = q / 15,
            u = x + (53 - x) * f + round(sin(t + f * 5 + i) * 10),
            v = y + (80 - y) * f
          oval(deep, u, v, 9)
          oval(base, u - 2, v, 6)
          oval(rim, u - 5, v, 2)
        }
        thorn(x + 5, y, x + 16, y - 15, 6)
        shell(x, y, 12)
        face(x - 5, y + 1, 10)
        line(hot, 1, x - 8, y + 6, x - 15, y + 10, x - 18, y + 8)
        if (count === 1)
          for (const a of [-1, 1])
            for (let m = 0; m < 4; m++)
              thorn(x + a * 9, y + 8, x + a * (19 + m * 3), y - 16 + m * 10, 5, base)
      }
    } else if (k === 4 || k === 7) {
      b.translate(-drive, round(5 * sin(t) + rise))
      for (const a of [-1, 1]) wing(51 + a * 7, 49, a, k === 4)
      oval(deep, 51, 56, 15, 22)
      oval(shade, 50, 49, 14, 17)
      for (const a of [-1, 1]) {
        thorn(51 + 9 * a, 43, 51 + 17 * a, k === 4 ? 16 : 28, 6)
        line(hot, 3, 50 + a * 7, 68, 52 + a * 8, 78, 47 + a * 8, 80)
        for (let m = 0; m < 3; m++)
          path(base, 50 + a * m * 4, 55, 55 + a * m * 4, 54, 52 + a * m * 4, 68 - m * 2)
      }
      face(48, 44, 13)
      if (k === 7) path(hot, 45, 47, 52, 47, 44, 57, 40, 55)
      else for (let x of [44, 49]) thorn(x, 49, x, 56, 2, snow)
    } else {
      // Apparition, mirror knight, flame lord, queen, thunder god, fallen knight, rune giant.
      b.translate(-drive * 0.65, round(d + rise))
      if (k === 13 || k === 11) for (const a of [-1, 1]) wing(52 + a * 8, 43, a)
      if (k === 10) for (let j = 0; j < 7; j++) plume(24 + 9 * j, 50, 11 + 3 * sin(t + j), j)
      if (k === 12) {
        b.strokeStyle = hot
        b.lineWidth = 2
        b.beginPath()
        b.arc(52, 35, 27, 0, tau)
        b.stroke()
        for (let m = 0; m < 6; m++)
          jewel(52 + 27 * cos(t + (m * PI) / 3), 35 + 27 * sin(t + (m * PI) / 3), 4)
      }
      for (const a of [-1, 1]) {
        if (k === 5 || k === 11 || k === 12)
          for (let j = 0; j < 3; j++) {
            const x = 52 + a * (4 + j * 6)
            path(j % 2 ? base : shade, x - 8, 46, x + 9, 46, x + 9 * sin(j + t), 86 + 4 * cos(j + t))
          }
        else {
          line(deep, 12, 52 + a * 8, 53, 52 + a * 13, 78)
          claw(52 + a * 14, 85 - d - rise, 9)
          shell(52 + a * 12, 69, 8)
        }
        const x = 52 + a * (26 + 2 * sin(t)),
          y = 55 + round(5 * sin(t + a)) - drive
        line(shade, 9, 52 + a * 15, 37, x, 51, x - drive * 0.6, y)
        shell(x - drive * 0.6, y, k === 14 ? 14 : 9)
        if (k === 14 || k === 12) jewel(x - drive * 0.6, y, 5)
        if (k === 5 || k === 10) plume(x, y, 7, a)
        shell(52 + a * 18, 40, k === 14 ? 15 : 11)
      }
      shell(52, 45, k === 14 ? 20 : 16)
      jewel(52, 48, 7)
      if (k === 5) {
        path(shade, 31, 43, 36, 23, 50, 9, 64, 18, 71, 41, 53, 34)
        line(rim, 2, 32, 41, 40, 26, 51, 17, 64, 29)
      } else {
        shell(51, 27, 15)
        for (const a of [-1, 1]) thorn(51 + a * 11, 26, 51 + a * (k === 10 ? 23 : 16), 6, 5)
      }
      face(48, 29, 12)
      if (k === 8 || k === 13) {
        line(rim, 3, 49, 17, 49, 36)
        path(deep, 15, 40, 34, 48, 31, 66, 18, 78, 7, 60, 7, 46)
        line(rim, 2, 8, 46, 16, 42, 32, 48, 29, 66, 18, 76)
        jewel(19, 57, 8)
      }
      if (k === 11)
        for (let j = 0; j < 5; j++) thorn(39 + 6 * j, 21, 36 + 8 * j, 4 + abs(j - 2) * 4, 4, rim)
      if (k === 14) {
        line(hot, 2, 39, 24, 60, 24, 51, 33, 44, 25)
        for (const m of [0, 1, 2]) {
          line(hot, 2, 37, 42 + m * 5, 40, 45 + m * 5, 42, 42 + m * 5)
          line(hot, 2, 62, 42 + m * 5, 64, 45 + m * 5, 67, 42 + m * 5)
        }
      }
      if (k === 5) {
        for (let j = 0; j < 6; j++) {
          const a = (j * PI) / 3 + t
          jewel(50 + 39 * cos(a), 45 + 27 * sin(a), 4)
        }
        path(deep, 35, 36, 48, 65, 63, 36, 48, 43)
        jewel(49, 44, 7)
      }
      if (k === 10) {
        for (let j = 0; j < 4; j++) plume(35 + 10 * j, 26, 8 + sin(j + t) * 2, j)
        for (let j = 0; j < 5; j++) thorn(41 + 4 * j, 35, 42 + 4 * j, 42 - abs(j - 2), 2, snow)
      }
      if (k === 11) {
        path(rim, 36, 27, 38, 20, 42, 27, 35, 47, 33, 53)
        path(rim, 58, 22, 69, 33, 74, 54, 61, 43)
        for (let j = 0; j < 3; j++) thorn(43 + j * 8, 50, 40 + j * 10, 81 - j * 6, 6, rim)
        jewel(51, 38, 3, snow)
      }
      if (k === 12) {
        for (let a of [-1, 1])
          line(hot, 3, 51 + a * 28, 56, 51 + a * 35, 47, 51 + a * 29, 38, 51 + a * 41, 16)
        for (let j = 0; j < 4; j++) thorn(39 + j * 6, 32, 46 + j * 4, 45, 4, rim)
      }
      if (k === 13) {
        b.strokeStyle = hot
        b.lineWidth = 2
        b.beginPath()
        b.ellipse(51, 10, 18, 5, 0, 0, tau)
        b.stroke()
      }
    }
    // Snap the alpha edge to a single pixel, then texture each colour cell.
    const data = b.getImageData(0, 0, 104, 96).data,
      out = sheet(312, 288),
      o = out.getContext('2d')
    for (let y = 0; y < 96; y++)
      for (let x = 0; x < 104; x++) {
        const i = (y * 104 + x) * 4
        if (data[i + 3] < 115) {
          if ([i - 413, i - 1, i + 7, i + 419].some((j) => data[j] > 155)) {
            o.fillStyle = ink
            o.fillRect(x * 3, y * 3, 3, 3)
          }
          continue
        }
        o.fillStyle = 'rgb(' + data[i] + ',' + data[i + 1] + ',' + data[i + 2] + ')'
        o.globalAlpha = 0.52
        o.fillRect(x * 3, y * 3, 3, 3)
        o.globalAlpha = 1
        o.fillRect(x * 3, y * 3, 2, 2)
      }
    // Align the last opaque row with the contact shadow, ignoring transparent padding.
    let bottom = data.length - 1
    while (bottom > 0 && data[bottom] < 115) bottom -= 4
    out.foot = (Math.floor(bottom / (104 * 4)) + 1) * 3
    if (sprites.size > 140) sprites.delete(sprites.keys().next().value)
    sprites.set(key, out)
    return out
  }
  const stages = new Map()
  function setting(zone, twoRows = false) {
    const key = zone * 2 + Number(twoRows)
    if (stages.has(key)) return stages.get(key)
    const s = sheet(608, 252),
      p = s.getContext('2d')
    let seed = 1425 + zone * 203
    const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647
    const [sky1, sky2, far, near, glow] = [
      ['#080f32', '#437caa', '#284473', '#15274f', '#83f7dd'],
      ['#180d29', '#da674a', '#652f53', '#351736', '#ffa457'],
      ['#200e31', '#bd5b6a', '#753855', '#371b41', '#ffad67'],
      ['#08163e', '#359bb4', '#185078', '#14254b', '#61fcff'],
      ['#0e092d', '#633d9b', '#412d71', '#1e1745', '#ad92ff'],
      ['#160b32', '#734593', '#473078', '#251745', '#ff7fd1'],
      ['#050f30', '#448bc2', '#2a539b', '#162956', '#91eeff'],
      ['#191741', '#e4a470', '#764768', '#35264e', '#ffdb83'],
      ['#0b1334', '#607fb9', '#38477c', '#162653', '#68ceff'],
      ['#220923', '#cb3944', '#7f1f42', '#370e2d', '#ff7147'],
    ][zone]
    const rect = (x, y, w, h, col) => {
      p.fillStyle = col
      p.fillRect(round(x), round(y), round(w), round(h))
    }
    const grad = p.createLinearGradient(0, 0, 0, 161)
    grad.addColorStop(0, sky1)
    grad.addColorStop(0.68, sky2)
    grad.addColorStop(1, glow)
    rect(0, 0, 608, 252, grad)
    for (let j = 0; j < 255; j++)
      rect(random() * 608, random() * 106, 1 + random(), 1, random() < 0.6 ? '#a5c8ff88' : '#ffeedc')
    const sun = zone % 2 ? 169 : 260
    const light = p.createRadialGradient(sun, 71, 12, sun, 71, 95)
    light.addColorStop(0, glow + '99')
    light.addColorStop(1, glow + '00')
    rect(0, 0, 608, 175, light)
    for (let i = -31; i <= 31; i++) {
      const r = Math.sqrt(961 - i * i)
      rect(sun - r, 71 + i, 2 * r, 1, i < 7 ? '#fff6d8' : glow)
      if (zone === 9) rect(sun - r * 0.93, 71 + i * 0.93, 1.86 * r, 1, '#2a0e34')
    }
    for (let j = 0; j < 40; j++) {
      let x = random() * 608,
        y = 43 + random() * 62
      for (let q = 0; q < 6; q++)
        rect(x + q * 6, y + round(sin(q) * 2), random() * 80, 1 + random() * 3, '#f7cfe115')
    }
    for (let layer = 0; layer < 3; layer++) {
      const col = [far, near, '#09132c'][layer]
      let r = 0
      for (let x = 0; x < 608; x++) {
        r = (r + random() * 4 - 2) * 0.92
        const y =
          105 + layer * 31 + 17 * sin(0.039 * x + zone + layer * 3) + 15 * sin(x * 0.013 + layer) + r
        rect(x, y, 1, 210 - y, col)
        if (layer !== 2) rect(x, y, 1, 1 + random() * 3, '#bfdcfa32')
      }
      if (layer === 0) {
        for (let j = 0; j < 13; j++) {
          const x = 322 + j * 7,
            y = 99 + abs(j - 6) * 6 + random() * 15 - (j === 6 ? 30 : 0)
          rect(x, y, 10, 170 - y, near)
          for (let k = 0; k < 15; k++) rect(x + k / 3, y - k, 11 - (2 * k) / 3, 1, near)
          for (let h = y + 4; h < 155; h += 8) if (random() < 0.72) rect(x + 4, h, 2, 4, glow)
          if (j === 6) {
            rect(x + 5, y - 27, 1, 16, near)
            rect(x + 6, y - 26, 13, 4, glow)
          }
        }
      }
    }
    for (let i = 0; i < 115; i++) {
      const x = random() * 608,
        y = 113 + random() * 69 - 40 * (abs(x - 304) / 304) ** 5
      for (let j = 0; j < 201 - y; j++) rect(x - j * 0.18, y + j, j * 0.36 + (j % 10) * 0.5, 1, '#080f24')
    }
    for (let x of [2, 577]) {
      rect(x, 63, 29, 147, '#0b1125')
      for (let j = 0; j < 7; j++) rect(x + 2 + j * 4, 61, 2, 140, j % 2 ? near : far)
      for (const y of [59, 64, 168, 177, 190]) rect(x - 4, y, 37, 5, near)
      for (let j = 0; j < 15; j++) rect(x - 6 + random() * 38, 51 + random() * 23, 5, 7, '#101630')
    }
    const horizon = twoRows ? 142 : 193
    rect(0, horizon, 608, 213 - horizon, twoRows ? '#10182e' : '#131f39')
    for (let y = horizon, row = 0; y < 213; row++) {
      const h = twoRows ? 4 + Math.floor(row / 2) : 5
      const w = twoRows ? h * 7 : 32
      for (let x = (-((row + 1) % 2) * w) / 2; x < 608; x += w) {
        rect(x, y, w - 1, h - 1, random() < 0.5 ? near : '#202d4b')
        rect(x, y, w - 1, 1, glow + (twoRows ? '29' : '4a'))
        rect(x + 3, y + 1, random() * (w - 9), 1, glow + '25')
      }
      y += h
    }
    // Broken parapet and wind-bent grass at the far edge of the road.
    for (let x = 0; x < 608; x += 13 + round(random() * 18)) {
      const rise = round(2 + random() * 8)
      rect(x, horizon - rise, 14, rise, near)
      rect(x, horizon - rise, 13, 1, glow + '54')
      for (let blade = 0; blade < 6; blade++) {
        const h = 2 + round(random() * 7)
        for (let v = 0; v < h; v++)
          rect(x + 14 + blade + v * 0.4, horizon - 1 - v, 1, 1, v === h - 1 ? glow + '85' : '#0a192c')
      }
    }
    // Boulder chips and irregular flagstone fractures.
    for (let j = 0; j < 68; j++) {
      const x = random() * 608,
        y = horizon + random() * (210 - horizon)
      if (j % 4 === 0) {
        for (let m = 0; m < 4; m++) rect(x + 2 * m, y + m, 3, 1, '#060e2290')
      } else {
        rect(x, y, 3 + random() * 5, 1, '#090e2666')
        rect(x + 1, y - 1, 2, 1, glow + '44')
      }
    }
    const shine = p.createLinearGradient(0, horizon, 0, 212)
    shine.addColorStop(0, glow + '29')
    shine.addColorStop(1, '#14162b28')
    rect(0, horizon, 608, 212 - horizon, shine)
    p.save()
    p.translate(0, horizon - 193)
    for (let x of [66, 201, 395, 558]) {
      rect(x - 3, 160, 6, 35, '#141229')
      rect(x - 6, 158, 12, 5, far)
      rect(x - 3, 151, 6, 8, glow)
      rect(x - 1, 150, 2, 9, snow)
      const l = p.createRadialGradient(x, 153, 1, x, 153, 20)
      l.addColorStop(0, glow + '88')
      l.addColorStop(1, glow + '00')
      rect(x - 21, 132, 42, 42, l)
    }
    const fog = p.createLinearGradient(0, 110, 0, 193)
    fog.addColorStop(0, twoRows ? '#04072300' : '#04072340')
    fog.addColorStop(1, '#040717ad')
    rect(0, 99, 608, 95, fog)
    p.restore()
    // The reflections run towards the viewer and fade in the foreground.
    for (const x of [66, 201, 395, 558]) {
      for (let j = 0; j < 12; j++) {
        const y = horizon + random() * (211 - horizon)
        rect(x - 9 + random() * 12, y, 2 + random() * 9, 1, glow + '30')
      }
    }
    stages.set(key, s)
    return s
  }
  return { beast, setting, schemes }
})()
