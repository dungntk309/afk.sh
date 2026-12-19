// From repository root: node tools/duo-preview.cjs
// Standalone art preview. The battle renderer and save data remain untouched.
const fs = require('node:fs'),
  path = require('node:path'),
  { spawn } = require('node:child_process')
const { chromium } = require(path.resolve('.dev/dots/node_modules/playwright-core'))
const docs = path.resolve(__dirname, '../docs')
const uri = (file) => 'data:image/png;base64,' + fs.readFileSync(file).toString('base64')
async function prepare([url, base]) {
  const load = async (src) => {
    const img = new Image()
    img.src = src
    await img.decode()
    return img
  }
  const source = await load(url)
  const canvasOf = (w = 192, h = 144) => {
    const el = document.createElement('canvas')
    el.width = w
    el.height = h
    return el
  }
  const colors = {
    cloth: ['0c1025', '1c193b', '343263', '515184', '7384ad', 'a7cce3', 'fff9e9'],
    green: ['0d1b31', '103438', '09564b', '13825c', '33b77d', '80e7a9', 'd4ffe5'],
    gold: ['21172f', '4f2b38', '844536', 'bf7540', 'f8ba61', 'ffe5a4', 'fff9e9'],
    skin: ['462139', '88383d', 'cb6145', 'fa9861', 'ffd492', 'fff2ca', 'fff9e9'],
    red: ['391432', '731637', 'ae1934', 'ea3037', 'ff6140', 'ffad66', 'ffe5a4'],
  }
  for (const k in colors) colors[k] = colors[k].map((s) => s.match(/../g).map((z) => parseInt(z, 16)))
  // Left and upper cell boundaries followed by the midpoint of the soles.
  const poses = [
    [0, 0, 187, 322],
    [362, 0, 535, 320],
    [724, 0, 888, 321],
    [1086, 0, 1250, 321],
    [0, 352, 174, 685],
    [362, 352, 515, 678],
    [724, 352, 903, 685],
    [1086, 352, 1257, 685],
    [0, 713, 202, 1053],
    [362, 713, 550, 1053],
    [724, 713, 925, 1059],
    [1086, 713, 1270, 1059],
  ]
  function crop([x, y, ax, ay], i) {
    const t = canvasOf(),
      c = t.getContext('2d')
    const z = i < 8 ? 0.36 : 0.362
    c.imageSmoothingQuality = 'high'
    c.drawImage(
      source,
      x,
      y,
      362,
      ay - y + 7,
      96 + Math.round((x - ax) * z),
      132 + Math.round((y - ay) * z),
      Math.round(362 * z),
      Math.round((ay - y + 7) * z),
    )
    const data = c.getImageData(0, 0, 192, 144),
      p = data.data
    for (let q = 0; q < p.length; q += 4) {
      const r = p[q],
        g = p[q + 1],
        b = p[q + 2],
        v = 0.32 * r + 0.53 * g + 0.15 * b
      if (p[q + 3] < 106) {
        p.fill(0, q, q + 4)
        continue
      }
      let ramp = 'cloth',
        cuts = [29, 52, 78, 114, 159, 211]
      if (i >= 8 && r > g * 2.2 && r > b * 1.5 && g < 80) {
        ramp = 'red'
        cuts = [28, 47, 70, 97, 136, 180]
      } else if (i < 8 && g > r * 1.06 && g > b * 0.98) {
        ramp = 'green'
        cuts = [25, 45, 65, 90, 131, 186]
      } else if (r > b * 1.12 && r > g * 1.06) {
        ramp = r > 162 && g < b * 1.65 && g > 85 ? 'skin' : 'gold'
        cuts = [43, 80, 118, 160, 206, 240]
      }
      p.set(colors[ramp][cuts.filter((k) => v >= k).length], q)
      p[q + 3] = 255
    }
    c.putImageData(data, 0, 0)
    return t
  }
  const iris = poses.map(crop)
  const previous = pixelVanguard(bramHD)
  function warrior(id, clock = 0) {
    const full = canvasOf(384, 288),
      small = canvasOf()
    previous(full.getContext('2d'), { clock, uniform: 0, bramSkin: null }, id, 0, 192, 264, 304)
    const c = small.getContext('2d')
    c.imageSmoothingEnabled = false
    c.drawImage(full, 0, 0, 192, 144)
    return small
  }
  const bram = Array.from({ length: 10 }, (_, n) => warrior(n))
  bram.push(warrior(0, 440), ...iris.splice(8))
  const idle = await load(base)
  bram[10].getContext('2d').clearRect(0, 0, 192, 144)
  bram[10].getContext('2d').drawImage(idle, 28, 11)
  const clone = (tile) => {
    const el = canvasOf()
    el.getContext('2d').drawImage(tile, 0, 0)
    return el
  }
  function ink(c, x, y, color, w = 1, h = 1) {
    c.fillStyle = color
    c.fillRect(Math.round(x), Math.round(y), w, h)
  }
  function stroke(c, x, y, u, v, color, width = 1) {
    const span = Math.max(1, Math.ceil(Math.hypot(u - x, v - y)))
    for (let j = 0; j <= span; j++)
      ink(c, x + ((u - x) * j) / span, y + ((v - y) * j) / span, color, width, width)
  }
  function eye(tile, x, y, closed = false) {
    const c = tile.getContext('2d')
    ink(c, x - 1, y - 1, '#88383d', 3)
    ink(c, x, y, '#171431', 4)
    if (!closed) {
      ink(c, x + 1, y + 1, '#fff9e9')
      ink(c, x + 2, y + 1, '#13825c')
      ink(c, x + 3, y + 1, '#0c1025')
      ink(c, x + 2, y + 2, '#80e7a9')
    } else ink(c, x, y + 1, '#ffd492', 4)
  }
  eye(iris[0], 103, 38)
  eye(iris[2], 109, 53)
  eye(iris[3], 111, 53)
  eye(iris[7], 101, 37, true)
  const shot = iris[2].getContext('2d')
  stroke(shot, 115, 65, 151, 65, '#ffdd90')
  stroke(iris[3].getContext('2d'), 140, 44, 139, 94, '#66dba8')
  // Wind carries the loose locks and leaf hems out from the shoulder.
  for (let j = 0; j < 8; j++) {
    const t = clone(iris[0]),
      c = t.getContext('2d'),
      a = (j * Math.PI) / 4
    if (j === 6) eye(t, 103, 38, true)
    for (let x = 0; x < 31; x++) {
      const h = x / 30
      const y = 37 + 7 * h + Math.sin(a - 4 * h) * h * 5
      ink(c, 88 - x, y, '#844536', 2, 2)
      ink(c, 88 - x, y - 1, '#f8ba61')
      const v = 61 + 10 * h + Math.cos(a - 3 * h) * h * 4
      ink(c, 91 - x, v, '#09564b', 2, 2)
      ink(c, 91 - x, v - 1, '#13825c')
    }
    iris.push(t)
  }
  // Spin the bow about its grip behind the hand.
  for (let j = 1; j <= 7; j++) {
    const t = clone(iris[7]),
      c = t.getContext('2d'),
      angle = (j * Math.PI) / 4
    c.clearRect(118, 31, 35, 33)
    c.clearRect(116, 72, 36, 36)
    c.clearRect(127, 63, 15, 10)
    const pt = (x, y) => [
      124 + Math.cos(angle) * x - Math.sin(angle) * y,
      68 + Math.sin(angle) * x + Math.cos(angle) * y,
    ]
    const limb = [
      [1, -32],
      [-2, -28],
      [3, -20],
      [5, -14],
      [0, -3],
      [0, 3],
      [4, 13],
      [1, 22],
      [-4, 29],
      [-2, 33],
    ]
    stroke(c, ...pt(-2, -28), ...pt(-4, 29), '#80e7a9')
    for (let i = 1; i < limb.length; i++) {
      const a = pt(...limb[i - 1]),
        b = pt(...limb[i])
      stroke(c, ...a, ...b, '#844536', 2)
      stroke(c, ...a, ...b, i === 1 || i === 9 ? '#80e7a9' : '#f8ba61')
    }
    c.drawImage(iris[7], 120, 65, 7, 7, 120, 65, 7, 7)
    iris.push(t)
  }

  // Eight exposures per state, rows ordered idle / ready / attack / hit / ultimate / victory.
  const sequences = [
    [
      [8, 9, 10, 11, 12, 13, 14, 15],
      [0, 1, 1, 2, 2, 2, 2, 2],
      [1, 2, 2, 3, 3, 3, 1, 0],
      [0, 4, 4, 4, 1, 1, 0, 0],
      [5, 5, 1, 6, 6, 6, 3, 0],
      [16, 17, 18, 19, 20, 21, 22, 7],
    ],
    [
      [10, 10, 10, 10, 0, 0, 0, 0],
      [0, 9, 1, 1, 1, 1, 1, 1],
      [6, 2, 7, 3, 3, 8, 9, 0],
      [1, 11, 11, 11, 1, 1, 9, 0],
      [1, 5, 5, 12, 12, 12, 1, 0],
      [9, 13, 13, 14, 14, 14, 14, 14],
    ],
  ]
  // 98px for Iris (including the feather), 117px for Bram. Same ground anchor.
  const irisScale = 0.91
  iris.forEach((tile, i) => {
    const el = canvasOf(),
      c = el.getContext('2d')
    c.imageSmoothingEnabled = false
    c.translate(96, 132)
    c.scale(irisScale, irisScale)
    c.drawImage(tile, -96, -132)
    iris[i] = el
  })
  window.irisScale = irisScale
  const sprites = [iris, bram]
  const sheets = sprites.map((tiles, i) => {
    const el = canvasOf(1536, 864),
      c = el.getContext('2d')
    sequences[i].forEach((list, r) =>
      list.forEach((index, j) => c.drawImage(tiles[index], 192 * j, 144 * r)),
    )
    return el.toDataURL().split(',')[1]
  })
  window.duoSprites = sprites
  return sheets
}
// Scripted stage 6 demonstration. All timings are in frames, 16 fps.
function sequence() {
  const [iris, bram] = window.duoSprites,
    k = window.irisScale
  const green = '#70ffd2',
    gold = '#ffd477',
    white = '#fff9dc'
  const round = Math.round,
    clamp = (v) => Math.max(0, Math.min(1, v)),
    ease = (v) => ((v = clamp(v)), v * v * (3 - 2 * v))
  const point = (j) => [j < 4 ? 1090 + j * 120 : 1065 + (j - 4) * 120, j < 4 ? 330 : 461]
  const events = [
    [40, 0, 1],
    [64, 4, 1],
    [84, -1, 0.16],
    [100, -2, 0.22],
    [160, 5, 0.52],
    [162, 6, 0.52],
    [164, 7, 0.52],
  ]
  for (let i = 0; i < 3; i++) events.push([133 + 3 * i, 1 + i, 1], [134 + 3 * i, 5 + i, 0.48])
  const pick = (n, keys) => keys.reduce((p, [at, id]) => (n >= at ? id : p), 0)
  const irisPose = (n) =>
    pick(n, [
      [21, 1],
      [26, 2],
      [34, 3],
      [41, 1],
      [45, 0],
      [96, 1],
      [100, 4],
      [105, 1],
      [110, 0],
      [112, 5],
      [118, 1],
      [120, 6],
      [130, 1],
      [133, 0],
      [146, 1],
      [150, 2],
      [159, 3],
      [164, 1],
      [171, 0],
      [181, 1],
      [184, 7],
    ])
  const bramPose = (n) =>
    pick(n, [
      [0, Math.floor(n / 7) % 2 ? 0 : 10],
      [24, 9],
      [28, 1],
      [43, 9],
      [46, 0],
      [54, 6],
      [58, 2],
      [61, 7],
      [63, 3],
      [67, 8],
      [70, 9],
      [76, 1],
      [84, 11],
      [88, 1],
      [95, 9],
      [98, 10],
      [112, 1],
      [123, 0],
      [137, 6],
      [142, 1],
      [148, 5],
      [155, 11],
      [158, 12],
      [168, 1],
      [173, 0],
      [180, 13],
      [187, 14],
    ])
  const rise = (n, a, b) => ease((n - a) / (b - a))
  function hero(c, img, x, y, w, light) {
    c.save()
    c.imageSmoothingEnabled = false
    c.fillStyle = '#070b20cc'
    c.beginPath()
    c.ellipse(x, y - 4, w, 9, 0, 0, Math.PI * 2)
    c.fill()
    if (light) c.filter = 'brightness(180%)'
    c.drawImage(img, round(x) - 192, round(y) - 264, 384, 288)
    c.restore()
  }
  function line(c, x, y, u, v, col, w = 3) {
    c.strokeStyle = col
    c.lineWidth = w
    c.beginPath()
    c.moveTo(x, y)
    c.lineTo(u, v)
    c.stroke()
  }
  function spark(c, x, y, size, col) {
    const r = round(size)
    c.fillStyle = col
    c.fillRect(round(x) - r, round(y) - 1, 2 * r, 3)
    c.fillRect(round(x) - 1, round(y - r * 1.5), 3, 3 * r)
    c.fillStyle = white
    c.fillRect(round(x) - 2, round(y) - 2, 4, 4)
  }
  function bolt(c, x, y, u, v, q, col) {
    if (q < 0 || q > 1) return
    const a = Math.atan2(v - y, u - x)
    c.save()
    c.translate(x + q * (u - x), y + q * (v - y))
    c.rotate(a)
    for (let i = 0; i < 9; i++) {
      c.globalAlpha = (9 - i) / 10
      line(c, -i * 25, 0, -25 - i * 25, 0, col, Math.max(1, 6 - i))
    }
    c.globalAlpha = 1
    line(c, -84, 0, 0, 0, white, 3)
    line(c, -17, -7, 0, 0, col)
    line(c, -17, 7, 0, 0, col)
    c.restore()
  }
  function blast(c, x, y, q, col, r) {
    if (q < 0 || q >= 1) return
    c.save()
    c.globalAlpha = 1 - q
    for (let i = 0; i < 17; i++) {
      const a = i * 2.4,
        d = (1 - (1 - q) ** 3) * r * (0.45 + ((i * 13) % 17) / 26)
      line(
        c,
        x + Math.cos(a) * d * 0.77,
        y + Math.sin(a) * d * 0.77,
        x + Math.cos(a) * d,
        y + Math.sin(a) * d,
        i % 3 ? col : white,
        2 + (i % 4),
      )
    }
    spark(c, x, y, 30 * (1 - q) ** 3, col)
    c.restore()
  }
  function arc(c, x, y, r, ratio, start, end, col, w) {
    c.save()
    c.translate(x, y)
    c.scale(1, ratio)
    c.beginPath()
    c.arc(0, 0, r, start, end)
    c.lineWidth = w
    c.strokeStyle = col
    c.stroke()
    c.restore()
  }
  window.duoDraw = (c, s) => {
    const n = s.n,
      raw = irisPose(n),
      ip = n >= 181 && n < 188 ? 16 + n - 181 : raw === 0 ? 8 + (Math.floor(n / 2) % 8) : raw,
      bp = bramPose(n)
    const ix = 345 + 18 * (rise(n, 21, 26) - rise(n, 41, 46)) - 44 * (rise(n, 99, 103) - rise(n, 105, 110))
    const bx =
      700 +
      220 * (rise(n, 57, 64) - rise(n, 68, 77)) -
      31 * (rise(n, 84, 87) - rise(n, 88, 93)) +
      210 * (rise(n, 143, 155) - rise(n, 169, 180))
    c.save()
    if ((n >= 112 && n < 146) || (n >= 148 && n < 171)) {
      const k = n < 146 ? rise(n, 112, 120) - rise(n, 136, 146) : rise(n, 148, 154) - rise(n, 161, 171)
      c.fillStyle = 'rgba(6,9,32,' + 0.37 * k + ')'
      c.fillRect(0, 0, 1520, 530)
    }
    for (const [x, y] of [
      [ix, 508],
      [bx, 508],
    ]) {
      const a = x === ix ? 112 : 147
      if (n >= a && n < a + 17) {
        const col = x === ix ? green : gold
        for (let i = 0; i < 15; i++) {
          const q = ((n - a + i * 3) % 17) / 17
          spark(
            c,
            x + Math.sin(i * 22.7) * 95 * (1 - q * 0.65),
            y - 7 - 210 * q,
            Math.sin(q * Math.PI) * 4,
            col,
          )
        }
        arc(c, x, y - 3, 105, 0.12, 0, Math.PI * 2, col, 4)
      }
    }
    if ((n >= 60 && n < 65) || (n >= 151 && n < 156)) {
      c.save()
      for (let j = 1; j < 4; j++) {
        c.globalAlpha = 0.22 / j
        hero(c, bram[bp], bx - j * 32, 508, 0, false)
      }
      c.restore()
    }
    hero(c, iris[ip], ix, 508, [2, 3, 6].includes(ip) ? 82 : ip === 1 ? 59 : 40, n === 100 || n === 101)
    hero(c, bram[bp], bx, 508, [2, 3, 6, 8, 11].includes(bp) ? 87 : 57, n === 84 || n === 85)
    // The projectile leaves the grip on release and meets the target at the hit event.
    bolt(c, ix + 94 * k, 508 - 132 * k, 1090, 330, (n - 34) / 6, green)
    bolt(c, 1210, 338, 345, 394, (n - 94) / 6, '#fc6a51')
    if (n >= 60 && n < 69) {
      const q = (n - 60) / 9
      c.save()
      c.globalAlpha = Math.sin(q * Math.PI)
      const a = -2 + q * 2.84
      arc(c, bx + 37, 400, 137, 0.86, a - 1.23, a + 0.48, '#ff9c35', 17)
      arc(c, bx + 37, 400, 145, 0.86, a - 1.43, a + 0.5, white, 5)
      c.restore()
    }
    if (n >= 80 && n < 91) {
      const q = (n - 80) / 11
      c.save()
      c.globalAlpha = Math.sin(q * Math.PI)
      arc(c, bx + 40, 398, 90, 1.15, -1.4, 1.4, gold, 6)
      c.restore()
    }
    if (n >= 119 && n < 128) spark(c, ix + 66 * k, 508 - 224 * k, (n - 118) * 2, green)
    for (let j = 0; j < 5; j++)
      bolt(c, ix + 64 * k, 508 - 224 * k, 510 + j * 66, 25, (n - 125 - j * 0.3) / 4, green)
    for (let j = 1; j < 4; j++) {
      for (const target of [j, j + 4]) {
        const [x, y] = point(target),
          at = 133 + (j - 1) * 3 + Number(target > 3)
        for (let m = -1; m <= 1; m++) bolt(c, x - 145 + 26 * m, 64, x + m * 26, y, (n - at + 5) / 5, green)
      }
    }
    bolt(c, ix + 94 * k, 508 - 132 * k, 1310, 450, (n - 159) / 6, green)
    if (n >= 158 && n < 174) {
      const q = (n - 158) / 16
      c.save()
      c.globalAlpha = 1 - q
      for (let j = 0; j < 3; j++) {
        const r = Math.max(1, 800 * (1 - (1 - q) ** 2) - j * 36)
        arc(c, bx + 67, 502, r, 0.12, 0, Math.PI * 2, j === 0 ? white : gold, 10 - j * 2)
      }
      c.restore()
      blast(c, bx + 66, 499, q, gold, 188)
    }
    for (const [at, j] of events) {
      const [x, y] = j < 0 ? (j === -1 ? [758, 395] : [344, 399]) : point(j)
      blast(
        c,
        x,
        y,
        (n - at) / 9,
        j < 0 ? '#ff7354' : at === 40 || (at > 120 && at < 147) ? green : gold,
        89,
      )
    }
    if (n >= 181 && n < 188)
      arc(c, ix + 56 * k, 508 - 128 * k, 68 * k, 1, (n - 181) * 0.785, (n - 181) * 0.785 + 1.8, green, 2)
    if (n >= 180) {
      const q = rise(n, 180, 189)
      for (let j = 0; j < 25; j++) {
        const u = ((n - 180 + j * 5) % 29) / 29
        spark(
          c,
          (j % 2 ? ix : bx) + Math.sin(4 * j) * 104,
          493 - u * 245,
          Math.sin(Math.PI * u) * q * 3.8,
          j % 2 ? green : gold,
        )
      }
      if (n >= 187) blast(c, bx + 58, 502, (n - 187) / 9, gold, 60)
    }
    c.restore()
  }
  bramHD.portrait = (c, s, r, x, y, w, h) => {
    c.imageSmoothingEnabled = false
    c.drawImage(bram[10], 81, 13, 30, 32, x, y, w, h)
  }
  window.duoFrame = (n) => {
    const clock = Math.round(n * 62.5),
      mobs = Array(8).fill(1),
      hp = [1, 1, -1],
      hits = []
    for (const [at, j, amount] of events) {
      if (n < at) continue
      if (j < 0) hp[-j - 1] -= amount
      else mobs[j] = Math.max(0, mobs[j] - amount)
      if (n - at < 7)
        hits.push([
          (n - at) * 62.5,
          j < 0 ? -j - 1 : j + 3,
          -round(100 * amount),
          j < 0 ? 3 : 0,
          amount >= 1,
        ])
    }
    const count = mobs.filter(Boolean).length
    const actions =
      n >= 78 && n <= 89 ? [{ actor: 9, target: 0, age: (n - 84) * 62.5, skill: '', variant: 0 }] : []
    const banner =
      n >= 115 && n <= 144
        ? { actor: 1, skill: 'Mưa tên', age: (n - 126) * 28 }
        : n >= 147 && n <= 173
          ? { actor: 0, skill: 'Địa chấn', age: (n - 158) * 30 }
          : n >= 181
            ? { actor: 1, skill: 'CHIẾN THẮNG', age: Math.min(0, (n - 188) * 60) }
            : null
    return window.renderGame({
      n,
      clock,
      phase: 1,
      stage: 6,
      kind: null,
      heroes: [0, 1, -1],
      bramSkin: null,
      uniform: 0,
      levels: [1, 1, 0],
      ranks: [0, 0, 0],
      hp,
      mana: [n < 158 ? rise(n, 25, 145) : 0, n < 125 ? rise(n, 12, 112) : 0, 0],
      mobs,
      enemy: mobs.reduce((a, b) => a + b) / 8,
      zone: 0,
      boss: false,
      name: 'Quái ' + count + '/8',
      actions,
      hits,
      banner,
    })
  }
}
async function run() {
  const browser = await chromium.launch({ channel: 'chrome' })
  try {
    const page = await browser.newPage()
    await page.route(/^https?:/, (r) => r.abort())
    await page.goto(require('node:url').pathToFileURL(path.resolve('docs/battle-dots.html')).href)
    for (const file of ['afk_sh/arena-art.js', 'afk_sh/bram-hd.js', 'tools/bram-ramp.js'])
      await page.addScriptTag({ path: file })
    await page.evaluate((url) => loadBram(url), uri('afk_sh/data/bram-vanguard.png'))
    const sheets = await page.evaluate(prepare, [
      uri(path.join(docs, 'duo-poses.png')),
      uri('docs/bram-c-pixel-sprite.png'),
    ])
    const save = (name, b64) => fs.writeFileSync(path.join(docs, name), Buffer.from(b64, 'base64'))
    sheets.forEach((s, i) => save(i ? 'bram-16fps.png' : 'iris-16fps.png', s))
    if (process.argv.includes('--sheets')) return
    const source = fs.readFileSync('afk_sh/dots.cjs', 'utf8')
    const section = (a, b) => {
      const start = source.indexOf(a),
        end = source.indexOf(b, start)
      if (start < 0 || end < 0) throw Error(a)
      return source.slice(start, end)
    }
    const install =
      section('function install()', '    for (const i of activeSlots) {') +
      'window.duoDraw(c,s);\n' +
      section('    for (const fxArgs of effects)', 'async function run()').replace(
        'hud(s, featured)',
        'hud(s, s.banner)',
      )
    await page.addScriptTag({
      content:
        install.replace(
          'if (heroes[i] === 0) {',
          'if (heroes[i] === 1) { c.imageSmoothingEnabled=false;c.drawImage(window.duoSprites[0][0],80,30,33,35,round(x*step),108*step,15*step,16*step) } else if (heroes[i] === 0) {',
        ) + '\ninstall()',
    })
    await page.evaluate(sequence)
    const encoder = spawn(
      'ffmpeg',
      [
        '-loglevel',
        'error',
        '-y',
        '-f',
        'image2pipe',
        '-framerate',
        '16',
        '-i',
        '-',
        '-c:v',
        'libx264',
        '-pix_fmt',
        'yuv420p',
        '-crf',
        '13',
        '-movflags',
        '+faststart',
        path.join(docs, 'duo-stage6.mp4'),
      ],
      { stdio: ['pipe', 'inherit', 'inherit'] },
    )
    const end = new Promise((resolve, reject) => {
      encoder.once('error', reject)
      encoder.once('close', (code) => (code ? reject(Error('ffmpeg ' + code)) : resolve()))
    })
    for (let n = 0; n < 208; n++) {
      const png = await page.evaluate((n) => window.duoFrame(n), n)
      if ([10, 31, 196].includes(n)) save('duo-' + n + '.png', png)
      if (!encoder.stdin.write(Buffer.from(png, 'base64')))
        await new Promise((r) => encoder.stdin.once('drain', r))
    }
    encoder.stdin.end()
    await end
  } finally {
    await browser.close()
  }
}
run().catch((e) => {
  console.error(e)
  process.exitCode = 1
})
