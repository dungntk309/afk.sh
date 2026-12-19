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
  // Appearance is independent of the bonus skin. A null override previews the base outfit.
  const looks = new Map()
  function equip(ids, rows) {
    looks.clear()
    ids.forEach((id, i) => {
      if (id >= 0 && rows?.[i]) looks.set(id, rows[i])
    })
  }
  const rarity = ['#d5dadf', '#71ed8a', '#67caff', '#dc86ff', '#ffbc39', '#ff536c']
  function wardrobe(h, dye, skin) {
    const p = palette(h, dye),
      gear = looks.get(h)?.equipment || {}
    for (const [key, slot] of Object.entries({ H: 'helm', A: 'armor', W: 'weapon', O: 'off' }))
      p[key] = rarity[gear[slot]]
    return { p, key: [h, skin, dye, ...['H', 'A', 'W', 'O'].map((k) => p[k])].join(':') }
  }
  // Numbered by events.SKINS. Crest, backing and mantle use the same garment palette.
  const regalia = [
    ['feather', 'steel'],
    ['antler', 'gold'],
    ['leaf', 'leaf'],
    ['moon', 'star'],
    ['fire', 'fire'],
    ['star', 'moon'],
    ['lotus', 'lotus'],
    ['feather', 'gold'],
    ['blade', 'steel'],
    ['moon', 'fire'],
    ['bone', 'moon'],
    ['horn', 'blade'],
    ['ear', 'bone'],
    ['horn', 'fire'],
    ['lotus', 'leaf'],
    ['antler', 'lotus'],
    ['feather', 'star'],
    ['horn', 'bone'],
  ]
  const trim = {
    feather: '........w/......wwu/....wwuuv/..wwuuuv/.wuuuvvw/wuuvvuu/uvvuuu/vvuvu/vvv/v',
    steel: '.....w/....wu/...wuv/..wuvv/.wuvvw/wuvvuu/uvvuv/vvu/v',
    antler: '......y/.....ly/..y..yo/..lyyo/...yo/.yyo/yyo/oo',
    gold: '.....y/....ly/..y.yo/.lylyo/lyyyo/yoyy/oyy/oo',
    leaf: '......C/....CCc/...Cwcc/..Cwccb/.Ccccb/Cccbb/bbbb/b',
    moon: '...ly/..ly/.lyy/lyyo/lyyo/lyyyo/.lyyyyo/..oyyyyyl/....ooo',
    fire: '....o/...yo.o/..oyo.R/.oyyRRo/oylyyoR/ylyoRRr/yoRRrr/oRrr/r',
    star: '...l/...y/..lyy/lyywyyyl/..lyy/...y/...l',
    lotus: '....R/...RwR/.R.RwR.R/RwRwwRRw/RwwwwRwR/rRRwRRR/.rryrr',
    blade: '......C/.....Cc/....Ccb/...Ccb/..Ccba/.Ccba/Ccba/cba/ba',
    bone: '..uuu/.uwwwu/uwuuwuu/ukkuukk/ukkuukk/.vuuvu/..uvu',
    horn: '......c/.....cc/.....cb/....cbb/...ccb/..ccba/cccbba/bbbaa',
    ear: '.....w/....wu/...wvu/..wuvu/.wuvvu/wuvvvu/uvvvv/vvvv',
  }
  function headdress(stamp, skin, y) {
    const [crest, cloth] = regalia[skin]
    for (const s of [-1, 1]) {
      stamp(16 + 5 * s, 2 + y, trim[crest], s)
      stamp(16 + 7 * s, 9 + y, 'cccba/ccbba/bbba/bba/ba/a', s)
    }
    stamp(
      9,
      5 + y,
      '....cCCCCc/..cCwwCCcccb/.cCCccccccbbb/cccbbbbbbbbbbb/cbbbaaaaaaabbb/bbaayyyyyyaaaa/aaoyyRRRRyyoaa',
    )
    stamp(12, 2 + y, trim[cloth])
  }
  function paintHead(h, pose, beat, y, box, stamp, skin, p) {
    if (h === 1) {
      stamp(2, 5 + beat, glyphs.pony)
      stamp(6, 6, 'rr.RR/rRRRr/.rrr')
    }
    if (skin == null && h === 0) stamp(3, 2 + beat, glyphs.plume)
    if (skin == null && [0, 6, 8, 9].includes(h))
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
    if (regalia[skin]) headdress(stamp, skin, y)
    else {
      stamp(9, 4 + y, kits[h])
      if (h === 5) box(5, 11 + y, 22, 2, 'b')
      if ([0, 1, 4, 8].includes(h)) stamp(12, 10 + y, 'oooooooo/ylyyyyyy')
      if (h === 1) stamp(19, 6 + y, '..l/.ly/yyy/.y/y')
      if (h === 0 || h === 6) stamp(14, 7 + y, 'yyyyy/ywrro/yrbro/ooooo')
    }
    if (p.H) stamp(14, 10 + y, 'HHHHH/.HwH/..H')
  }
  function portrait(h, dye, clock = 0, skin = looks.get(h)?.skin) {
    if ((h === 0 && window.Bram || h === 1 && window.Iris))
      return (h ? window.Iris : window.Bram).cell('face', clock * .024, {...looks.get(h), skin}, dye)
    const { p, key } = wardrobe(h, dye, skin)
    return tile('head:' + key, p, (box, stamp) => paintHead(h, 0, 0, 0, box, stamp, skin, p))
  }
  function hero(h, pose, beat, dye, skin = looks.get(h)?.skin) {
    if ((h === 0 && window.Bram || h === 1 && window.Iris)) return portrait(h, dye, beat * 400, skin)
    const { p, key } = wardrobe(h, dye, skin)
    return tile('h' + key + ':' + pose + beat, p, (box, stamp) => {
      const y = pose === 2 ? -1 : 0,
        hand = pose === 1 ? -2 : pose === 2 ? -3 : 0
      for (let s of [-1, 1]) stamp(16 + (s < 0 ? -6 : 2) + (pose === 2 ? s : 0), 26, glyphs.boot)
      if (regalia[skin]) {
        stamp(
          2,
          16 + y,
          '........ccbb/.......ccbbb/......ccbbb/.....cccbbb/....ccbcbb/...Cccbcbb/..Cccbbcbb/.Cccbbbcbb/Cccbbbacbb/ccbbbaacbb/bbbaa..cbb/ba.....ab',
        )
        stamp(1, 12 + y + beat, trim[regalia[skin][1]])
        if ([7, 16].includes(skin)) {
          for (const sign of [-1, 1])
            for (let i = 0; i < (skin === 7 ? 3 : 2); i++)
              stamp(16 + sign * 6, 8 + y + i * 5, trim.feather, sign)
        }
        if ([1, 13, 17].includes(skin)) stamp(1, 8 + y, trim.horn)
        if ([4, 5, 10, 11].includes(skin))
          stamp(3, 6 + y, '.....c/....Cc/...Ccc/..Cccb/.Cccbb/Cccbbb/ccbbbb/bbaaaa')
      }
      box(8, 18 + y, 15, 9, 'a')
      box(9, 19 + y, 13, 7, 'b')
      stamp(10, 19 + y, 'CCccbbbccCCc/Ccccbwbccccc/cccbbubbcccb/bbbbbybbbbbb')
      stamp(8, 23 + y, glyphs.belt)
      box(10, 26 + y, 12, 1, 'c')
      if ([2, 3, 5, 7].includes(h))
        stamp(8, 26 + y, 'ucccccyyycccccu/uvvbbyoyoybbvvu/aaabbbaaabbbaaa')
      if (h === 1) stamp(1, 18 + beat, '...RRRRrrr/.RRRrrrrr/rrr')
      paintHead(h, pose, beat, y, box, stamp, skin, p)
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
      // Separate raised weapons from wings. Keep gems off the cutting edge.
      if (skin === 7 || skin === 16)
        stamp(
          24,
          j - 1,
          h === 3
            ? '..k/.kkk/kkkkk/kkkkk/kkkkk/.kkk/.kkk/.kkk/.kkk/.kkk/.kkk'
            : '..k/.kkk/kkkk/kkkk/kkkk/kkkk/kkkk/kkkk/kkkk/kkkk/kkkkk',
        )
      if (h === 0) stamp(19, j + 6, glyphs.guard)
      else if (h === 1) stamp(25, j, glyphs.bow)
      else if ([2, 3, 5, 7].includes(h)) stamp(24, j - 1, glyphs.gem)
      else if (h === 6)
        stamp(
          22,
          j,
          'w..yy..w/uwuyyuww/uvuyyuvu/vvvyyvvv/vv.yy.vv/v..oo..v/...oo/...bb/...bb/...bb/...bb',
        )
      else stamp(24, j, glyphs.sword)
      if (regalia[skin]) {
        stamp(10, 19 + y, 'yycccccCCcyy/.oyybcccyyo/..boyyyyo/....byyb')
        stamp(6, 18 + y, '..CC/CCcccy/cccbbo/bbbo')
        if (![4, 6, 8, 9].includes(h))
          stamp(
            h === 0 ? 21 : 24,
            j + (h === 0 ? 7 : 0),
            skin % 2 ? '..y/.yCy/yCwCy/.yCy/..o' : 'w...w/uw.wu/.uwu/..v',
          )
      }
      if (p.A) stamp(10, 21 + y, 'AA.......AA/.AA.AAA.AA/...AAwAA/....AAA')
      if (p.O) stamp(5, 19 + y, 'OOOO/OwOO')
      const jewel = p.W ? 'W' : skin != null ? 'C' : null
      if (jewel) {
        if (h === 6) box(25, j + 2, 2, 2, jewel)
        else if ([4, 8, 9].includes(h)) box(24, j + 9, 5, 1, jewel)
        else if (h === 1) box(28, j + 4, 2, 2, jewel)
        else stamp(h === 0 ? 21 : 24, j + (h === 0 ? 8 : 1), '..Q/.QwQ/..Q'.replaceAll('Q', jewel))
      }
      if (h !== 0) stamp(24, j + 9, 'ttf/stt')
    })
  }
  // Eight 120 ms poses. The planted boot travels three pixels per tick with
  // the road, then folds under the cape while the opposite knee leads.
  function runner(h, step, dye, skin = looks.get(h)?.skin) {
    if ((h === 0 && window.Bram || h === 1 && window.Iris)) return (h ? window.Iris : window.Bram).cell('trail', step, {...looks.get(h), skin}, dye)
    const { p, key } = wardrobe(h, dye, skin)
    return tile('run:' + key + ':' + step, p, (box, stamp) => {
      const cycle = step % 4, bob = [0, 1, 0, -1][cycle]
      const swing = [-2, -1, 1, 2, 2, 1, -1, -2][step]
      const draw = (x, y, art) => stamp(x, y + bob, art)
      const legs = [[18, 27], [15, 27], [12, 27], [8, 26], [6, 25], [8, 25], [12, 26], [17, 26]]
      for (const near of [false, true]) {
        const phase = (step + (near ? 0 : 4)) % 8
        const [x, y] = legs[phase]
        const knee = [18, 16, 13, 11, 10, 13, 17, 19][phase]
        draw(knee, 24, near ? 'bccb/CCcb/cbba/abaa' : 'vaaa/baaa/baaa/aaaa')
        stamp(x, y, near ? 'vuuva/bbcca/abbccC/aaaaaa' : 'jvvja/abbba/aabbbb/aaaaaa')
      }
      draw(2, 17 + [0, -1, 0, 1][cycle],
        skin == null ? 'RRr.....RRR/.rRRRRRRRrr/...rrrrrr/rrRRRrr' :
          'CCc......CC/.ccCCCCCCcc/..bcccccbb/...bbcccbb/.cccbbaaa/ccbaa')
      draw(9, 18, 'aaabbbbbbbbaa/abccCCcccbbba/abcccbwbccbba/abbbbuubbbbba/abbbbbybbbbba')
      draw(9, 23, 'ddddoyyyoddd/aaaayoloyaaa/ccbbdddddccc')
      draw(8 + swing, 19, '...uwwu/..uuuvv/.acccb/bbcca/ttfb/ssba')
      paintHead(h, 0, cycle < 2 ? 0 : 1, bob, box, stamp, skin, p)
      draw(9, 18, skin == null ? 'rRRRRRRRRrrr/.rrrRRrrrrr' : 'oyyyyyyyooo/.obcccCCcb')
      draw(19, 20, 'uwuu/vuvv/bccba/abbbba')
      const lift = [0, 0, 0, 0, 0, 1, 1, 0][step]
      draw(21, 11 + lift,
        '.........../.........w/........wu/.......wuv/......wuv/......wuv/.....wuv/.....wuv/....wuv/..y.uuv/..oyyo/...oyyyo/..tb.o/.obb')
      draw(21, 22 + lift, 'bttf/astt/.bb')
    })
  }
  const trails = [
    '243469 365396 497eb4 7bcccd fff8bc 47669b 284e78 163552 479d93 255671 92efcd',
    '50346d 995278 e67e65 ffb76a fff2a8 a55664 672e53 381f42 bc6742 72314a ffcc64',
    '161337 302263 52348c 9462be d6faff 573588 362264 1d153c 81469e 482772 dd90ff',
  ]
  function landscape(route) {
    const key = 'trail' + route
    if (cache.has(key)) return cache.get(key)
    const c = document.createElement('canvas')
    c.width = 128
    c.height = 40
    const ctx = c.getContext('2d')
    const tones = trails[route].split(' ').map(hex => '#' + hex)
    function rect(x, y, w, h, tone) {
      ctx.fillStyle = tones[tone]
      ctx.fillRect(x, y, w, h)
    }
    for (let i = 0; i < 4; i++) rect(0, i * 5, 128, 40 - i * 5, i)
    for (let i = 0; i < 32; i++) rect(i * 37 % 128, (i * 17 + 3) % 13, 1, 1, i % 4 ? 3 : 4)
    for (let y = -6; y <= 6; y++) {
      const dx = Math.floor(Math.sqrt(40 - y * y))
      rect(89 - dx, 10 + y, dx * 2 + 1, 1, 4)
    }
    for (let x = 0; x < 128; x++) {
      const peak = Math.abs(x % 38 - 19)
      rect(x, 10 + Math.floor(peak * 0.65) + (x % 7 < 3 ? 1 : 0), 1, 18, 5)
      rect(x, 16 + Math.floor(Math.abs((x + 4) % 32 - 16) / 2), 1, 15, 6)
    }
    rect(0, 25, 128, 11, route ? 6 : 8)
    for (let i = 0; i < 30; i++) rect(i * 29 % 124, 25 + i * 3 % 8, 2 + i % 3, 1, i % 3 ? 9 : 10)
    for (const x of [6, 17, 29, 38, 97, 108, 119]) {
      const top = 8 + (x * 3 + route) % 13
      rect(x - 1, top, 2, 34 - top, 7)
      for (let y = top; y < 31; y++) {
        const r = Math.floor((y - top) / 4) + (route === 2 ? 0 : (y - top) % 5 >> 1)
        rect(x - r, y, r * 2 + 1, 1, 7)
        if (route === 2) rect(x + r, y, 1, 1, 10)
      }
    }
    rect(0, 33, 128, 7, 7)
    rect(0, 34, 128, 4, 9)
    rect(0, 34, 128, 1, 8)
    rect(53, 34, 22, 2, 7)
    cache.set(key, c)
    return c
  }
  function expedition(ctx, h, route, step, dye) {
    if ((h === 0 && window.Bram || h === 1 && window.Iris)) {
      ctx.drawImage(window.Bram.cell('road'+route, step), 0, 0)
      ctx.drawImage(runner(h, step, dye), 48, 3)
      return
    }
    ctx.drawImage(landscape(route), 0, 0)
    ctx.fillStyle = '#' + trails[route].split(' ')[10]
    for (let x = 0; x < 128; x++)
      if ((x + step * 3) % 24 < 5) ctx.fillRect(x, 36, 1, 1)
    ctx.drawImage(runner(h, step, dye), 48, 4)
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
  function actor(c, h, d, hit, clock, X, Y, ground, low, dye, customFX = false, info = null) {
    const pose = hit < 140 ? 3 : d >= -70 && d < 150 ? 2 : d >= -320 && d < 230 ? 1 : 0
    let x = Math.round((X * 480) / 1520),
      y = Math.round((Y * 200) / 563),
      feet = Math.round((ground * 200) / 563)
    c.save()
    native(c)
    if ((h === 0 && window.Bram || h === 1 && window.Iris) && info) {
      shadow(c, x, feet, 16, feet - y)
      c.translate(x,y)
      c.scale(1.5,1.5)
      const art = h ? window.Iris : window.Bram
      art.battle(c, looks.get(h), dye, 0, 0, d, hit, clock, low, info)
      c.restore()
      return
    }
    const beat = low ? 0 : Math.floor(clock / 320 + h) % 2
    const scale = 0.75
    shadow(c, x, feet, 13 * scale, feet - y)
    c.translate(x, y)
    c.scale(scale, scale)
    if (!low && hit < 75) c.filter = 'brightness(160%)'
    c.drawImage(hero(h, pose, beat, dye), -32, -60, 64, 64)
    if (!customFX && !low && d >= -65 && d < 110 && [0, 4, 6, 8, 9].includes(h)) {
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
  // Body plans use the same socket for the eyes and the same ground line.
  // k remains the encounter id, even when an environment supplies a variant.
  const plans = [
    'runner',
    'shell',
    'root',
    'coil',
    'wing',
    'wisp',
    'heavy',
    'wing',
    'guard',
    'drake',
    'drake',
    'robe',
    'storm',
    'seraph',
    'heavy',
    'hydra',
  ]
  const feather = trim.feather
  const fin = '......C/.....Cc/...CCcb/..Cccba/.ccbbab/ccbb.ab/bba...a/a'
  const paw = 'abcca/abccb/.bba/.uvv/aaaa'
  function anatomy(stamp, type, pose, stride) {
    const plan = plans[type],
      y = pose === 1 ? 1 : 0,
      lunge = pose === 2 ? 2 : 0
    const pair = (x, j, art) => {
      for (const s of [-1, 1]) stamp(16 + x * s, j, art, s)
    }
    const face = (x, j) => {
      stamp(
        x,
        j,
        '...abccccba/.abCCCCCccba/abcccccccbbba/acbbbaaaaaaba/abaaaaaaaaaaa/aayyyaaaayyaa/.aooaaaaaooa/..abbbbbbba/...aaaaaaa',
      )
      if (pose === 3) stamp(x + 2, j + 5, 'www....ww')
    }
    const feet = (spread) => {
      for (const s of [-1, 1]) stamp(14 + s * (spread + stride), 25 - Math.max(0, s * stride), paw)
    }
    if (plan === 'runner' || plan === 'shell') {
      const bug = plan === 'shell'
      feet(7)
      if (bug) {
        feet(3)
        stamp(
          5,
          12 + y,
          '......abbbbbb/....bCCCCCcccbb/...bCwwCCccabbcb/..bCwCCcccaacccbb/.bCCCccccaaccccbba/.bcccbbbaabbcccbba/bbbbaaaabbbbbbbbaa/baaabcccbbaabbbbaaa/aaabbbccbbbbaaaaabb/..aaabbbbbbbbbaaa',
        )
        pair(9, 21 + y, 'abbba/.bccba/..abba/...avv/....aa')
      } else {
        stamp(
          20,
          11 + y,
          '........uw/.......uwu/......uuvv/.....uuvvv/...uuuvvv/.ucccvvv/ccbbaaa/bbbaa/aa',
        )
        stamp(
          8,
          17 + y,
          '..bCCCCccccbbb/.bcccccbbbbbbba/ccbbbbbaabbbbbaa/bbbbbbaaaabcccbba/abbaaaaaaabbccbba/abccba...aabbbba/abbba.....abbbba/abbaa.....aabba',
        )
        for (const x of [5, 14]) stamp(x - lunge, 9 + y, crests[0])
      }
      face(5 - lunge, 14 + y)
      stamp(3 - lunge, 21 + y, bug ? 'u.a...u/uvauauv/.vv.vv' : 'kkkuuuuu/kkwwwuuv/.uuuvvvv/..vvv')
      if (!bug) stamp(12 - lunge, 21 + y, 'uwwwwwu/.uuuuv/..uvv/..v')
      return
    }
    if (plan === 'coil' || plan === 'hydra') {
      stamp(
        5,
        22,
        '...bCCCCccccccccbb/.bccbbbbbbbbbbbbccb/abbbaaaaaaaaaaaabbbb/bbaabCCccccccccbaabb/abaaabbbbbbbbbbbaaaa/.abcccccccccbbbbbaa/...aabbbbbbbbbbaa/......aaaaaaa',
      )
      for (const s of [-1, 1]) {
        stamp(16 + s * 5, 13 + y, '..cCb/.cCcb/cCcb/ccba/cba/cba/ccb/bcccb/bbccc/abbba', s)
        if (plan === 'hydra') {
          stamp(
            16 + s * 5,
            10 + y,
            '....bcca/....bcCca/.....bcca/.....bcca/.....bcca/....bccba/...bccba/..bccba/.bccba/ccba/cba/ba',
            s,
          )
          stamp(
            16 + s * 7,
            3 + y,
            '..c...c/.bCcccba/bcCCcccb/abbbbaaa/aaaayyaa/aaaaooa/.auuua/..v.v',
            s,
          )
        }
      }
      if (plan === 'coil') {
        pair(6, 7 + y, fin)
        pair(6, 19 + y, '....C..C/...Cc.cC/..Cc.cCb/.Ccbccba/ccccbba/bbbaa')
      }
      face(9 - lunge, 9 + y)
      stamp(10 - lunge, 17 + y, 'auwwuwuwa/.auavava/..v...v')
      return
    }
    if (type === 9) {
      stamp(
        18,
        14 + y,
        '..........C/.........Cc/........Ccb/.........cb/.........cb/........ccb/.......ccb/.....cccb/...cccbba/.bccbbaa/bbbbaa',
      )
      stamp(
        12,
        15 + y,
        '..bCCCCcb/.bcccccbbb/bccbbbbbbba/bbbboyyyobba/abbbyyooobba/.abboyyyobba/.abbbyoobba/..abbbooba/..aabbbba/..aaaaaa',
      )
      feet(4)
      stamp(
        17,
        pose === 1 ? 10 : 4,
        '..........c/........bcC/......bcCCb/....bccbbcb/...bccbbbca/..bccbbabca/.bccbba.aba/bccbaa..aba/ccbba....a/cbbaa/bba/ba/a',
      )
      stamp(7 - lunge, 6 + y, 'w......w/uw.....uw/.uvv....uvv/..vvv....vvv')
      face(7 - lunge, 10 + y)
      stamp(4 - lunge, 16 + y, 'abcccccccba/kkbbbbbbbba/kkuaaaaaaua/.awwwwuwua/..auvvvvva')
      return
    }
    const avian = type === 7 || plan === 'seraph'
    if (['wing', 'drake', 'seraph'].includes(plan)) {
      pair(5, pose === 1 ? 14 : 7, avian ? feather : wing)
      if (plan === 'drake') pair(5, 16 + y, fin)
      if (type === 10) pair(7, 5 + y, '....o/...oy/..oyR/.oyRr/oyRrr/yRrr/rRr/rr')
    }
    if (plan === 'wing' || plan === 'wisp') {
      stamp(
        10,
        16 + y,
        '..bCCcccba/.bCCcccbbba/bcccccbbbbaa/bbccbbbbbaaa/abbbbbbaaaa/.abbbbbaaa/..aabbbba/....aba',
      )
      if (plan === 'wisp') {
        stamp(
          9,
          20 + y,
          'aabcccccbbbaa/.aabcccbbbaaa/..aabbbbbaaaa/...aabbbbaaaa/....aabbbbbaa/......abbbbba...c/.......abbbcccccb/.........abbbbb',
        )
        pair(5, 16 + y, '...C/..Cc/.ccb/bbba/aab/.aa')
      } else pair(2, 22 + y, 'ooo/yoy/y.y')
      pair(6, 7 + y, crests[type])
      face(9 - lunge, 10 + y)
      stamp(10 - lunge, 17 + y, avian ? 'yyyyyyy/.oyyyo/..yo/..o' : 'auuauua/.u...u')
      return
    }
    const heavy = plan === 'heavy',
      robe = plan === 'robe'
    if (!robe) feet(heavy ? 6 : 4)
    if (plan === 'root') {
      pair(
        3,
        17 + y,
        'bbccb/bbcbba/bbcaba/bbcaba/bbcabb/bbcc.bb/bbbc.bbb/abbcb..bb/abbbb...bb/.abbbb...bbb/..aabbb',
      )
      pair(4, 5 + y, '..c....c/.bcC..cC/.bccbcb/..bbbbb/..bb..bb/bbb')
    } else if (robe) {
      pair(
        0,
        16 + y,
        'Cccba/Cccba/Cccba/wwuuvv/Cccbbba/Cccbcba/Cccbccba/Cccbbccb/Cccbbccba/cccbabccba/cccbabbccba/wwuuwwwuuwwu/uvvvuvvvuvvvv',
      )
      pair(7, 10 + y, '.....w/....wC/...wCC/..wCCc/.wCCc/Cccc/ccb/bb')
      pair(6, 7 + y, 'C/cc/Cbc/ccb/.cb/.bb/.bb/.ba/.ba/.a')
    } else {
      stamp(
        8,
        15 + y,
        '...bccccccccb/.bCCCCCCCCcccb/bcccccCCcccbbba/cccccbbbbbbbbba/bbbbbaaaaabbbba/abbbbcccccbbbaa/.abbcccccccbba/.abbcccccbbbba/.abbbbbbbbbbba/..aaaaaoaaaaa/..abbbbbbbbba',
      )
    }
    for (const s of [-1, 1]) {
      const x = 16 + s * 6 + (s < 0 ? -lunge : 0)
      stamp(
        x,
        17 + y - (s < 0 ? lunge : 0),
        heavy
          ? 'abCCCcb/accCccba/abcccbba/abbbbbaa/.aaaaaa/.bcccba/.ccCccba/.bbbbbaa/.avuvuva/..aaaaa'
          : 'abccba/bcCCcb/bbbbbb/auuaua/aaaaaa',
        s,
      )
      if (!robe && type !== 14 && type !== 12) stamp(16 + s * 8, 7 + y, crests[type % 10], -s)
    }
    face(9 - lunge, 10 + y)
    if (plan === 'guard' || plan === 'seraph') {
      stamp(
        8 - lunge,
        8 + y,
        '...uwwwwuu/...uwwuuuvv/.uuuuuuvvvvvv/uvvvvuuvvvvvvv/jjjjjuujjjjjjj/.....uu/.....uv/.....vv',
      )
      stamp(17, 17 + y, glyphs.guard)
      stamp(3 - Math.min(1, lunge), 9 + y, glyphs.sword)
    }
    if (plan === 'root')
      stamp(9, 17 + y, 'bcccbbbbbccb/bcbabaaaabcb/bbaaabababb/bbabbbabbab/bb.b.b..b.b/b..b.b....b')
    if (type === 6) stamp(9 - lunge, 17 + y, 'uwwkkwwwu/.uukkwwu/..vvvvv')
    if (type === 14) {
      pair(7, 11 + y, '..uuuvvv/.uccccbv/uccbbbaa/ccbaabbb/bbaacCCb/aaaacbCb/.aaacCCb/..aabbbb')
      stamp(
        11,
        18 + y,
        'aaaaaaaaaa/abbbllbbba/abblyylbba/ablyaaylba/abblaylbba/abbbllbbba/abbblbbbba/aaaaaaaaaa',
      )
    }
    if (plan === 'storm') {
      pair(6, 11 + y, '....w..u/...uwuu/..wuuuvv/.wuuuvvv/uuuvvvva/vvvaaaaa')
      stamp(
        2,
        5 + y,
        '.....l/....ly/...lyy/...ly/..ly/.lyyyy/lyyyyl/...yl/..yl/.yl/yl/y/y/o/o/o/o/o/o',
      )
      stamp(10, 17 + y, 'uwwwuuuuuwu/.uuuvuvvvu/..uvvuuvv/...uvuuv/....uvu/.....u')
    }
    if (plan === 'seraph')
      pair(7, 18 + y, '..uvu/..uvvu/..uvvvu/..uvvvu/...uvvvu/...uvvu.u/...uvu..u/....uv.../.....u')
    if (plan === 'drake') stamp(9 - lunge, 17 + y, 'uuuuuuuuuu/.wkkkuuuu/.ukukuuv/..vwwwv')
  }
  function beast(k, pose, regional, boss, stride = 0) {
    const type = regional >= 0 ? regionalTypes[regional] : k,
      index =
        regional < 0
          ? [3, 0, 7, 2, 5, 0, 6, 3, 0, 4, 6, 2, 5, 8, 7, 4][k]
          : [0, 3, 6, 2, 1, 4, 8, 7, 3, 5][regional]
    return tile(
      'm' + k + ':' + pose + ':' + regional + ':' + boss + ':' + stride,
      palette(index),
      (box, stamp) => {
        const y = pose === 1 ? 1 : 0
        anatomy(stamp, type, pose, stride)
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
        if (boss)
          stamp(
            10,
            (type === 0 || type === 1
              ? 8
              : type === 8 || type === 13
                ? 3
                : type === 3 || type === 15
                  ? 4
                  : 5) + y,
            'l....l....l/yy..yyy..yy/yoyyyoyyyoy/oyyyyyyyyyo/oooorrroooo',
          )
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
    const size = boss ? 64 : 30,
      ground = Math.round((y * 1000) / 563)
    const recoil = low ? 0 : pose === 2 ? -5 : pose === 3 ? 3 : 0
    let u = Math.round((x * 480) / 304 + recoil * Math.min(1, size / 56))
    const v = ground - hover
    c.save()
    native(c)
    shadow(c, u, ground, boss ? 16 : Math.round(size / 4), ground - v)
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
  // Companions are decorative. They never take an actor or targeting slot.
  // The terminal embeds the approved sheet in its renderer.
  const foxFrames = []
  function petAt(id, evolved, ms) {
    const sheet = window.fireFox
    if (id !== 0 || evolved || !sheet) return pet(id, evolved, Math.floor(ms / 400) % 2)
    const f = Math.floor(ms * sheet.fps / 1000) % sheet.frames.length
    if (foxFrames[f]) return foxFrames[f]
    const sprite = document.createElement('canvas')
    sprite.width = sprite.height = 24
    const ctx = sprite.getContext('2d')
    sheet.frames[f].forEach((line, y) => {
      const row = sheet.lines[line]
      for (let x = 0; x < row.length; x++) {
        if (row[x] === ' ') continue
        ctx.fillStyle = sheet.palette[row.charCodeAt(x) - 65]
        ctx.fillRect(x, y, 1, 1)
      }
    })
    return foxFrames[f] = sprite
  }
  function pet(id, evolved, beat) {
    const colors = palette([6, 0, 7, 2, 4, 3, 6, 3, 6][id])
    if (id === 6 || id === 8) Object.assign(colors, { b: '#a95529', c: '#f39a25', C: '#ffe37e' })
    return tile('pet:' + id + ':' + evolved + ':' + beat, colors, (box, stamp) => {
      const y = beat,
        bird = [2, 4, 7].includes(id)
      const pair = (x, j, art) => {
        for (const s of [-1, 1]) stamp(16 + x * s, j, art, s)
      }
      if (bird || id === 3 || (id === 5 && evolved)) {
        pair(5, beat ? 17 : 10, id === 3 ? wing : trim.feather)
        if (id === 4) stamp(3, 18 + y, trim.fire)
      }
      if ([0, 6, 8].includes(id)) {
        stamp(
          2,
          10 + y,
          id === 6
            ? '..bccc/.bCcccb/bCcb.bcb/bcb..bb/bcb/bcb/bcb/bcb/.bcb/.bccb/..bcccb/...bbbbb'
            : id === 8
              ? '..CCCCc/.CwwwCcb/CwccbcCb/CcbbbcCb/Ccb.bCcb/Ccccccba/bcccbbba/abbaaaa/abbba/abccba/.bcccbba/..bccccbb/....bbbb'
              : 'ww/wuw/wuuC/.uccc/.bccc/.abbc/..bccb/..abbcb/...abccb/....abbbb',
        )
      }
      stamp(
        10,
        17 + y,
        '..bCCCCccba/.bCccccccbb/bcccbuuwwuv/bcbbbuwwwuv/abbbbuuuuuv/.abbbaauuv/.aabbbbbb',
      )
      pair(2, 24, bird ? 'yoy/ooo' : 'cccb/abbba/aaaa')
      if (id === 1 || id === 8) pair(4, 9 + y, '.bccb/bCcccb/bcbbba/bcbbaa/abbaa')
      if ([0, 3, 5, 6, 7].includes(id))
        pair(3, 7 + y, id === 3 ? trim.horn : '....c/...Cc/..Cwc/.Cwsc/Cwsbc/ccbbb')
      if (id === 5) stamp(9, 7 + y, '..Ccc/.Ccccb/Ccbbba/ccba/cba/cba/ba')
      stamp(
        10,
        11 + y,
        '...bCCCCccba/..bCwwCccccba/.bCcccccccbba/bccccccccccbba/bccuwucccuwuva/bcukwuuuuukwva/bcukkuffuukkva/abuuuuuuuuuuva/.abuuwwkwwuva/..abvvvvvvva/...aaaaaaaa',
      )
      if (bird) stamp(17, 18 + y, 'yyy/oy/oo')
      if (id === 7) stamp(12, 14 + y, 'uvuuu...uuuvu/vuuwuu.uuwuuv/ykkwyo.oywkky/ykkuyo.oyukky')
      if (id === 1) stamp(15, 17 + y, 'uwwwu/wkkkw/uwkwu')
      if (id === 5) stamp(17, 5 + y, '....w/...wy/..wy/..ly/.ly/ly/yo')
      if (id === 4 || id === 2) stamp(12, 7 + y, id === 4 ? trim.fire : 'C....C/cC..Cc/.cCCc/..cc')
      if (id === 6) stamp(14, 11 + y, 'yyy/ywy/oyo')
      if (evolved) {
        stamp(10, 20 + y, 'rrRRRrrryyy/.rrRRrrroy/..rrr...y')
        if (id === 2) stamp(12, 3 + y, 'C.......C/cC....CC/.cCCCCc/..cccc/..cyyc/..cyyc/..cccc')
        else if (id === 7) pair(2, 5 + y, '......w/.....wu/....wuu/...wuuv/..wuvvv/.yuvvv/yyvvv')
        else if (id !== 5) stamp(12, 6 + y, 'l...l...l/yy.lyl.yy/yoyyyyyoy/oyyyRyyyo')
        if (!bird && id !== 3) stamp(4, 20 + y, '....RRrrr/.RRRRrr/rrr')
      }
      if (id === 8) stamp(19, 20 + y, '..y/.yoy/yylyy/yoyoy/.ooo')
    })
  }
  function follow(c, companion, t, low, ground = 182) {
    if (!companion) return
    const [id, evolved] = companion
    const beat = low ? 0 : Math.floor(t / 400) % 2
    const up = [2, 3, 4, 7].includes(id) ? 10 + beat * 2 : 0
    const x = ground === 182 ? 65 : 94
    c.save()
    native(c)
    shadow(c, x, ground, 7, up)
    c.drawImage(petAt(id, evolved, low ? 0 : t), x - 12, ground - 20 - up, 24, 24)
    c.restore()
  }
  return { runner, landscape, expedition, pet, petAt, follow, equip, actor, monster, hero, portrait, beast, march, flightHeight }
})()
