// Native scene coordinates. All layers land on integer pixels before compositing.
window.BattleWorld = (() => {
  const W = 480,
    H = 200,
    { sin, cos, PI, round, floor, abs, max, min } = Math,
    tau = PI * 2
  const themes = [
    [
      'Moonlit Forest',
      '080f2a 25376c 687baa 99ecf5 303361 19264c 113346 0b1b31 0a1023 38516a 72969b ffb35e',
      'bastion',
      'motes',
    ],
    [
      'Ancient Ruins',
      '160f2a 463568 b07987 ffe3a5 553863 312945 253949 202235 120f21 675261 b79a80 ffb448',
      'temple',
      'dust',
    ],
    [
      'Crimson Volcano',
      '160d25 6d1f39 e85831 ffc865 8b2934 4e1b32 38192c 2e1426 180e1e 673043 b6634a ff6325',
      'furnace',
      'cinders',
    ],
    [
      'Frozen Abyss',
      '071534 174770 519cbd b4fff9 305b90 203a6b 13516b 102946 08152d 366789 9dd8e4 68faff',
      'spire',
      'snow',
    ],
    [
      'Enchanted Sakura Valley',
      '211334 673d74 d887a1 ffe6cd 884777 542f61 6b3456 331c41 1b112c 754d73 d48393 ffb480',
      'pagoda',
      'petals',
    ],
    [
      'Desert Kingdom',
      '211331 633658 d98a65 ffebad 8b505c 512e48 42334c 2b1b36 181025 895250 e8a665 ffc652',
      'dome',
      'sand',
    ],
    [
      'Storm Fortress',
      '080c22 28365b 6681a0 b4eaff 424b75 222d50 203349 131e36 090d1d 394469 8391a8 a3bfff',
      'keep',
      'rain',
    ],
    [
      'Poison Swamp',
      '081828 1c464a 73a069 d6f887 37505a 203e42 184435 0e2b30 09171f 335349 83a465 b3f546',
      'crypt',
      'spores',
    ],
    [
      'Celestial Sanctuary',
      '131139 41418c a282bc fffee0 635596 39366f 243d69 1a2149 100f30 54588c c3b1be ffd990',
      'halo',
      'stars',
    ],
    [
      'Eclipse Realm',
      '100925 401953 97355c ff8166 602450 34153c 391943 200f32 11091e 492346 b55478 ff4068',
      'gate',
      'void',
    ],
  ].map(([name, hex, style, weather]) => ({
    name,
    p: hex.split(' ').map((x) => '#' + x),
    style,
    weather,
  }))
  function sheet(w = W, h = H) {
    let c = document.createElement('canvas')
    c.width = w
    c.height = h
    const ctx = c.getContext('2d')
    ctx.imageSmoothingEnabled = false
    return ctx
  }
  function random(seed) {
    return (n) => {
      seed = (seed * 16807) % 2147483647
      return floor((n * seed) / 2147483647)
    }
  }
  function mix(a, b, k) {
    k = min(1, max(0, k))
    let c = 0
    for (let i = 1; i < 7; i += 2)
      c =
        c * 256 +
        round(parseInt(a.slice(i, i + 2), 16) * (1 - k) + parseInt(b.slice(i, i + 2), 16) * k)
    return '#' + c.toString(16).padStart(6, '0')
  }
  function painter(g) {
    function box(x, y, w, h, c) {
      g.fillStyle = c
      g.fillRect(round(x), round(y), round(w), round(h))
    }
    function line(x, y, X, Y, c, w = 1) {
      let n = max(1, abs(X - x), abs(Y - y))
      for (let i = 0; i <= n; i++) box(x + ((X - x) * i) / n, y + ((Y - y) * i) / n, w, w, c)
    }
    function oval(x, y, w, h, c) {
      for (let j = -h; j <= h; j++) {
        let dx = floor(w * Math.sqrt(1 - (j * j) / h / h))
        box(x - dx, y + j, 2 * dx + 1, 1, c)
      }
    }
    return { box, line, oval }
  }
  function light(g, x, y, r, color, alpha) {
    let { oval } = painter(g)
    g.save()
    g.globalCompositeOperation = 'lighter'
    for (let i = 4; i >= 1; i--) {
      g.globalAlpha = (alpha * (5 - i)) / 10
      oval(x, y, round((r * i) / 4), max(1, round((r * i) / 4)), color)
    }
    g.restore()
  }
  const cache = new Map()
  function build(id) {
    if (cache.has(id)) return cache.get(id)
    const { p, style, weather } = themes[id],
      rnd = random(8321 + id * 73)
    const sky = sheet(),
      ridge = sheet(),
      city = sheet(),
      woods = sheet(),
      flooring = sheet(),
      clouds = sheet(W, 100)
    const windows = [],
      grass = [],
      stars = [],
      particles = [],
      torches = []
    const mx = [221, 290, 255, 178, 284, 193, 291, 194, 243, 229][id],
      my = 48,
      r = id === 9 ? 34 : 29
    let { box, line, oval } = painter(sky)
    for (let y = 0; y < H; y++) box(0, y, W, 1, mix(p[0], p[2], Math.pow(min(1, y / 116), 1.43)))
    for (let i = 0; i < 120; i++) {
      let x = rnd(W),
        y = rnd(93)
      if ((x - mx) ** 2 + (y - my) ** 2 > r * r) stars.push([x, y, rnd(360)])
    }
    for (let i = 12; i > 0; i--) {
      sky.globalAlpha = 0.042
      oval(mx, my, r + i * 4, r + i * 4, p[3])
    }
    sky.globalAlpha = 1
    oval(mx, my, r, r, p[3])
    for (let y = -r + 1; y < r; y++) {
      let dx = floor(Math.sqrt(r * r - y * y))
      box(mx - dx, my + y, 2 * dx + 1, 1, mix(p[3], '#fffbea', 0.13 + (0.65 * (r - y)) / (2 * r)))
    }
    for (let i = 0; i < 48; i++) {
      let x = rnd(46) - 23,
        y = rnd(46) - 23
      if (x * x + y * y < 485)
        oval(mx + x, my + y, 1 + rnd(5), 1 + rnd(3), mix(p[3], '#fffee0', 0.21))
    }
    if (id === 9) {
      oval(mx, my, r - 2, r - 2, p[0])
      oval(mx - 1, my - 1, r - 3, r - 3, '#130d27')
    }
    if (id === 8)
      for (let j = 0; j < 250; j++)
        box(mx + 39 * cos((j * tau) / 250), my + 39 * sin((j * tau) / 250), 1, 1, p[3])
    ;({ box, line, oval } = painter(clouds))
    for (let i = 0; i < 22; i++) {
      let x = rnd(W),
        y = 11 + rnd(71),
        w = 16 + rnd(57)
      for (let u = 0; u < 8; u++) {
        let dx = x + rnd(w),
          dy = y - rnd(5),
          l = 6 + rnd(25)
        for (let start of [dx, dx - W]) {
          box(start, dy, l, 2, p[1])
          box(start + 3, dy + 2, l - 6, 1, mix(p[2], p[3], 0.2))
        }
      }
    }
    ;({ box, line, oval } = painter(ridge))
    // Three ridgelines with strata, broken rims and snow faces.
    for (let layer = 0; layer < 3; layer++) {
      let heights = [],
        noise = 0
      for (let x = 0; x < W; x++) {
        noise = noise * 0.91 + rnd(3) - 1
        let y =
          87 +
          layer * 15 +
          sin(x * 0.038 + id + layer) * 9 -
          abs(sin(x * 0.053 + layer + id)) * 17 +
          sin(x * 0.14 + layer) * 4 +
          noise
        if (id === 2) y = min(y, 41 + layer * 9 + max(0, abs(x - 135) - 13) * 0.76)
        if (id === 5) y = 87 + layer * 14 + sin(x * 0.04 + layer) * 9 + noise * 0.23
        if (id === 3) y -= abs(sin(x * 0.15)) * 9
        heights.push(round(y))
      }
      let base = [mix(p[4], p[2], 0.34), p[4], p[5]][layer]
      for (let x = 0; x < W; x++) {
        let y = heights[x],
          sun = (heights[max(0, x - 3)] - y) * (mx > x ? -1 : 1) > 0
        box(x, y, 1, 164 - y, base)
        if (sun) box(x, y, 1, 2 + rnd(9), mix(base, p[3], id === 3 ? 0.56 : 0.17))
        if (id === 2 && layer === 2 && x >= 122 && x < 148)
          line(x, y, x + rnd(15) - 7, y + rnd(23), p[11])
      }
      for (let y = 0; y < 45; y++) {
        ridge.globalAlpha = y * 0.008
        box(0, 76 + layer * 14 + y, W, 1, p[2])
      }
      ridge.globalAlpha = 1
    }
    ;({ box, line, oval } = painter(city))
    const cx = id === 2 ? 364 : mx > 240 ? 140 : 339,
      wall = p[5],
      lit = mix(wall, p[2], 0.36)
    function tower(x, y, w) {
      let h = 130 - y
      box(x - w, y, 2 * w + 1, h, wall)
      box(x - w, y, 3, h, lit)
      box(x - w - 2, y, 2 * w + 5, 3, p[7])
      box(x - w - 1, y + 3, 2 * w + 3, 1, lit)
      if (style === 'dome' || style === 'crypt') {
        oval(x, y - 3, w + 1, w, wall)
        box(x, y - w - 9, 1, 8, p[11])
        box(x - 1, y - w - 6, 3, 2, p[11])
      } else if (style === 'pagoda') {
        for (let k = 0; k < 3; k++) {
          for (let j = -w - 7 + k * 2; j <= w + 7 - k * 2; j++) {
            let yy = y - k * 11 + min(abs(j) * 0.6, 6) - max(0, abs(j) - w - 2) * 0.7
            box(x + j, yy, 1, 3, p[7])
            box(x + j, yy + 3, 1, 1, lit)
          }
          if (k < 2) box(x - w + 2, y - k * 11 - 6, 2 * w - 3, 9, wall)
        }
      } else if (['temple', 'keep', 'gate', 'furnace'].includes(style)) {
        for (let i = -w; i < w; i += 4) box(x + i, y - 4, 2, 5, wall)
        if (style === 'gate' || style === 'furnace')
          for (let j = 0; j < 18; j++) box(x - w + j * 0.28, y - j, 2 * w - j * 0.57, 1, wall)
      } else {
        for (let j = 0; j < w * 3; j++) {
          let dx = floor(j / 3)
          box(x - dx, y - w * 3 + j, dx * 2 + 1, 1, p[7])
          box(x - dx, y - w * 3 + j, 1, 1, lit)
        }
        box(x, y - w * 3 - 7, 1, 8, wall)
        if (id === 0) box(x, y - w * 3 - 7, 6, 3, p[11])
      }
      for (let j = y + 8; j < min(113, y + 46); j += 9)
        for (let i = x - w + 3; i < x + w - 1; i += 5) {
          box(i, j, 2, 5, p[7])
          if (rnd(5)) windows.push([i, j, rnd(180)])
        }
    }
    // A grounded cliff for the keep, a floating island for the sanctuary.
    for (let i = -91; i <= 91; i++) {
      let top = 94 + round(max(0, abs(i) - 49) * 0.55 + 3 * sin(i * 0.25)) + rnd(4)
      let depth = id === 8 ? max(1, round(36 - abs(i) * 0.41 + 4 * sin(i * 0.74))) : 161 - top
      box(cx + i, top, 1, depth, wall)
      if (i % 7 === 0) box(cx + i, top + 3, 1, min(depth - 2, 4 + rnd(16)), p[7])
    }
    for (let j = -5; j <= 5; j++) {
      let x = cx + j * 13
      box(x, 94, 13, 5, wall)
      box(x, 99, 4, 31, wall)
      box(x, 99, 7, 3, wall)
    }
    if (id === 1 || id === 8) {
      for (let j = -4; j <= 4; j++) {
        let x = cx + j * 10
        box(x, 67, 5, 44, wall)
        box(x - 2, 64, 9, 4, wall)
        box(x, 68, 1, 39, lit)
      }
      for (let j = 0; j < 18; j++) box(cx - j * 2.6, 46 + j, 5 + j * 5.2, 1, wall)
      box(cx - 45, 64, 94, 2, lit)
      for (let j = -3; j <= 3; j++) {
        windows.push([cx + j * 10 + 1, 71, 13 * j])
        if (id === 8) windows.push([cx + j * 10 + 1, 84, 23 * j])
      }
      if (id === 8)
        for (let i = 0; i < 100; i++)
          box(cx + 26 * cos((i * tau) / 100), 57 + 26 * sin((i * tau) / 100), 1, 1, p[3])
    } else {
      for (let [dx, y, w] of [
        [-51, 78, 4],
        [41, 65, 6],
        [0, 47, 9],
        [-25, 57, 6],
        [21, 74, 7],
        [-11, 81, 9],
      ])
        tower(cx + dx, y + rnd(8), w)
    }
    ;({ box, line, oval } = painter(woods))
    function pine(x, y, h, c) {
      box(x - 1, y - h, 2, h, c)
      for (let j = 2; j < h; j += 3 + rnd(4)) {
        let w = 1 + floor(j * 0.25)
        for (let s of [-1, 1])
          for (let i = 0; i < w; i++) {
            let top = y - h + j + floor(i * 0.68)
            box(x + s * i, top, 1, 2 + rnd(4), c)
            if (id === 3 && i % 4 < 2 && j < 18) box(x + s * i, top, 1, 1, p[9])
          }
      }
    }
    for (let layer = 0; layer < 3; layer++) {
      const c = [mix(p[6], p[2], 0.23), p[6], p[7]][layer]
      for (let i = 0; i < 100; i++) {
        let x = rnd(W),
          y = 132 + layer * 14,
          h = 15 + rnd(25) + round(24 * Math.pow(abs(x - 240) / 240, 3))
        if (id === 5 || id === 2 || id === 9) {
          oval(x, y - 5, 12 + rnd(25), 6 + rnd(8), c)
          if (id !== 5 && i % 4 === 0)
            for (let k = 0; k < h - 10; k++) box(x + k * 0.28, y - k, 1 + (h - k) * 0.2, 1, c)
        } else if ([1, 8].includes(id)) {
          box(x, y - h * 0.51, 4 + rnd(18), h, c)
          if (i % 7 === 1) box(x, y - h, 3, h, c)
        } else pine(x, y, h, c)
      }
    }
    if (id === 2)
      for (let j = 0; j < 7; j++) {
        let x = 122 + j * 4,
          y = 61
        for (let k = 0; k < 55; k++) {
          let xx = x + (j - 3) * k * 0.37 + 4 * sin(k * 0.21 + j)
          box(xx, y + k, 2, 2, k < 18 ? p[11] : p[2])
        }
      }
    if (id === 7 || id === 3 || id === 4 || id === 8) {
      box(0, 136, W, 24, p[7])
      for (let j = 0; j < 165; j++) {
        let x = rnd(W),
          y = 136 + rnd(24)
        box(x, y, 2 + rnd(17), 1, abs(x - mx) < 12 + sin(y) * 7 ? p[10] : p[6])
      }
    }
    // Keep the playable band quieter than the skyline.
    woods.globalAlpha = 0.32
    box(0, 111, W, 49, p[7])
    woods.globalAlpha = 1
    for (let s of [-1, 1]) {
      let edge = s === 1 ? 0 : 479
      if ([0, 4, 7].includes(id)) {
        for (let j = 0; j < 9; j++) {
          let x = edge + s * rnd(28),
            y = 12 + rnd(45)
          line(edge + s * 6, 157, x, y, p[8], 7)
          line(x, y, edge + s * (54 + rnd(40)), y - 26, p[8], 3)
          for (let i = 0; i < 60; i++) {
            let xx = edge + s * rnd(105),
              yy = rnd(32) + max(0, 36 - abs(xx - edge) * 0.5)
            oval(
              xx,
              yy,
              4 + rnd(12),
              3 + rnd(7),
              id === 4 ? [p[6], p[4], p[7]][rnd(3)] : [p[8], p[7]][rnd(2)],
            )
            if (id === 4) box(xx, yy + 4, 6, 2, p[10])
            if (i % 9 === 0) box(xx, yy, 1, 12 + rnd(26), p[7])
          }
        }
      }
      if (id === 5)
        for (let j = 0; j < 4; j++) {
          let x = edge + s * (15 + j * 20),
            y = 91 + rnd(40)
          line(x, 160, x + 8, y, p[7], 3)
          for (let i = -4; i <= 4; i++)
            for (let k = 0; k < 19; k++)
              box(x + 8 + (i * k) / 3, y - k + abs(i) * k * 0.12 + k * k * 0.062, 3, 2, p[7])
        }
      if (id === 7)
        for (let j = 0; j < 12; j++) {
          let x = edge + s * (7 + rnd(69)),
            y = 85 + rnd(70)
          box(x, y, 2, 160 - y, p[8])
          oval(x, y, 6, 3, p[6])
          box(x - 3, y - 2, 3, 1, p[11])
        }
      let x = edge + s * 13,
        top = 48 + rnd(36)
      box(x - 7, top, 15, 160 - top, p[8])
      box(x - 5, top, 7, 160 - top, p[7])
      for (let y = top; y < 154; y += 11) {
        box(x - 6, y, 13, 1, p[8])
        box(x - 5, y + 1, 4, 1, p[9])
        box(x + 4, y + 3, 1, 4, p[9])
      }
      for (let y of [top, top + 7, 145, 153]) {
        box(x - 10, y, 21, 6, p[8])
        box(x - 9, y, 19, 2, p[9])
        box(x - 6, y, 9, 1, p[10])
      }
      if (id === 3 || id === 9)
        for (let i = 0; i < 36; i++)
          box(x - i * 0.18, top - 36 + i, 1 + i * 0.36, 1, i < 22 ? p[10] : p[9])
      const tx = x + s * 9
      line(x, 120, tx, 106, p[8], 3)
      box(tx - 4, 105, 10, 4, p[8])
      box(tx - 4, 105, 10, 1, p[10])
      torches.push([tx, 105])
    }
    ;({ box, line, oval } = painter(flooring))
    box(0, 160, W, 40, p[8])
    for (let y of [160, 165, 171, 179, 188]) {
      for (let x = -rnd(30); x < W;) {
        let width = 13 + rnd(29),
          h = y === 160 ? 4 : y === 165 ? 5 : 7
        let col = mix(p[7], p[9], 0.19 + rnd(35) * 0.01)
        box(x, y, width, h, col)
        box(x + 1, y, width - 2, 1, mix(col, p[10], y === 160 ? 0.65 : 0.27))
        box(x + 1, y + 1, 1, h - 1, p[9])
        box(x + width - 1, y + h - 1, 1, 1, p[8])
        for (let i = 0; i < 6; i++)
          box(x + rnd(width - 4), y + 1 + rnd(h - 1), 1 + rnd(4), 1, i % 2 ? p[7] : p[9])
        x += width + 1
      }
    }
    box(0, 184, W, 1, p[8])
    box(0, 185, W, 1, p[9])
    for (let x = 0; x < W; x += 24) {
      box(x + 1, 188, 22, 12, p[7])
      box(x + 2, 189, 20, 1, p[9])
      box(x + 4, 191, 16, 9, p[8])
      for (let s of [-1, 1]) {
        line(x + 12, 188, x + 17 * s - 5 * s + 12, 197, p[9])
        line(x + 12, 189, x + 12 + 5 * s, 194, p[10])
        line(x + 12 + 5 * s, 194, x + 12, 199, p[9])
      }
      box(x + 11, 193, 3, 3, p[9])
    }
    for (let j = 0; j < 176; j++) grass.push([rnd(W), j < 100 ? 159 : 199, 1 + rnd(6), rnd(8)])
    for (let j = 0; j < 75; j++) particles.push([rnd(W), rnd(160), rnd(90)])
    const item = {
      sky,
      ridge,
      city,
      woods,
      flooring,
      clouds,
      stars,
      windows,
      grass,
      particles,
      torches,
      mx,
      my,
    }
    if (cache.size >= 3) cache.delete(cache.keys().next().value)
    cache.set(id, item)
    return item
  }
  const scene = sheet(),
    old = sheet(),
    frame = sheet()
  let current = -1,
    fade = 1,
    seconds = 0,
    last = null
  function paint(id, t, low) {
    const { p, weather } = themes[id],
      {
        sky,
        ridge,
        city,
        woods,
        flooring,
        clouds,
        stars,
        windows,
        grass,
        particles,
        torches,
        mx,
        my,
      } = build(id)
    const g = scene,
      { box, line, oval } = painter(g),
      phase = (t * tau) / 120
    const blit = (ctx, x = 0, y = 0) => g.drawImage(ctx.canvas, round(x), round(y))
    blit(sky)
    for (let [x, y, k] of stars) {
      const a = sin(k + phase * (18 + (k % 32)))
      if (a > 0.78 && k % 6 === 0) {
        box(x - 1, y, 3, 1, p[2])
        box(x, y - 1, 1, 3, p[2])
      }
      box(x, y, 1, 1, a > 0.5 ? p[3] : a > -0.45 ? p[2] : p[1])
    }
    light(g, mx, my, 45, p[3], 0.095 + 0.04 * sin(phase * 22))
    if (id === 9) oval(mx, my, 31, 31, p[0])
    let shift = round(t * (id === 6 ? 12 : 4)) % 480
    g.globalAlpha = 0.62
    blit(clouds, shift)
    blit(clouds, shift - W)
    g.globalAlpha = 1
    blit(ridge)
    blit(city)
    for (let [x, y, k] of windows)
      box(x, y, 1, 3, sin(k + phase * (28 + (k % 130))) > 0.28 ? p[11] : mix(p[11], p[5], 0.45))
    function mist(y, speed) {
      g.globalAlpha = 0.095
      for (let i = 0; i < 17; i++) {
        let x = ((i * 43 + t * speed) % 720) - 120
        oval(x, y + sin(i * 4 + phase * 7) * 6, 45 + (i % 6) * 9, 3 + (i % 4), p[3])
      }
      g.globalAlpha = 1
    }
    mist(106, 6)
    blit(woods)
    mist(145, 12)
    blit(flooring)
    // Wind moves small branch tips independently from the fixed tree layer.
    for (let i = 0; i < 22; i++) {
      let x = i % 2 ? 8 : 469,
        y = 27 + ((i * 13) % 52)
      let dx = round(2 * sin(i + phase * 31)),
        s = i % 2 ? 1 : -1
      if ([0, 4, 7].includes(id)) {
        let shade = id === 4 ? p[6] : p[7]
        line(x, y, x + s * (15 + (i % 14)) + dx, y - 6 + dx, shade, 2)
        oval(x + s * (15 + (i % 14)) + dx, y - 6 + dx, 4, 2, shade)
      }
    }
    const wind = sin(phase * 36) + 0.5 * sin(phase * 95)
    for (let [x, y, h, k] of grass) {
      if ((id === 5 || id === 2) && k > 2) continue
      line(x, y, x + round(wind * h * 0.34) + (k % 3) - 1, y - h, k % 3 ? p[7] : p[9])
      if (k === 0) box(x + round(wind * h * 0.34) - 1, y - h, 2, 1, id === 4 ? p[10] : p[6])
    }
    for (let [x, y] of torches) {
      let tick = floor(t * 14),
        f = sin((tick * tau * 107) / 1680 + x),
        h = 11 + round(f * 2)
      light(g, x, y - 4, 31 + round(f * 3), p[11], 0.46)
      for (let i = 1; i <= h; i++) {
        let dx = round(sin(i * 0.49 + (tick * tau * 211) / 1680 + x) * i * 0.16 + wind * i * 0.12),
          w = round((h - i) * 0.28)
        box(x + dx - w, y - i, w * 2 + 1, 1, [0, 1, 2, 4, 5].includes(id) ? '#e65324' : p[10])
        if (i < h - 2) box(x + dx - w + 1, y - i, max(1, w * 2 - 1), 1, p[11])
        if (i < h * 0.48) box(x + dx - 1, y - i, 3, 1, '#fff2ab')
      }
      for (let i = 0; i < 5; i++) {
        let dy = (t * 18 + i * 11) % 30
        box(x + sin(i + phase * 70) * 4, y - 9 - dy, 1, 1, p[11])
      }
    }
    if (!low)
      for (let [x, y, k] of particles) {
        let a = phase * (19 + (k % 35)) + k,
          dx = x + sin(a) * 5,
          dy = y + cos(a) * 4
        switch (weather) {
          case 'rain': {
            let rx = (x + W - ((t * 64) % W)) % W,
              ry = (y + t * 240) % 160
            line(rx, ry, rx - 2, ry + 6, p[9])
            break
          }
          case 'snow':
            box(dx, (y + t * (k % 2 ? 16 : 24)) % 160, k % 5 ? 1 : 2, 1, p[3])
            break
          case 'petals': {
            let px = (dx + t * 24 + W) % W,
              py = (y + t * 16) % 160
            box(px, py, 2, 1, '#ffb2ba')
            box(px + 1, py + 1, 1, 1, p[10])
            break
          }
          case 'sand':
          case 'dust':
            box((x + t * (id === 5 ? 80 : 16)) % W, 90 + dy * 0.43, id === 5 ? 5 : 1, 1, p[10])
            break
          case 'spores':
          case 'void':
          case 'cinders': {
            let py = (y + 160 - ((t * (id === 2 ? 40 : 8)) % 160)) % 160
            if (id === 7 && k % 3 === 0) {
              box(dx - 1, py, 3, 1, p[10])
              box(dx, py - 1, 1, 3, p[10])
            } else box(dx, py, 1, id === 2 ? 2 : 1, k % 2 ? p[11] : p[10])
            break
          }
          default:
            if (sin(a) > 0) {
              if (id === 8) {
                dx = (x + t * 8) % W
                dy = (y + 160 - ((t * 8) % 160)) % 160
              } else dy = 90 + dy * 0.43
              if (sin(a) > 0.92) {
                box(dx - 1, dy, 3, 1, p[10])
                box(dx, dy - 1, 1, 3, p[10])
              }
              box(dx, dy, 1, 1, p[11])
            }
        }
      }
    if (!low && id === 6 && t % 8 < 0.28) {
      let x = 302
      for (let j = 0; j < 8; j++) {
        let dx = round(sin(j * 38) * 13)
        line(x, j * 9, x + dx, j * 9 + 9, p[3])
        x += dx
      }
      g.globalAlpha = 0.13 * (1 - (t % 8) / 0.28)
      box(0, 0, W, H, p[3])
      g.globalAlpha = 1
    }
  }
  function draw(c, zone, now, low, events, time, pos, party, transition = true) {
    let id = zone % 10,
      dt = last === null ? 0 : min(0.1, max(0, (now - last) / 1000))
    last = now
    if (!low) seconds = (seconds + dt) % 120
    if (current !== id) {
      // Keep hit flashes out of the background carried into the next region.
      if (current >= 0 && !low && transition) {
        old.drawImage(scene.canvas, 0, 0)
        fade = 0
      }
      current = id
    }
    fade = low || !transition ? 1 : min(1, fade + dt / 0.65)
    paint(id, low ? 0 : seconds, low)
    frame.drawImage(scene.canvas, 0, 0)
    if (fade < 1) {
      frame.globalAlpha = 1 - fade * fade * (3 - 2 * fade)
      frame.drawImage(old.canvas, 0, 0)
      frame.globalAlpha = 1
    }
    if (!low)
      for (let [at, , , , actor, hits, skill] of events.slice(-5)) {
        let age = time - at
        if (age < 0 || age > 0.32 || actor < 0) continue
        let color =
          actor >= 3
            ? '#f37862'
            : [
                '#ff9442',
                '#ffe37e',
                '#7dd7ff',
                '#7dffae',
                '#e5667b',
                '#aa74ff',
                '#ff8034',
                '#8ae698',
                '#ffde98',
                '#ee5b48',
              ][party[actor]]
        if (!color) continue
        if (skill) {
          // A stable hue variation distinguishes skills within the same hero kit.
          const hash = [...String(skill)].reduce((n, ch) => (n * 31 + ch.codePointAt(0)) >>> 0, 0)
          color = mix(color, ['#ffee85', '#67eaf7', '#ff8366', '#b58fff'][hash % 4], 0.3)
        }
        for (let [i, delta] of hits) {
          if (!pos[i] || !delta) continue
          let x = (pos[i][0] * 480) / 304,
            y = (pos[i][1] * 1000) / 563 - 20
          light(frame, x, y, skill ? 66 : 32, color, (skill ? 0.55 : 0.24) * (1 - age / 0.32))
          if (age < 0.09) light(frame, x, y, 16, '#fff8cd', 0.5 * (1 - age / 0.09))
        }
      }
    c.drawImage(frame.canvas, 0, 0, c.canvas.width, c.canvas.height)
  }
  return {
    themes,
    draw,
    preview(id, t = 0) {
      paint(id, t % 120, false)
      return scene.canvas
    },
  }
})()
