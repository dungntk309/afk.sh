// Authored 28x30 sprites. Patterns share a material ramp, never a raster source.
window.Chibi = (() => {
  const ink = '#100c21',
    base = {
      k: ink,
      d: '#281830',
      b: '#633544',
      s: '#cf6550',
      t: '#f59158',
      f: '#ffcf87',
      w: '#fff5d1',
      r: '#ae2037',
      R: '#ee3d31',
      o: '#ff8726',
      y: '#ffcc39',
      l: '#fff48c',
      u: '#b3c8da',
      v: '#606387',
      j: '#343251',
    }
  const ramps = [
    '231844 462995 9151c8 e598fd',
    '241439 591d57 b83569 ff7191',
    '132359 1555b0 21bafa 96ffff',
    '303175 52789b 9acdda fffde0',
    '31143b 842246 d5353e ff7f38',
    '1e1144 432379 832fd3 e482ff',
    '3d193a 802139 e54921 ffb331',
    '0d343d 08755e 40bd64 cafa63',
    '15325f 2557bf 439ffe b3ffff',
    '2e113e 661e62 c22b65 ff6356',
  ]
  const kits = [
    // Helm, plume, ears or hair and the brim are drawn back to front.
    '...vvvvvvvv/...vuuwwwwu/...vucCCCcu/..vvucCCccuv/..vuuuvvvuuv/.vuuuuuuuuuuv/jvvvvvvvvvvvvj/jjjjjjjjjjjjjj',
    '.......aa/....aaabbbaa/...abbbCCCbba/..abccccbbbaa/.abccbbbbbayya/.abbbaaaabyyya/aaaaaaarrrrraa/rrrrRRRRRRrrrr',
    'a............a/ac..........ca/auc..uuuu..cua/auuwuwwwwuwuua/.uvuwuuuuuwvu/.vuukkuukkuuv/vuuuuuukuuuuuv/vvvvvvkkvvvvvv',
    '......yy/.....ywwy/....ywuuwy/...ywwyywwy/..ywwwyywwwy/.ywwyyyyyywwy/yuuywwyywwyuuy/.uuuuuuuuuuuu',
    '....rrrrrr/...rRRRooRRr/..rRRRrrrrRRr/.rrRrrrrrrrrr/.rRrrbbwwbrrr/rrrrrbwuubrrrr/raaaabuuubaaaar/raaaaaaaaaaaar',
    '.....a/....aba/...abcba/...acCbbba/..acbbbbbaa/.abbbbyyybaa/abbbbbynybbba/aaaaaaaaaaaaaa',
    '....vvvvvv/...vuuuuuvv/..vuuvkkvuuv/..vuvvkkvvuv/.vvuvvkkvvuvv/.vuvvvkkvvvuv/vvvyyyyyyyyvvv/jjjjjjjjjjjjjj',
    '...aaaaaa/...bcCCccbba/..bcCCcccbbba/.bccccccbbbbb/.cccbyyybbbbba/bbbbbylybbbbba/aaabbbobbbaaaa/aaaaaaaaaaaaaa',
    '....ccccc/...cCCCCcc/..cCwwwwCCc/..cCccccccc/..bbyyyyyybb/.bbbylrrlybbb/ccccyyyyyycccc/aaaaaaaaaaaaaa',
    '....rrRRrr/...rRRoRRrrr/..rRooRRRrrr/.rRoorrrraarr/.rRrrryyyyaar/rrrrrrywwyaarr/aaaaaayyyyaaaa/aaaaaaaaaaaaaa',
  ]
  const glyphs = {
    horn: 'w/wu/wuv/wuuv/.uvvv/..vvv',
    wing: 'w/ww/uwuw/.uwuu/.uuuv/..uvv',
    guard: '..yylyyy/.yoRRrrro/yorRRRRro/yoRRYRRro/yoRoyorbo/.oroyorb/.obrrrbo/..obbbg/...oo',
    bow: '..l/.y/k.o/k..o/k...y/k...o/k..o/koo/kt/ko/k.o/k..y/k..o/k.o/.o/o',
    gem: '..l/.lCy/lCCCy/.ycy/..y/..o/..b/..o/..b/..o/..b/..o/..b',
    sword: '..w/.wu/wuu/wuv/wuv/wuv/wuv/wuv/.y/yyyyy/..b/..b',
    plume: '..oooyyy/.oRRRRRro/rRRRrrrro/rrr...rrr/r.....rr',
    pony: '...bbccbb/..bccbbbba/.bcbbbbaa/abbba/abba/aba/aa',
    belt: 'ddddddoyyyodddd/aaaaaayoloyaaaa/ddddddoyyyodddd',
    boot: 'aaaaa/abbba/abbbc/aaaaa',
  }
  const cache = new Map()
  function tile(key, palette, paint) {
    if (cache.has(key)) return cache.get(key)
    const c = document.createElement('canvas')
    c.width = 32
    c.height = 32
    const ctx = c.getContext('2d'),
      grid = Array.from({ length: 32 }, () => [])
    function box(x, y, w, h, s) {
      for (let j = y; j < y + h; j++) if (grid[j]) for (let i = x; i < x + w; i++) grid[j][i] = s
    }
    function stamp(x, y, art, sign = 1) {
      art.split('/').forEach((row, j) =>
        [...row].forEach((s, i) => {
          if (s !== '.') box(x + sign * i, y + j, 1, 1, s)
        }),
      )
    }
    paint(box, stamp)
    for (let y = 0; y < 32; y++)
      for (let x = 0; x < 32; x++) {
        let s = grid[y][x]
        if (!s && !grid[y][x - 1] && !grid[y][x + 1] && !grid[y - 1]?.[x] && !grid[y + 1]?.[x])
          continue
        ctx.fillStyle = palette[s] || ink
        ctx.fillRect(x, y, 1, 1)
      }
    if (cache.size >= 600) cache.clear()
    cache.set(key, c)
    return c
  }
  function palette(index, dye) {
    let [a, b, c, C] = ramps[index].split(' ').map((x) => '#' + x)
    let p = { ...base, a, b, c, C, n: '#9a3322', g: '#aa541e', Y: '#fff09b' }
    if (dye) {
      const tone = (idx, factor) =>
        'rgb(' + dye[idx].map((v) => Math.round(v * factor)).join(',') + ')'
      p.b = tone(0, 0.6)
      p.c = tone(0, 1)
      p.C = tone(0, 1.25)
      p.R = tone(1, 1)
      p.r = tone(1, 0.65)
    }
    return p
  }
  function hero(h, pose, beat, dye) {
    return tile('h' + h + ':' + pose + beat + ':' + dye, palette(h, dye), (box, stamp) => {
      const y = pose === 2 ? -1 : 0,
        hand = pose === 1 ? -2 : pose === 2 ? -3 : 0
      for (let s of [-1, 1]) stamp(16 + (s < 0 ? -6 : 2) + (pose === 2 ? s : 0), 26, glyphs.boot)
      box(8, 18 + y, 15, 9, 'a')
      box(9, 19 + y, 13, 7, 'b')
      stamp(10, 19 + y, 'CCccbbbccCCc/Ccccbwbccccc/cccbbubbcccb/bbbbbybbbbbb')
      stamp(8, 23 + y, glyphs.belt)
      box(10, 26 + y, 12, 1, 'c')
      if ([2, 3, 5, 7].includes(h))
        stamp(8, 26 + y, 'ucccccyyycccccu/uvvbbyoyoybbvvu/aaabbbaaabbbaaa')
      if (h === 1) {
        stamp(2, 5 + beat, glyphs.pony)
        stamp(6, 6, 'rr.RR/rRRRr/.rrr')
        stamp(1, 18 + beat, '...RRRRrrr/.RRRrrrrr/rrr')
      }
      if (h === 0) stamp(3, 2 + beat, glyphs.plume)
      if ([0, 6, 8, 9].includes(h))
        for (let s of [-1, 1]) stamp(16 + s * 10, 5 + y, h === 8 ? glyphs.wing : glyphs.horn, -s)
      box(9, 10 + y, 14, 9, 'a')
      stamp(
        10,
        12 + y,
        'stttttttttttt/stffkfffffkff/stffkfffffkff/.tffkfffffkff/.tfffffffffff/..ttfffsffft/....tttttt',
      )
      if (pose === 3) box(14, 14 + y, 7, 1, 's')
      if (h === 4 || h === 5) stamp(11, 15 + y, 'aaaaaaaaaaaa/abbbbbbbbaa/.abbbbbbba/..aaaaaaa')
      if (h === 6) stamp(11, 16 + y, 'ttbbtttbbtt/tyoooyoooyt/.tooyooyot/..ttooot')
      stamp(9, 4 + y, kits[h])
      if (h === 5) box(5, 11 + y, 22, 2, 'b')
      if ([0, 1, 4, 8].includes(h)) stamp(12, 10 + y, 'oooooooo/ylyyyyyy')
      if (h === 1) stamp(19, 6 + y, '..l/.ly/yyy/.y/y')
      if (h === 0 || h === 6) stamp(14, 7 + y, 'yyyyy/ywrro/yrbro/ooooo')
      stamp(
        7,
        18 + y,
        h === 2
          ? 'uwwwuu/vuuuv'
          : h === 7
            ? 'oooyyyyyyoooo'
            : h === 3
              ? 'wwwyyyyywww'
              : 'rRRRRRRRRrrr/.rrrRRrrrrr',
      )
      for (let s of [-1, 1]) {
        let x = s < 0 ? 5 : 22,
          j = 19 + y + (s > 0 ? hand : 0)
        stamp(x, j, 'uwwu/uuvv/bcca/ttfa/tffa/ssba/aaaa')
      }
      const j = 13 + y + hand
      if (h === 0) stamp(19, j + 6, glyphs.guard)
      else if (h === 1) stamp(25, j, glyphs.bow)
      else if ([2, 3, 5, 7].includes(h)) stamp(24, j - 1, glyphs.gem)
      else if (h === 6) stamp(23, j, '..yy/uwywuu/uvyvvu/vvyvvv/.vyvv/..o/..o/..b/..b/..b/..b')
      else stamp(24, j, glyphs.sword)
      if (h !== 0) stamp(24, j + 9, 'ttf/stt')
    })
  }
  function shadow(c, x, y, w, lift) {
    c.save()
    c.globalAlpha *= 0.64
    c.fillStyle = '#070717'
    let radius = Math.max(4, Math.round(w - Math.abs(lift) * 0.24))
    for (let j = -2; j <= 2; j++) c.fillRect(x - radius + j * j, y + j, 2 * (radius - j * j), 1)
    c.restore()
  }
  function native(c) {
    c.setTransform(c.canvas.width / 480, 0, 0, c.canvas.height / 200, 0, 0)
    c.imageSmoothingEnabled = false
  }
  function actor(c, h, d, hit, clock, X, Y, ground, low, dye) {
    const pose = hit < 140 ? 3 : d >= -70 && d < 150 ? 2 : d >= -320 && d < 230 ? 1 : 0
    let x = Math.round((X * 480) / 1520),
      y = Math.round((Y * 200) / 563),
      feet = Math.round((ground * 200) / 563)
    c.save()
    native(c)
    const beat = low ? 0 : Math.floor(clock / 320 + h) % 2
    const scale = 0.75
    shadow(c, x, feet, 13 * scale, feet - y)
    c.translate(x, y)
    c.scale(scale, scale)
    if (!low && hit < 75) c.filter = 'brightness(160%)'
    c.drawImage(hero(h, pose, beat, dye), -32, -60, 64, 64)
    if (!low && d >= -65 && d < 110 && [0, 4, 6, 8, 9].includes(h)) {
      const phase = (d + 65) / 175
      for (let j = 0; j < 13; j++) {
        let a = phase * 2.3 - j * 0.067 - 1.1
        c.fillStyle = j < 5 ? '#fff5bf' : '#ffad44'
        c.fillRect(
          Math.round(37 * Math.cos(a)),
          -29 + Math.round(23 * Math.sin(a)),
          j < 5 ? 3 : 2,
          2,
        )
      }
    }
    c.restore()
  }
  // The ten regional beasts plus the six event bosses share their pose timing.
  const crests = [
    'u/uu/uvu/uvvu/uvvuu/uuuuuu',
    '...vvu/..vwwu/.vwuuv/vuuvvj/vvvjjj',
    'b...b/bb.bb/.bbb/.b../bbcc/bcCc',
    '....C/...Cc/..Cci/.Cci/Ccca',
    'c/cb/cbb/cbbb/cbbbb/ccbbba',
    '...C/..Cc/.Ccb/ccbb/bbba',
    '.bbbb/bcCCcb/bcaacb/bcaccb/.bbbb',
    '...ww/..wwu/.wwuu/wwuv/uwuv',
    glyphs.horn,
    'y/yo/.yo/.yo/.oyy/..oyyy',
  ]
  const wing = '......bb/....bbcc/...bcCCc/..bcccbb/.bccbbaa/bcbbabaa/bbabaa/a..a'
  const regionalTypes = [0, 8, 9, 6, 7, 1, 4, 2, 3, 5]
  function beast(k, pose, regional, boss, stride = 0) {
    const type =
        regional >= 0
          ? regionalTypes[regional]
          : k < 10
            ? k
            : [9, 3, 4, 7, 2, 9][k - 10],
      index =
        regional < 0
          ? [3, 0, 7, 2, 5, 0, 6, 3, 0, 4, 6, 2, 5, 8, 7, 4][k]
          : [0, 3, 6, 2, 1, 4, 8, 7, 3, 5][regional]
    return tile(
      'm' + k + ':' + pose + ':' + regional + ':' + boss + ':' + stride,
      palette(index),
      (box, stamp) => {
        const y = pose === 1 ? 1 : 0
        for (let s of [-1, 1]) {
          if ([3, 4, 5, 7, 9].includes(type)) stamp(16 + 7 * s, pose === 1 ? 14 : 8, wing, s)
          const swing = s * stride
          stamp((s < 0 ? 9 : 18) + swing, 26 - Math.max(0, swing), 'aaaaa/abbba/vuvuv/aaaaa')
        }
        box(9, 17 + y, 15, 10, 'a')
        box(11, 17 + y, 11, 9, 'b')
        stamp(12, 21 + y, 'cCCCCccc/.cccCcc/.bbccbb/..bbbb')
        for (let s of [-1, 1])
          stamp(
            (s < 0 ? (pose === 2 ? 2 : 5) : 21) - s * stride,
            20 + y - (pose === 2 ? 3 : 0),
            'abccba/bcCCcb/bbbbbb/auuaua/aaaaaa',
          )
        stamp(
          6,
          10 + y,
          '...aaaaaaaaaaaa/...bCCCCCCccccba/.abCCcccccccccbba/abcccccccccccccbbb/acbbbbaaaaaabbbbba/abaaaaaaaaaaaaabba/aaayyyaaaaayyyaaaa/aaaoooaaaaaoooaaaa/.abbbbbaaaabbbbba/..abbbbaaaabbbba/...aaaaaaaaaaaa',
        )
        for (let s of [-1, 1]) stamp(16 + s * 9, 6 + y, crests[type], -s)
        if ([0, 6, 9].includes(type)) stamp(8, 17 + y, 'uuuuuuuuu/wwkkkuuuu/.uukuuuv/..vwwwv')
        if (type === 7) stamp(7, 17 + y, 'yyyyyyy/.ooyyo/..oo')
        if (type === 1 || type === 8)
          stamp(
            7,
            10 + y,
            '..uuuvvuuuvvv/.uvvvuuuvvvvuvv/vvvvvuuvvvvvvvvv/jjjjjuujjjjjjjjj/aaaaauuaaaaaaaa/.....uu/.....uv',
          )
        if (type === 2) stamp(10, 18 + y, 'bcbabbaaabccb/bbababababbb/.b.b.b.b.b')
        if (type === 3 || type === 5) stamp(9, 19 + y, 'aaaaaa/auwuwaua/.aaaaaa')
        // Keep ears, limbs and equipment legible even without palette differences.
        if (type === 0) {
          stamp(23, 18 + y, '......u/.....uw/....uuu/...uuvv/..cuuv/.bcvu/bbvv')
          stamp(8, 17 + y, 'kkkuuuuuu/.kwwuuuvv/..uukuuu/..uvvvv')
        }
        if (type === 1) {
          stamp(9, 7 + y, '...uuuv/..uwuuvv/.uuvvvvju/vvvvjjjjjj')
          for (let sign of [-1, 1])
            stamp(
              16 + sign * 8,
              19 + y,
              '...uvvvv/..uwuvvv/.uwuvvjju/uvvvjjjjv/vjjj...j/...jjjj',
              sign,
            )
        }
        if (type === 2) {
          stamp(9, 6 + y, '...b....C/..bcC..cCc/.cCCcbccc/ccbbbbb/.bdbbbbbb')
          stamp(
            8,
            19 + y,
            'bcccccccccb/bcbbaaaaacb/bbaaabababb/bbabbbabbab/bb.b.b..b.b/b..b.b....b',
          )
        }
        if (type === 3)
          for (let sign of [-1, 1])
            stamp(
              16 + sign * 4,
              23 + y,
              '..cCcc...c/.cCbc...cC/ccb....cCc/bb....cCc./bcccccbb/bbbbbbb',
              sign,
            )
        if (type === 4 || type === 9)
          for (let sign of [-1, 1])
            stamp(
              16 + sign * 7,
              10 + y,
              '........a/......abb/....abccb/..abccbaa/abccbabab/bcbaab.ab/bba..b..a/a....a',
              sign,
            )
        if (type === 5)
          stamp(
            6,
            21 + y,
            '..abcccccbbbbaaa/.abbbbbbbbbbbaaaa/abaaaaabbbbaaaaaaa/a...a..aaaba..aaa/..ba..aa..aa...a/.ba...a....aa...a/a..........a',
          )
        if (type === 6) stamp(9, 20 + y, 'uwwwwwwwwwwwu/.uuwuwwuuwuu/..uuvwwvuvu/...vvuuvv/.....uv')
        if (type === 7) stamp(9, 9 + y, '..uwu....uwwu/.uwuuuuuuuvv/uwuuuuuuuvvv/.uvvvvvvvvv')
        if (type === 8) {
          stamp(10, 5 + y, '..rRRooRRRRrr/.rRRRRrrrRrrr/rRrrr....rrr/rrr......rr')
          stamp(18, 18 + y, glyphs.guard)
        }
        if (type === 9) stamp(10, 8 + y, '....r/...rOr/..royoR/.rrorrrR/rrrRRRrrr')
        if (regional >= 0) {
          const signs = [
            '.l/l/ll/..ll',
            'yyoyy/oyyyo/..o',
            '..y/.yo/yRoR/rrrR',
            '..w/.wCw/wCCCw/.wCw/..w',
            '.RR/RwwR/RywR/.RR',
            'yyyyyyy/oyylyyo/..yo',
            '..l/.ly/yyy/.y/y',
            'cCCCc/CwCwC/.bbb',
            'yyyyyy/y....y/yyyyyy',
            'rrRRrr/r....r/R....R/rrRRrr',
          ]
          stamp(12, 8 + y, signs[regional])
        }
        if (boss) stamp(10, 3 + y, 'l....l....l/yy..yyy..yy/yoyyyoyyyoy/oyyyyyyyyyo/oooorrroooo')
        if (pose === 3) stamp(9, 16 + y, 'www....www')
      },
    )
  }
  // Shared battle coordinates. Use the encounter clock, so a replay, pause
  // or slow frame never desynchronizes movement from targeting and effects.
  function march(left, seconds, boss, reduced) {
    if (boss || reduced) return 0
    const distance = 296 - left
    const remaining = distance - Math.max(0, seconds) * 105
    if (remaining <= -6) return 0
    return remaining >= 6 ? remaining : (remaining + 6) ** 2 / 24
  }
  function flightHeight(k, t, i, low, region = -1) {
    if (![4, 5, 7, 11, 12, 13].includes(region < 0 ? k : regionalTypes[region])) return 0
    return 11 + (low ? 0 : Math.round(2 * Math.sin(t / 320 + i)))
  }
  function monster(c, k, d, hit, t, i, x, y, boss, offset, low, region) {
    const hover = flightHeight(k, t, i, low, region)
    let pose =
      hit < 140
        ? 3
        : d >= -80 && d < 100
          ? 2
          : d >= -300 && d < 210
            ? 1
            : low
              ? 0
              : Math.floor(t / 380 + i) % 2
    const walking = offset > 0 && !low && !boss && !hover && pose < 2
    const phase = (Math.floor(offset / 7) + i) % 4
    const stride = walking ? [-2, 0, 2, 0][phase] : 0
    if (walking) pose = phase % 2
    const size = boss ? 96 : 56,
      ground = Math.round((y * 1000) / 563)
    const recoil = low ? 0 : pose === 2 ? -5 : pose === 3 ? 3 : 0
    let u = Math.round((x * 480) / 304 + recoil * Math.min(1, size / 56))
    const v = ground - hover
    c.save()
    native(c)
    shadow(c, u, ground, boss ? 25 : Math.round(size / 4), ground - v)
    if (!low && hit < 75) c.filter = 'brightness(165%)'
    c.drawImage(
      beast(k, pose, region, boss, stride),
      u - size / 2,
      v - Math.round((size * 30) / 32),
      size,
      size,
    )
    c.restore()
  }
  return { actor, monster, hero, beast, march, flightHeight }
})()
