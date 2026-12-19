// Optional pixel renderer for Blood Vanguard. Keep the original pose anchors.
function pixelVanguard(bram) {
  const paint = bram.paint
  const cache = new Map()
  const ramps = {
    cloth: ['0c1025', '1c193b', '343263', '515184', '7384ad', 'a7cce3', 'fff9e9'],
    scarf: ['391432', '731637', 'ae1934', 'ea3037', 'ff6140', 'ffad66'],
    metal: ['171431', '353464', '585a90', '8097c8', 'b2dfeb', 'f9fff0'],
    gold: ['21172f', '4f2b38', '844536', 'bf7540', 'f8ba61', 'ffe5a4'],
    skin: ['462139', '88383d', 'cb6145', 'fa9861', 'ffd492', 'fff2ca'],
  }
  for (const key in ramps)
    ramps[key] = ramps[key].map((hex) => hex.match(/../g).map((v) => parseInt(v, 16)))
  function sprite(s, id, height) {
    const key = [id, Math.floor(s.clock * 0.0025) % 2, height].join('/')
    if (cache.has(key)) return cache.get(key)
    const tile = document.createElement('canvas')
    tile.width = tile.height = 320
    const c = tile.getContext('2d', { willReadFrequently: true })
    paint(c, s, id, 0, 160, 190, height)
    const data = c.getImageData(0, 0, 320, 320)
    const p = data.data,
      src = p.slice()
    for (let i = 0; i < p.length; i += 4) {
      const x = ((i / 4) % 320) - 160,
        y = Math.floor(i / 1280) - 190
      const [r, g, b, a] = [src[i], src[i + 1], src[i + 2], src[i + 3]]
      if (a < 100) {
        p[i + 3] = 0
        continue
      }
      const v = 0.32 * r + 0.53 * g + 0.15 * b
      let ramp = 'cloth',
        stops = [29, 52, 78, 114, 159, 211]
      if (r > g * 2.2 && r > b * 1.65 && g < 68 && b > g * 1.1 && y < -height * 0.19 && x < height * 0.09) {
        ramp = 'scarf'
        stops = [28, 47, 70, 97, 136]
      } else if (r > b * 1.18 && r > g * 1.09 && (g > b * 0.87 || r > b * 1.4)) {
        ramp = y < -height * 0.62 && x < height * 0.1 ? 'skin' : 'gold'
        stops = [51, 97, 140, 181, 221]
      } else if ((v > 70 && r > b * 0.82) || v > 116) {
        ramp = 'metal'
        stops = [40, 72, 102, 145, 192]
      }
      let shade = stops.filter((q) => v >= q).length
      if (src[i - 1280 + 3] < 100 && v > 64) shade = Math.min(stops.length, shade + 1)
      p.set(ramps[ramp][shade], i)
      p[i + 3] = 255
    }
    // Sparse accents in the two idle frames keep the eye readable at 2x.
    if (id === 0 && height === 152) {
      const cy = 190 - 66
      const cx = 160 + 24
      for (let y = -26; y <= 26; y++)
        for (let x = -16; x <= 16; x++) {
          const q = ((cy + y) * 320 + cx + x) * 4
          if (!p[q + 3]) continue
          const radius = Math.hypot((x - 0.15 * y) / 13, y / 24)
          if (radius > 0.84 && radius < 0.97) p.set(ramps.gold[y + x < -9 ? 4 : y + x < 10 ? 3 : 2], q)
          if (radius > 0.79 && radius <= 0.84) p.set(ramps.cloth[0], q)
        }
      for (let n = 0; n < 12; n++) {
        const t = (n * Math.PI) / 6,
          y = Math.round(21.5 * Math.sin(t)),
          x = Math.round(11.6 * Math.cos(t) + 0.15 * y)
        const q = ((cy + y) * 320 + cx + x) * 4
        if (p[q + 3]) p.set(ramps.gold[5], q)
        if (p[q + 1283]) p.set(ramps.gold[1], q + 1280)
      }
      const rows = [
        '...ttmm..',
        '..tmttmp.',
        '.ttmppppu',
        '...pkkkku',
        '...puwcku',
        '...puuuuu',
        '...ppuuup',
        '....ppkkt',
        '.....puu.',
        '......p..',
      ]
      const inks = {
        t: ramps.cloth[1],
        m: ramps.metal[2],
        p: ramps.skin[2],
        u: ramps.skin[4],
        w: ramps.metal[5],
        k: ramps.cloth[0],
        c: [89, 222, 244],
      }
      rows.forEach((row, j) =>
        [...row].forEach((ch, i) => {
          const q = ((190 - 110 + j) * 320 + 160 + i) * 4
          if (inks[ch] && p[q + 3]) p.set(inks[ch], q)
        }),
      )
    }
    c.putImageData(data, 0, 0)
    if (cache.size > 40) cache.clear()
    cache.set(key, tile)
    return tile
  }
  return function (ctx, s, id, rank, x, y, height) {
    if (!bram.basic(s) || rank !== 0) return paint(ctx, s, id, rank, x, y, height)
    const t = ctx.getTransform()
    const size = 2
    const tile = sprite(s, id, Math.round((height * t.a) / size))
    ctx.save()
    ctx.resetTransform()
    ctx.imageSmoothingEnabled = false
    ctx.drawImage(
      tile,
      Math.round(t.a * x + t.e) - 160 * size,
      Math.round(t.d * y + t.f) - 190 * size,
      320 * size,
      320 * size,
    )
    ctx.restore()
  }
}
