// Pixel coordinates are relative to the midpoint between the boots.
window.loadBram = async function (url) {
  const atlas = new Image()
  atlas.src = url
  await atlas.decode()
  window.initBram(atlas)
}

window.initBram = function (atlas) {
  // Tight atlas bounds and planted-foot anchors, in source pixels.
  const frames = [
    [38, 5, 299, 400, 231, 397],
    [448, 5, 298, 400, 638, 397],
    [859, 38, 312, 367, 1041, 397],
    [4, 477, 372, 335, 225, 806],
    [425, 423, 312, 389, 584, 806],
    [810, 486, 441, 326, 968, 802],
    [24, 906, 403, 332, 177, 1229],
    [433, 859, 327, 379, 610, 1229],
    [832, 833, 376, 405, 1046, 1229],
  ]
  // Each pose keeps the shield on the far arm. Reuse the unobstructed bronze
  // face from the guard pose so crossed arms never get enlarged with it.
  const shields = [
    [309, 177, 26, 46],
    [716, 177, 26, 46],
    [1150, 151, 36, 50],
    [340, 609, 31, 46],
    [713, 603, 33, 46],
    [1063, 627, 22, 41],
    [307, 1028, 23, 43],
    [729, 994, 31, 46],
    [1132, 1007, 32, 47],
  ]
  const shieldScale = 1.5
  const battleScale = 0.82
  function withShield([x, y, w, h], index, factor) {
    const [cx, cy, rx, ry] = shields[index]
    const sprite = document.createElement('canvas')
    sprite.width = w + 72
    sprite.height = h
    const ctx = sprite.getContext('2d')
    ctx.drawImage(atlas, x, y, w, h, 0, 0, w, h)
    ctx.save()
    ctx.translate(-x, -y)
    // Keep the near arm in front during thrust, follow-through and salute.
    if ([5, 6, 8].includes(index)) {
      ctx.beginPath()
      if (index === 5) ctx.rect(1000, 579, 180, 190)
      if (index === 6) {
        ctx.moveTo(242, 900)
        ctx.lineTo(430, 900)
        ctx.lineTo(430, 1160)
        ctx.closePath()
      }
      if (index === 8) {
        ctx.moveTo(988, 1024)
        ctx.lineTo(1196, 860)
        ctx.lineTo(1240, 1130)
        ctx.lineTo(988, 1130)
        ctx.closePath()
      }
      ctx.clip()
    }
    ctx.translate(cx, cy)
    ctx.rotate(-0.16)
    ctx.scale((rx * factor) / 35, (ry * factor) / 49)
    ctx.beginPath()
    ctx.ellipse(0, 0, 35, 49, 0, 0, Math.PI * 2)
    ctx.clip()
    ctx.rotate(0.16)
    ctx.drawImage(atlas, -1123, -146)
    ctx.restore()
    // Discard faint matte pixels before scaling down for battle.
    if (ctx.surface) {
      ctx.surface.cutoff(100, false)
      return sprite
    }
    const rgba = ctx.getImageData(0, 0, sprite.width, h)
    for (let i = 3; i < rgba.data.length; i += 4) if (rgba.data[i] < 100) rgba.data[i] = 0
    ctx.putImageData(rgba, 0, 0)
    return sprite
  }
  const vanguard = atlas.surface ? [] : frames.map((frame, i) => withShield(frame, i, shieldScale / battleScale))
  const fitting = frames.slice(0, 2).map((frame, i) => withShield(frame, i, shieldScale))
  const basic = (s) => s.bramSkin == null && !s.uniform
  function portrait(ctx, s, rank, x, y, w, h) {
    if (basic(s)) ctx.drawImage(vanguard[0], 142, 2, 98, 105, x, y, w, h)
    else
      ctx.drawImage(
        cell(0, rank, s.bramSkin, s.uniform),
        93 * detail,
        47 * detail,
        20 * detail,
        21 * detail,
        x,
        y,
        w,
        h,
      )
  }
  function paintVanguard(ctx, id, t, height, wardrobe) {
    const idle = Math.floor(t * 2.5) % 2
    const index = [idle, 2, 4, 5, 6, 8, 3, 8, 6, 7][id]
    const [left, top, , h, ax, ay] = frames[index]
    const sprite = (wardrobe ? fitting : vanguard)[index]
    const scale = height / 500
    ctx.imageSmoothingEnabled = true
    ctx.imageSmoothingQuality = 'high'
    ctx.drawImage(
      sprite,
      Math.round((left - ax) * scale),
      Math.round((top - ay) * scale),
      Math.round(sprite.width * scale),
      Math.round(h * scale),
    )
  }
  const detail = 3
  const cache = new Map()
  function cell(id, rank, skin, uniform, phase = 0) {
    const key = [id, rank, skin, uniform, phase].join('/')
    if (cache.has(key)) return cache.get(key)
    const tile = document.createElement('canvas')
    tile.width = 208 * detail
    tile.height = 150 * detail
    let b = tile.getContext('2d', { willReadFrequently: true })
    b.scale(detail, detail)
    b.translate(94, 48)
    const colors = {
      k: '0b1025',
      n: '1b1437',
      b: '362966',
      m: '4861a1',
      s: '5dbdda',
      i: 'b5ffff',
      w: 'fffef2',
      a: '854128',
      g: 'dc8835',
      y: 'ffce60',
      l: 'fff6b2',
      r: '661042',
      c: 'd81551',
      h: 'ff503c',
      f: 'b35841',
      p: 'f29660',
      u: 'ffce92',
      e: '58efff',
      t: '6b71ae',
      v: '92cfe9',
    }
    if (skin === 1) Object.assign(colors, { m: '99502b', s: 'ec9c3e', i: 'ffe397' })
    if (skin === 0) Object.assign(colors, { r: '142b6e', c: '195ab1', h: '47bfff' })
    if (uniform === 1) Object.assign(colors, { r: '134a78', c: '1388ac', h: '46e8ff' })
    if (uniform === 2) Object.assign(colors, { r: '431961', c: '8a35bd', h: 'eb70ff' })
    function block(color, x, y, w = 1, h = 1) {
      b.fillStyle = '#' + colors[color]
      b.fillRect(x, y, w, h)
    }
    // Scanline fill keeps the intersections hard at native resolution.
    function poly(color, ...points) {
      // Match the finer face grid on the costume without changing pose coordinates.
      const grid = b.getTransform().a === detail ? detail : 1
      const xy = grid === 1 ? points : points.map((v) => v * grid)

      const ys = xy.filter((_, i) => i % 2)
      for (let y = Math.min(...ys); y < Math.max(...ys); y++) {
        const xs = []
        for (let i = 0, j = xy.length - 2; i < xy.length; j = i, i += 2) {
          const a = xy[i + 1],
            z = xy[j + 1]
          if (a > y !== z > y) xs.push(Math.round(xy[i] + ((xy[j] - xy[i]) * (y + 0.5 - a)) / (z - a)))
        }
        xs.sort((a, b) => a - b)
        for (let j = 0; j < xs.length; j += 2)
          block(color, xs[j] / grid, y / grid, (xs[j + 1] - xs[j]) / grid, 1 / grid)
      }
    }
    function stamp(x, y, rows) {
      rows.forEach((line, j) =>
        [...line].forEach((ch, i) => {
          if (colors[ch]) block(ch, x + i, y + j)
        }),
      )
    }
    // Each key pose places the hips, head and sword relative to planted feet.
    const [lean, bob, hx, hy, angle] = [
      [3, 0, -18, 48, 2.57],
      [-3, 6, -14, 43, 2.73],
      [-5, 1, -15, 16, -1.43],
      [15, 11, 29, 32, -0.08],
      [6, 7, 12, 37, 0.35],
      [-4, 0, -13, 19, -1.19],
      [-3, 4, -20, 29, -2.65],
      [6, 4, 18, 16, -0.72],
      [8, 8, 16, 44, 0.52],
      [2, 4, -9, 48, 2.85],
    ][id]
    const breath = id === 0 ? [0, 0, 1, 1, 2, 2, 1, 1][phase] : 0
    const drive = [3, 7, 8].includes(id)
    const wave = [0, 2, 4, 3, 0, -2, -4, -3][phase]
    // Cloth waves travel away from the collar in three overlapping folds.
    b.save()
    b.translate(lean, bob + breath)
    const tip = (drive ? 12 : 31) + wave
    const mid = (drive ? 12 : 22) - Math.round(wave * 0.6)
    poly(
      'r',
      6,
      14,
      -8,
      12,
      -26,
      mid,
      -42,
      tip,
      -72,
      tip + 12,
      -39,
      tip + 7,
      -45,
      tip + 13,
      -24,
      mid + 14,
      -13,
      35,
      2,
      30,
    )
    poly('c', 3, 14, -8, 12, -28, mid, -40, tip, -69, tip + 10, -38, tip + 4, -26, mid + 6, -14, mid + 7)
    poly('h', 3, 14, -11, 12, -26, mid, -38, tip, -25, mid + 3, -8, 16)
    poly('c', -9, 21, -21, mid + 10, -39, tip + 12, -23, mid + 13, -12, 33)
    poly('h', 0, 14, -19, 12 - wave, -32, 17 - wave, -62, 15 + wave, -34, 20 - wave, -20, 16 - wave)
    poly('y', -12, 14, -22, mid - 1, -15, 14)
    b.restore()
    // Long staggered stance. Keep both soles at y=94 through the lunge.
    for (const side of [-1, 1]) {
      const front = side === 1
      const x = front ? (drive ? 30 : 17) : drive ? -30 : -21
      const knee = front ? x + 5 : x + (drive ? 18 : 13)
      const hip = lean - 5 + side * 4
      const y = (front ? 63 : 66) + Math.round(bob / 2)
      poly('n', hip - 6, 40 + bob, hip + 6, 39 + bob, knee + 4, y, knee - 4, y + 3)
      poly('b', hip - 3, 43 + bob, hip + 5, 41 + bob, knee + 4, y, knee, y)
      poly('m', hip + 4, 43 + bob, hip + 6, 42 + bob, knee + 4, y)
      poly('n', knee - 4, y, knee + 4, y, x + 2, 89, x + 11, 92, x + 11, 94, x - 4, 94, x - 4, 88)
      poly('b', knee - 5, y + 2, knee + 3, y + 1, x + 1, 87, x - 4, 88)
      poly('m', knee - 1, y + 3, knee + 4, y, x + 2, 87, x - 1, 85)
      poly('e', knee + 3, y + 2, knee + 5, y, x + 2, 86)
      poly('s', knee - 5, y, knee + 2, y - 3, knee + 5, y, knee - 1, y + 5)
      poly('i', knee - 4, y, knee + 3, y - 3, knee + 4, y - 1)
      poly('b', knee - 5, y, knee, y + 2, knee - 1, y + 6)
      block('g', x - 3, 87, 6, 1)
      poly('m', x - 2, 89, x + 3, 89, x + 10, 92, x + 3, 92)
      block('e', x + 6, 91, 4)
      block('k', x - 4, 93, 15)
    }
    b.translate(lean, bob + breath)
    // Narrow ribcage, inset waist and diagonal sash.
    poly('n', -9, 17, 7, 13, 12, 19, 6, 29, 1, 37, 5, 47, -5, 44, -15, 50, -10, 37)
    poly('b', -7, 17, 7, 14, 12, 19, 6, 28, -3, 38, -7, 29)
    poly('m', -4, 18, 9, 16, 12, 20, 5, 27, -4, 24)
    poly('s', 2, 18, 11, 17, 12, 20, 6, 24)
    poly('i', 6, 18, 13, 17, 11, 20)
    poly('e', 5, 26, 12, 20, 8, 26)
    for (let j = 0; j < 3; j++) {
      const y = 24 + 4 * j
      poly('k', -6, y, 4 - j * 2, y + 4, 9 - j * 2, y + 1, 3 - j * 2, y + 6)
      poly('m', 3 - j * 2, y + 5, 9 - j * 2, y + 1, 5 - j * 2, y + 6)
    }
    poly('r', -11, 36, 3, 38, 1, 43, -8, 44, -28, 59, -15, 43, -24, 49)
    poly('h', -11, 36, 4, 38, 1, 40, -10, 39, -22, 46)
    poly('c', -6, 42, 1, 40, -3, 59, -7, 53, -11, 62)
    block('g', -3, 38, 5, 4)
    block('l', -2, 38, 3)
    block('k', -2, 39, 3, 2)
    block('e', -1, 39)
    // Draw the collar behind the jaw. Each face pixel is a third of a body cell.
    poly('r', -7, 12, 4, 11, 13, 14, 10, 18, 3, 20, -7, 17)
    poly('c', -7, 11, 5, 12, 13, 14, 9, 17, 3, 17)
    poly('h', -7, 11, 5, 12, 13, 14, 5, 14)
    block('y', 10, 15, 2)
    b.save()
    b.translate(-3, -1)
    b.scale(1 / detail, 1 / detail)
    Object.assign(colors, {
      D: '412139',
      F: '9e4550',
      P: 'dc7658',
      U: 'ffb37c',
      L: 'ffe1ae',
      T: '454677',
      V: '858fc2',
      I: 'bed9f4',
      W: 'eefaff',
      E: '2682a4',
    })
    // Three-quarter view. The far cheek almost disappears behind the bridge.
    poly(
      'D',
      14,
      20,
      42,
      11,
      47,
      20,
      46,
      28,
      48,
      31,
      45,
      33,
      44,
      39,
      40,
      44,
      35,
      44,
      24,
      39,
      19,
      36,
      14,
      38,
    )
    poly('P', 17, 23, 40, 13, 46, 20, 45, 28, 47, 31, 44, 33, 43, 39, 40, 43, 35, 42, 25, 36)
    poly('U', 24, 19, 42, 14, 45, 22, 44, 29, 46, 31, 43, 33, 42, 39, 39, 42, 34, 40, 27, 34)
    poly('L', 28, 29, 37, 28, 34, 33, 30, 34)
    poly('L', 39, 26, 41, 29, 43, 32, 40, 32)
    poly('F', 36, 32, 41, 32, 39, 33)
    poly('F', 26, 34, 35, 41, 40, 43, 35, 43, 28, 39)
    poly('D', 33, 37, 37, 35, 43, 35, 42, 36, 37, 36)
    block('L', 37, 38, 4)
    // Eyebrows and eyes
    poly('P', 24, 17, 36, 20, 39, 26, 28, 24)
    poly('D', 25, 20, 32, 21, 38, 24, 37, 25, 30, 23)
    poly('D', 41, 24, 46, 20, 46, 22, 42, 25)
    poly('k', 27, 24, 33, 24, 38, 26, 36, 29, 31, 29)
    poly('w', 29, 25, 36, 26, 35, 29, 31, 28)
    block('E', 33, 25, 3, 4)
    block('k', 34, 25, 2, 3)
    block('e', 33, 28, 2)
    block('w', 33, 25)
    poly('k', 41, 26, 46, 23, 45, 28, 42, 29)
    block('E', 42, 26, 2, 3)
    block('w', 42, 26)
    block('i', 43, 28)
    // Ear and clasp
    poly('F', 17, 24, 23, 26, 24, 34, 19, 33, 16, 28)
    poly('U', 17, 25, 22, 26, 22, 29, 19, 27, 20, 31)
    block('y', 19, 32, 2, 4)
    block('l', 19, 32)
    // Swept silver locks. Cool shadows separate the fringe from the brow.
    poly(
      'T',
      14,
      14,
      29,
      7,
      43,
      9,
      50,
      18,
      46,
      16,
      47,
      22,
      41,
      17,
      38,
      23,
      36,
      17,
      29,
      22,
      30,
      18,
      25,
      25,
      24,
      32,
      21,
      24,
      16,
      24,
      19,
      34,
      12,
      31,
      14,
      35,
      6,
      31,
      10,
      26,
      3,
      27,
      11,
      20,
      4,
      21,
    )
    poly(
      'V',
      3,
      10,
      15,
      12,
      10,
      4,
      23,
      9,
      31,
      3,
      44,
      8,
      52,
      15,
      47,
      14,
      49,
      20,
      41,
      14,
      39,
      20,
      37,
      14,
      31,
      20,
      34,
      14,
      25,
      21,
      24,
      28,
      20,
      21,
      15,
      23,
      15,
      30,
      11,
      27,
      7,
      28,
      13,
      20,
      3,
      23,
      9,
      17,
    )
    poly(
      'I',
      1,
      12,
      14,
      13,
      8,
      5,
      19,
      8,
      25,
      2,
      25,
      7,
      39,
      2,
      36,
      6,
      46,
      7,
      53,
      14,
      43,
      11,
      47,
      17,
      39,
      12,
      39,
      17,
      36,
      12,
      28,
      18,
      30,
      13,
      21,
      23,
      22,
      18,
      14,
      21,
      11,
      25,
      12,
      18,
      5,
      21,
      11,
      16,
    )
    poly(
      'W',
      8,
      12,
      18,
      12,
      12,
      6,
      22,
      9,
      25,
      4,
      25,
      8,
      37,
      3,
      33,
      8,
      44,
      7,
      50,
      12,
      40,
      10,
      43,
      14,
      36,
      10,
      28,
      14,
      31,
      10,
      20,
      17,
      22,
      12,
      12,
      17,
      15,
      14,
    )
    poly('w', 18, 8, 23, 9, 26, 7, 24, 11, 18, 13, 21, 10)
    poly('w', 29, 9, 38, 6, 33, 9)
    poly('i', 5, 14, 12, 16, 8, 16)
    poly('I', 11, 26, 15, 22, 13, 29)
    poly('V', 13, 30, 18, 33, 16, 36)
    b.restore()
    b.save()
    b.translate(drive ? -13 : id === 1 ? 13 : 19, id === 1 ? 13 : 23)
    poly('k', -11, 4, 0, -2, 11, 3, 10, 19, 5, 26, 0, 30, -8, 23, -11, 15)
    poly('g', -10, 4, 0, -1, 10, 4, 9, 19, 4, 25, 0, 28, -7, 22, -10, 15)
    poly('y', -10, 4, 0, -1, 10, 4, 9, 12, 0, 26, -8, 17)
    poly('n', -8, 5, 0, 1, 8, 5, 7, 18, 0, 25, -6, 19)
    poly('b', 0, 2, 8, 5, 6, 17, 0, 23)
    stamp(-6, 5, [
      '...g..y...y',
      '...yyyyyyyy',
      '..yylllllyg',
      '.ygyyykgyyyy',
      'gygylyyyyyyg',
      '.ggyyyg..gg',
      '..gyyyyyl',
      '.ggyyyyg',
      'ggyyyyy..yy',
      '.gyyygyyyy',
      'gyyyg..g',
      'ggyy...gg',
      '.gyy...gyy',
      '..ggg',
      '....gg',
    ])
    block('l', -1, 0, 3)
    for (const x of [-9, 8]) block('l', x, 5)
    b.restore()
    // The near arm has a separate elbow for each direction of travel.
    const sx = drive ? 1 : -7
    const ex = drive ? 13 : -19,
      ey = drive ? 29 : hy < 22 ? 25 : 35
    poly('n', sx - 5, 19, sx + 5, 21, ex + 4, ey + 3, ex - 4, ey + 1)
    poly('b', ex - 5, ey, ex + 4, ey - 3, hx + 3, hy, hx - 3, hy + 2)
    poly('m', ex - 4, ey, ex + 2, ey - 2, hx + 1, hy, hx - 3, hy)
    poly('i', ex - 4, ey, ex - 1, ey - 1, hx - 3, hy)
    b.save()
    b.translate(sx, 0)
    poly('n', -10, 24, -6, 16, 1, 14, 6, 18, 5, 26, -4, 28)
    poly('b', -10, 24, -6, 16, 1, 14, 6, 18, 3, 23, -3, 26)
    poly('m', -10, 23, -6, 16, 2, 14, 5, 18, -2, 18)
    poly('s', -9, 21, -5, 15, 2, 14, 4, 16, -3, 17)
    poly('w', -6, 16, 1, 13, 5, 16, 0, 15)
    poly('g', -10, 24, -2, 21, 5, 22, 4, 24, -2, 23)
    block('l', -4, 21, 4)
    block('e', 2, 17, 2, 3)
    b.restore()
    b.save()
    // Draw on an integer grid first. Nearest-neighbour rotation keeps the blade crisp.
    const blade = document.createElement('canvas')
    blade.width = 70
    blade.height = 20
    const body = b
    b = blade.getContext('2d')
    b.translate(10, 10)
    block('a', -8, -2, 15, 4)
    block('y', -9, -2, 3, 4)
    poly('k', 4, -5, 48, -4, 57, 0, 48, 5, 4, 5)
    poly('s', 6, -4, 48, -3, 56, 0, 47, 4, 6, 4)
    poly('w', 6, -4, 48, -3, 56, 0, 47, -1, 7, 0)
    poly('m', 7, 0, 54, 0, 46, 3, 7, 3)
    block('i', 8, 0, 37)
    poly('b', 6, -2, 19, 0, 6, 2)
    poly('g', 3, -9, 8, -6, 7, 0, 8, 6, 3, 9, 5, 3, 5, -3)
    block('y', 5, -7, 2, 14)
    block('n', 4, -2, 5, 5)
    block('e', 5, -1, 3, 3)
    block('w', 6, -1)
    b = body
    b.translate(hx, hy)
    b.rotate(angle)
    b.imageSmoothingEnabled = false
    b.drawImage(blade, -10, -10)
    b.restore()
    block('k', hx - 4, hy - 3, 8, 7)
    block('m', hx - 3, hy - 3, 6, 6)
    block('i', hx - 3, hy - 3, 5, 2)
    for (let i = -2; i <= 2; i += 2) block('s', hx + i, hy, 1, 2)
    // One-pixel contour and a hard alpha cutoff for rotated parts.
    if (b.surface) {
      b.surface.cutoff(128, true)
    } else {
      const data = b.getImageData(0, 0, tile.width, tile.height)
      const d = data.data,
        stride = tile.width * 4
      const src = d.slice()
      for (let i = 3; i < d.length; i += 4) {
        if (src[i] >= 128) d[i] = 255
        else if (src[i - 4] >= 128 || src[i + 4] >= 128 || src[i - stride] >= 128 || src[i + stride] >= 128)
          d.set([10, 13, 34, 255], i - 3)
        else d[i] = 0
      }
      b.putImageData(data, 0, 0)
    }
    if (cache.size > 32) cache.clear()
    cache.set(key, tile)
    return tile
  }
  function pose(action, hit) {
    const d = action?.age ?? 999
    if (d < -360 || d > 260) return hit < 188 ? 1 : 0
    if (!action.skill)
      return d < -240
        ? 0
        : d < -175
          ? 6
          : d < -90
            ? 2
            : d < -36
              ? 7
              : d < 55
                ? 3
                : d < 125
                  ? 8
                  : d < 205
                    ? 9
                    : 0
    switch (action.variant) {
      case 0:
        return d < -40 ? 2 : 4
      case 1:
        return 1
      case 2:
        return d < -115 ? 5 : d < -25 ? 2 : 3
      case 3:
        return d < -100 ? 4 : 1
      case 4:
        return d < -140 ? 2 : 5
      case 5:
        return d < -100 ? 4 : 5
    }
    return 0
  }
  function paint(ctx, s, id, rank, x, y, height, fittingRoom = false) {
    const t = s.clock / 1000
    const scale = Math.max(1, Math.round(height / 120))
    ctx.save()
    ctx.translate(Math.round(x), Math.round(y))
    ctx.imageSmoothingEnabled = false
    ctx.save()
    ctx.scale(height / 570, height / 570)
    if (rank > 0) {
      ctx.save()
      ctx.translate(0, -305)
      ctx.strokeStyle = s.bramSkin === 1 ? '#ffb532' : '#ffdf99'
      ctx.fillStyle = rank === 4 ? '#aeedff' : '#ffe3a6'
      ctx.lineWidth = 3
      ctx.rotate(0.13 * t)
      for (let k = 0; k < rank; k++) {
        ctx.beginPath()
        ctx.arc(0, 0, 184 + k * 6, 0.18, 2.35)
        ctx.stroke()
        ctx.rotate((Math.PI * 2) / rank)
      }
      for (let k = 0; k < rank * 2; k++) {
        ctx.rotate(Math.PI / rank)
        const size = rank === 4 ? 22 : 10
        ctx.beginPath()
        ctx.moveTo(0, -198 - size)
        ctx.lineTo(7, -198)
        ctx.lineTo(0, -198 + size)
        ctx.lineTo(-7, -198)
        ctx.fill()
      }
      ctx.restore()
    }
    ctx.restore()
    if (basic(s)) paintVanguard(ctx, id, t, height, fittingRoom)
    else {
      const tile = cell(id, rank, s.bramSkin, s.uniform, Math.floor(t * 8) % 8)
      ctx.drawImage(
        tile,
        -94 * scale,
        -142 * scale,
        (tile.width * scale) / detail,
        (tile.height * scale) / detail,
      )
    }
    ctx.restore()
  }
  const preview = document.createElement('canvas')
  preview.width = preview.height = 640
  function wardrobe(s) {
    const ctx = preview.getContext('2d')
    const bg = ctx.createRadialGradient(320, 250, 20, 320, 270, 410)
    bg.addColorStop(0, s.bramSkin === 1 ? '#74482d' : '#294672')
    bg.addColorStop(1, '#080c1c')
    ctx.fillStyle = bg
    ctx.fillRect(0, 0, 640, 640)
    ctx.strokeStyle = '#b69560'
    ctx.strokeRect(10.5, 10.5, 619, 619)
    for (let k = 0; k < 46; k++) {
      ctx.fillStyle = k % 3 ? '#92ccf9' : '#ffdc84'
      ctx.fillRect(
        24 + ((k * 173) % 588),
        600 - ((s.clock * 0.025 + 131 * k) % 570),
        2 + (k % 3),
        2 + (k % 3),
      )
    }
    ctx.beginPath()
    ctx.ellipse(338, 583, 232, 26, 0, 0, Math.PI * 2)
    ctx.stroke()
    paint(ctx, s, 0, s.rank, 378, 586, 511, true)
    if (preview.surface) return preview.surface
    return preview.toDataURL('image/png').split(',')[1]
  }
  window.bramHD = { battleScale, basic, portrait, pose, paint, wardrobe }
}
