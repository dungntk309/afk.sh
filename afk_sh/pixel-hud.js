// Five-bit scanlines. Vietnamese vowel modifiers and tones occupy separate rows.
window.PixelHUD = (() => {
  const font = {
    A: [14, 17, 17, 31, 17, 17, 17],
    B: [30, 17, 17, 30, 17, 17, 30],
    C: [15, 16, 16, 16, 16, 16, 15],
    D: [30, 17, 17, 17, 17, 17, 30],
    Đ: [30, 9, 9, 29, 9, 9, 30],
    E: [31, 16, 16, 30, 16, 16, 31],
    F: [31, 16, 16, 30, 16, 16, 16],
    G: [15, 16, 16, 23, 17, 17, 15],
    H: [17, 17, 17, 31, 17, 17, 17],
    I: [14, 4, 4, 4, 4, 4, 14],
    J: [7, 2, 2, 2, 2, 18, 12],
    K: [17, 18, 20, 24, 20, 18, 17],
    L: [16, 16, 16, 16, 16, 16, 31],
    M: [17, 27, 21, 21, 17, 17, 17],
    N: [17, 25, 25, 21, 19, 19, 17],
    O: [14, 17, 17, 17, 17, 17, 14],
    P: [30, 17, 17, 30, 16, 16, 16],
    Q: [14, 17, 17, 17, 21, 18, 13],
    R: [30, 17, 17, 30, 20, 18, 17],
    S: [15, 16, 16, 14, 1, 1, 30],
    T: [31, 4, 4, 4, 4, 4, 4],
    U: [17, 17, 17, 17, 17, 17, 14],
    V: [17, 17, 17, 17, 17, 10, 4],
    W: [17, 17, 17, 21, 21, 21, 10],
    X: [17, 17, 10, 4, 10, 17, 17],
    Y: [17, 17, 10, 4, 4, 4, 4],
    Z: [31, 1, 2, 4, 8, 16, 31],
    0: [14, 17, 19, 21, 25, 17, 14],
    1: [4, 12, 4, 4, 4, 4, 14],
    2: [14, 17, 1, 2, 4, 8, 31],
    3: [30, 1, 1, 14, 1, 1, 30],
    4: [2, 6, 10, 18, 31, 2, 2],
    5: [31, 16, 16, 30, 1, 1, 30],
    6: [14, 16, 16, 30, 17, 17, 14],
    7: [31, 1, 2, 4, 8, 8, 8],
    8: [14, 17, 17, 14, 17, 17, 14],
    9: [14, 17, 17, 15, 1, 1, 14],
    '/': [1, 1, 2, 4, 8, 16, 16],
    '%': [25, 25, 2, 4, 8, 19, 19],
    '.': [0, 0, 0, 0, 0, 6, 6],
    ':': [0, 6, 6, 0, 6, 6, 0],
    '-': [0, 0, 0, 31, 0, 0, 0],
    '✦': [4, 4, 14, 31, 14, 4, 4],
    '+': [0, 4, 4, 31, 4, 4, 0],
    '?': [14, 17, 1, 2, 4, 0, 4],
    ' ': [],
    '·': [0, 0, 0, 4, 0, 0, 0],
  }
  const marks = {
    768: [8, 4],
    769: [2, 4],
    770: [4, 10],
    771: [9, 18],
    774: [10, 4],
    777: [6, 2, 4],
  }
  const glyphs = new Map()
  function glyph(ch) {
    if (glyphs.has(ch)) return glyphs.get(ch)
    const [base, ...accents] = ch.normalize('NFD')
    const dots = []
    function rows(data, dy) {
      data.forEach((bits, y) => {
        for (let x = 0; x < 5; x++) if (bits & (16 >> x)) dots.push([x, y + dy])
      })
    }
    rows(font[base] || font['?'], 0)
    let top = -1
    for (let code of accents
      .map((a) => a.charCodeAt(0))
      .sort((a, b) => Number(![770, 774].includes(a)) - Number(![770, 774].includes(b)))) {
      if (code === 795) dots.push([4, -1], [5, -2])
      else if (code === 803) dots.push([2, 8])
      else if (marks[code]) {
        top -= marks[code].length
        rows(marks[code], top)
        top--
      }
    }
    glyphs.set(ch, dots)
    return dots
  }
  const black = '#0b0b19',
    edge = '#504057',
    gold = '#ffc968',
    paper = '#fff0ce',
    dim = '#b6b4cb'
  const colors = {
    k: black,
    w: paper,
    u: '#9eeaff',
    b: '#4183cb',
    n: '#284679',
    r: '#a1283c',
    p: '#ff5a50',
    o: '#d87635',
    y: gold,
    g: '#a47647',
    l: '#fff4a5',
    v: '#78607a',
    s: '#39334c',
  }
  const icons = {
    flag: '..yy/.ylo/..gppprrrr/..gpopppprr/..gpppppr/..gprrrr/..g...rr/..g/..g/.ygy/ggggg',
    skull: '..wwwww/.wwwwwww/wwwwwwwww/wwwvwwwww/wkkkwkkkw/wkkkwkkkw/.vvvkvvv/..wwwww/..w.w.w',
    clock:
      'gyyyyyyyg/.wwwwwww/.wyyyyyw/..woyow/...www/....y/...wkw/..wkykw/.wkoyokw/.wyyyyyw/gyyyyyyyg',
    heart: '.rrr.rrr./rpwwppppr/rpwpppppr/rpppppprr/.rpppprr/..rpppr/...rpr/....r',
    gem: '....u/...uwu/..uwubu/.uwubbbn/uwubbbbbn/.ubbbnnn/..ubnnn/...unn/....n',
    lock: '..vvvvv/.vv...vv/.v.....v/vvvvvvvvv/vsssssssv/vsskkkssv/vsssksssv/vsssksssv/vvvvvvvvv',
  }
  function floating(c, str, cx, cy, z, color, width) {
    const letters = [...String(str).toUpperCase().normalize('NFC')]
    const units = letters.length * 6 - 1
    z = Math.max(1, Math.min(Math.round(z), Math.floor(width / units)))
    const w = units * z
    const x = Math.max(4, Math.min(c.canvas.width - w - 4, Math.round(cx - w / 2)))
    const y = Math.round(cy - 3.5 * z)
    for (const pad of [Math.max(2, z - 1), 0]) {
      c.fillStyle = pad ? black : color
      letters.forEach((ch, i) => {
        for (let [u, v] of glyph(ch))
          c.fillRect(x + (6 * i + u) * z - pad, y + v * z - pad, z + 2 * pad, z + 2 * pad)
      })
    }
  }
  function draw(c, s, featured, names, zone) {
    c.save()
    c.setTransform(1, 0, 0, 1, 0, 0)
    c.imageSmoothingEnabled = false
    function box(x, y, w, h, color) {
      c.fillStyle = color
      c.fillRect(x, y, w, h)
    }
    function icon(key, x, y, z) {
      icons[key].split('/').forEach((row, j) =>
        [...row].forEach((k, i) => {
          if (colors[k]) box(x + i * z, y + j * z, z, z, colors[k])
        }),
      )
    }
    function text(str, x, y, z, color, width, align = 'left') {
      const letters = [...String(str).toUpperCase().normalize('NFC')]
      const units = letters.length * 6 - 1
      z = Math.min(z, Math.max(1, Math.floor(width / units)))
      if (align === 'right') x -= units * z
      if (align === 'center') x -= Math.floor((units * z) / 2)
      c.fillStyle = color
      for (let ch of letters) {
        for (let [u, v] of glyph(ch)) c.fillRect(x + u * z, y + v * z, z, z)
        x += 6 * z
      }
    }
    function frame(x, y, w, h, trim) {
      function cut(d, col) {
        box(x + d + 6, y + d, w - 2 * d - 12, h - 2 * d, col)
        box(x + d, y + d + 6, w - 2 * d, h - 2 * d - 12, col)
        box(x + d + 3, y + d + 3, w - 2 * d - 6, h - 2 * d - 6, col)
      }
      cut(0, black)
      cut(3, trim)
      cut(6, '#1e1a30')
      box(x + 9, y + 6, w - 18, 3, '#352b44')
      box(x + 9, y + h - 10, w - 18, 4, '#151224')
      for (const a of [x + 6, x + w - 12])
        for (const b of [y + 6, y + h - 12]) {
          box(a, b, 6, 6, '#855134')
          box(a, b, 4, 4, gold)
        }
    }
    function bar(x, y, w, h, value, shade, fill, top) {
      box(x - 3, y - 3, w + 6, h + 6, black)
      box(x, y, w, h, '#353049')
      const n = Math.min(w, Math.max(0, Math.round(value * w)))
      box(x, y, n, h, shade)
      box(x, y, n, h - 3, fill)
      box(x, y, n, 3, top)
      for (let i = 1; i < 10; i++) box(x + Math.floor((w * i) / 10), y, 2, h, black)
    }
    const pct = (n) => (n > 0 ? Math.max(1, Math.round(n * 100)) + '%' : '0%')
    const stage = 'ẢI ' + String(s.stage).padStart(2, '0')
    frame(9, 8, 449, 93, '#977049')
    icon('flag', 27, 26, 5)
    text(stage, 95, 32, 3, gold, 114)
    text(s.zoneName || zone, 222, 33, 3, paper, 220)
    box(94, 58, 346, 2, edge)
    box(210, 31, 2, 22, edge)
    if (s.position) {
      const [cycle, turn] = s.position
      text('VÒNG ' + cycle, 95, 71, 3, dim, 120)
      text('TURN ' + turn + '/5', 235, 71, 3, paper, 144)
      for (let i = 1; i <= 5; i++) {
        const x = 378 + i * 11
        box(x, 74, 8, 16, i <= turn ? gold : edge)
        if (i === turn) box(x + 2, 77, 4, 10, black)
      }
    } else text(s.boss ? 'BOSS · PHA ' + s.phase : 'PHÁT LẠI', 95, 72, 3, dim, 330)
    frame(1062, 8, 449, 93, '#95505a')
    icon('skull', 1081, 29, 3)
    text(
      s.boss ? s.name : 'QUÁI ' + s.mobs.filter((v) => v > 0).length + '/' + s.mobs.length,
      1120,
      31,
      3,
      paper,
      269,
    )
    text(pct(s.enemy), 1488, 31, 3, '#ff9581', 85, 'right')
    bar(1083, 69, 405, 13, s.enemy, '#98263d', '#e64949', '#ff986a')
    const elapsed = Math.max(0, Math.min(s.duration ?? Infinity, s.clock))
    const seconds = (n) => (Math.floor(n / 100) / 10).toFixed(1)
    const timer = seconds(elapsed) + (s.duration ? ' / ' + seconds(s.duration) : '') + 'S'
    frame(606, 8, 308, 53, edge)
    icon('clock', 625, 18, 3)
    text(timer, 781, 24, 3, paper, 230, 'center')
    if (s.victory >= 120) featured = { skill: 'CHIẾN THẮNG' }
    if (featured) {
      floating(c, featured.skill, 760, 98, 3, gold, 493)
    }
    box(0, 530, 1520, 100, black)
    // Fixed reverse order follows the positions on the field, including vacant slots.
    for (let slot = 0; slot < 3; slot++) {
      const i = 2 - slot,
        h = s.heroes[i],
        x = 4 + slot * 505
      frame(x, 531, 502, 98, featured?.actor === i ? '#efaf54' : edge)
      box(x + 99, 546, 3, 68, edge)
      box(x + 98, 575, 5, 8, gold)
      if (h < 0) {
        icon('lock', x + 34, 562, 4)
        text('Ô TRỐNG', x + 115, 572, 3, dim, 180)
        text('MỞ TƯỚNG', x + 478, 572, 3, '#93839e', 186, 'right')
        continue
      }
      const hp = s.hp[i],
        mp = s.mana[i] || 0
      c.save()
      c.globalAlpha = hp ? 1 : 0.4
      // Leave clearance for wide headgear and off-center hair.
      const center = h === 1 ? 13 : h === 0 ? 15 : 16
      const scale = 3
      if (h === 0 && window.Bram || h === 1 && window.Iris || h === 2 && window.Sora || h === 3 && window.Elin) {
        c.drawImage(Chibi.portrait(h, window.pixelCast.dye(h), s.reduced ? 0 : s.clock), x+14, 540, 80, 80)
      } else c.drawImage(
        Chibi.portrait(h, window.pixelCast.dye(h)),
        x + 54 - center * scale,
        580 - (h === 0 ? 10 : 12) * scale,
        32 * scale,
        32 * scale,
      )
      c.restore()
      text(names[i], x + 110, 546, 3, hp ? paper : dim, 195)
      text('LV.' + s.levels[i], x + 480, 546, 3, gold, 160, 'right')
      icon('heart', x + 110, 575, 2)
      icon('gem', x + 110, 599, 2)
      bar(x + 138, 577, 254, 13, hp, '#90203b', hp < 0.24 ? '#cc334b' : '#ee5447', '#ff9b70')
      bar(
        x + 138,
        601,
        254,
        12,
        mp,
        '#284d97',
        mp >= 1 ? gold : '#488ada',
        mp >= 1 ? paper : '#8eddff',
      )
      text(pct(hp), x + 480, 572, 3, paper, 76, 'right')
      text(Math.floor(mp * 100 + 0.0001), x + 480, 598, 3, '#94cdff', 76, 'right')
    }
    c.restore()
  }
  return { draw, floating }
})()
