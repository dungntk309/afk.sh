// Native indexed pixel art. Positions are measured from the floor, positive upwards.
window.drawFieldCast = function () {
  const palette =
    '101029 221939 392552 593582 8245ae b95ee3 f49bff ffe5ff 2e2040 572740 99423a de743b ffb943 fff8ba 852f43 db5b50 ff9965 ffda97 151837 24204c 41427c 676fac a1b3d9 e9f9ff 143253 205180 348eb4 76edff bdeeff ffffff 11504a 389554 a8ef64 b47749 f2bc74 fff1bd'
      .split(' ')
      .map((s) => parseInt(s, 16))
  const tile = document.createElement('canvas')
  tile.width = 768
  tile.height = 576
  const ctx = tile.getContext('2d'),
    data = ctx.createImageData(768, 576)
  let dx, dy
  function dot(i, x, y) {
    let p = ((dy - Math.round(y)) * 768 + dx + Math.round(x)) * 4
    const rgb = palette[i]
    data.data.set([rgb >> 16, (rgb >> 8) & 255, rgb & 255, 255], p)
  }
  function line(i, x, y, ...a) {
    for (let k = 0; k < a.length; k += 2) {
      const u = a[k],
        v = a[k + 1],
        n = Math.max(1, Math.abs(u - x), Math.abs(v - y))
      for (let j = 0; j <= n; j++) dot(i, x + ((u - x) * j) / n, y + ((v - y) * j) / n)
      x = u
      y = v
    }
  }
  function p(i, ...a) {
    const ys = a.filter((_, j) => j % 2)
    for (let y = Math.min(...ys); y <= Math.max(...ys); y++) {
      let xs = []
      for (let j = 0; j < a.length; j += 2) {
        let x = a[j],
          v = a[j + 1],
          k = (j + 2) % a.length,
          b = a[k + 1]
        if (v > y != b > y) xs.push(x + ((a[k] - x) * (y - v)) / (b - v))
      }
      xs.sort((a, b) => a - b)
      for (let j = 0; j < xs.length; j += 2)
        for (let x = Math.ceil(xs[j]); x <= xs[j + 1]; x++) dot(i, x, y)
    }
    line(i, ...a, a[0], a[1])
  }
  function shift(x, y, draw) {
    dx += x
    dy -= y
    draw()
    dx -= x
    dy += y
  }
  function astral(x, y, t, power) {
    const angle = t * 0.00175 + power * 0.85
    const pulse = Math.max(0, Math.sin(t * 0.007)) ** 6
    const r = 5.2 + 1.1 * pulse + 2.8 * power
    const shape = (color, size) => {
      const points = []
      for (let i = 0; i < 8; i++) {
        const a = angle + i * Math.PI / 4
        const radius = size * (i % 2 ? 0.33 : i % 4 ? 0.81 : 1)
        points.push(Math.round(x + radius * Math.cos(a)), Math.round(y + radius * Math.sin(a)))
      }
      p(color, ...points)
    }
    shape(11, r + 1)
    shape(12, r)
    shape(13, r - 2)
    shape(29, 1 + pulse)
    for (let j = 0; j < 3; j++) {
      const a = t * 0.003 + j * 2.094
      const b = Math.max(0, Math.sin(t * 0.009 + j * 4))
      const u = x + Math.round(Math.cos(a) * 12), v = y + Math.round(Math.sin(a) * 9)
      if (b > 0.24) dot(j === 1 ? 6 : 13, u, v)
      if (b > 0.86) {
        line(7, u - 1, v, u + 1, v)
        line(29, u, v - 2, u, v + 2)
      }
    }
  }

  function wolf(f, t = 0) {
    const l = [0, -3, -6, 5][f],
      h = [0, -9, -2, 4][f] + Math.round(1.3 * Math.sin(t * 0.004)),
      back = [0, 1, 3, -3][f]
    // Far legs, tail and flank.
    p(0, -17 + l, 24 + h, -11 + l, 23 + h, -16, 7, -15, 1, -23, 1, -22, 4, -19, 5)
    p(24, -16 + l, 24 + h, -12 + l, 22 + h, -17, 8, -16, 2, -22, 2, -18, 5)
    p(0, 10, 22, 16, 17, 9, 10, 12, 1, 4, 1, 5, 4, 8, 5, 4, 12)
    p(19, 11, 22, 15, 17, 8, 10, 11, 2, 5, 2, 9, 4, 5, 12)
    shift(0, back, () => {
      const tip = 33 + Math.round(4 * Math.sin(t * 0.005)) - (f === 1 ? 6 : 0)
      p(0,14,28,22,28,29,tip+3,28,tip-7,31,tip-6,26,19,18,17)
      p(20,16,27,22,26,28,tip,26,tip-8,28,tip-7,25,20,19,19)
      p(22,21,26,28,tip,26,tip-7,25,tip-5,23,23)
      line(23,23,27,28,tip)
    })
    p(
      0,
      -16 + l,
      32 + h,
      -4,
      30 + back,
      13,
      30 + back,
      20,
      27 + back,
      22,
      20,
      19,
      15,
      23,
      10,
      21,
      3,
      22,
      0,
      13,
      0,
      14,
      3,
      18,
      4,
      18,
      9,
      9,
      16,
      1,
      15,
      -9 + l,
      12 + h,
      -17 + l,
      18 + h,
    )
    p(
      19,
      -15 + l,
      31 + h,
      -3,
      29 + back,
      12,
      29 + back,
      19,
      26 + back,
      21,
      20,
      18,
      15,
      22,
      10,
      20,
      3,
      15,
      2,
      19,
      5,
      19,
      10,
      9,
      17,
      -7 + l,
      14 + h,
      -15 + l,
      18 + h,
    )
    p(20, -9 + l, 31 + h, 11, 29 + back, 18, 26 + back, 9, 26, 4, 22, -8 + l, 20 + h)
    p(21, 8, 28 + back, 15, 28 + back, 19, 25 + back, 12, 26, 7, 23, 10, 27)
    p(18, 15, 23, 12, 18, 19, 11, 12, 14, 7, 19, 4, 18, 8, 22)
    line(22, 17, 26 + back, 20, 23 + back, 20, 19)
    line(21, 19, 13, 22, 10, 20, 5)
    p(22, 18, 5, 20, 5, 21, 1, 14, 1, 15, 3)
    line(23, 15, 3, 18, 4)
    dot(19, 17, 1)
    const foot = [-8, -14, -29, -4][f]
    p(
      0,
      -13 + l,
      22 + h,
      -4 + l,
      24 + h,
      -7 + l,
      13 + h,
      foot + 1,
      4,
      foot + 2,
      0,
      foot - 7,
      0,
      foot - 6,
      3,
      foot - 3,
      4,
      -13 + l,
      14 + h,
    )
    p(20, -12 + l, 22 + h, -5 + l, 23 + h, -8 + l, 14 + h, foot, 3, foot - 2, 3, -12 + l, 14 + h)
    line(21, -11 + l, 16 + h, foot - 2, 4)
    p(22, foot - 2, 6, foot, 4, foot + 1, 1, foot - 6, 1, foot - 5, 3)
    line(23, foot - 5, 3, foot - 2, 4)
    dot(19, foot - 3, 1)
    shift(l, h, () => {
      p(
        0,
        -22,
        33,
        -23,
        42,
        -15,
        37,
        -8,
        40,
        -10,
        37,
        1,
        39,
        -2,
        35,
        6,
        35,
        1,
        31,
        7,
        27,
        -3,
        27,
        0,
        22,
        -7,
        23,
        -9,
        17,
        -12,
        20,
        -15,
        14,
        -19,
        19,
        -21,
        24,
        -27,
        23,
        -32,
        27,
        -25,
        30,
      )
      p(
        20,
        -21,
        33,
        -22,
        40,
        -15,
        36,
        -9,
        39,
        -11,
        36,
        -1,
        38,
        -4,
        34,
        4,
        34,
        -1,
        31,
        5,
        28,
        -5,
        29,
        -2,
        24,
        -8,
        26,
        -10,
        20,
        -16,
        24,
        -20,
        27,
      )
      p(21, -18, 33, -7, 37, -10, 34, 2, 34, -6, 31, 1, 30, -8, 28, -11, 22)
      p(22, -16, 34, -3, 38, -8, 34, 2, 34, -8, 32, -4, 30, -12, 31, -10, 28, -17, 30)
      line(23, -14, 35, -3, 38)
      line(23, -8, 34, 1, 34)
      line(27, -7, 32, -3, 33)
      p(22, -22, 28, -14, 27, -11, 25, -15, 25, -12, 21, -16, 23, -15, 16, -19, 21)
      p(23, -21, 27, -16, 26, -18, 24, -16, 20, -20, 23)
      p(0, -21, 32, -15, 42, -14, 34, -18, 29)
      p(21, -20, 32, -16, 40, -16, 34)
      line(22, -20, 33, -16, 40)
      p(19, -25, 29, -21, 35, -17, 32, -20, 27, -26, 25, -30, 27)
      p(21, -27, 29, -22, 34, -19, 33, -24, 29)
      p(0, -26, 29, -19, 32, -21, 29, -25, 28)
      line(12, -24, 29, -21, 30)
      dot(13, -23, 29)
      p(22, -30, 27, -24, 27, -19, 29, -22, 25, -27, 24)
      line(23, -29, 27, -25, 27, -22, 28)
      line(0, -31, 27, -29, 27, -30, 26)
      if (f === 2) {
        p(0, -29, 25, -20, 27, -21, 21, -28, 19, -26, 22)
        p(14, -27, 21, -21, 25, -22, 22)
        line(23, -27, 25, -27, 23)
        line(22, -27, 20, -22, 21)
      } else {
        line(0, -28, 25, -23, 26)
        dot(23, -25, 25)
      }
    })
  }
  function beetle(f, t = 0) {
    const breath = Math.round(1.4 * Math.sin(t * 0.004))
    const y = [0,-6,3,-4][f] + breath
    const x = [0,3,-4,4][f]
    // Articulated legs, a single arched carapace, and a forked basalt horn.
    for (const side of [-1,1]) {
      for (let i = 0; i < 3; i++) {
        const foot = -16 + i * 17 + side * 4
        const knee = foot - 5 * side, h = 13 + y + i
        const hip = x - 7 + i * 9
        p(0,hip,h+8,knee,h+5,foot+2,1,foot-3,0,knee-3,h-1,hip,h-3)
        p(side < 0 ? 19 : 20,hip,h+6,knee,h+3,foot,3,knee-2,h-1)
        if (side > 0) {
          line(21,knee-1,h+2,foot,3,foot+1,2)
          line(22,foot-1,5,foot,3)
          line(20,foot-2,1,foot+2,1)
        }
      }
    }
    shift(x,y,()=>{
      p(0,-20,25,-10,35,0,43,13,43,21,37,25,27,24,16,13,10,-8,10,-20,16)
      p(19,-8,26,0,40,13,41,22,32,23,18,12,13,-5,14)
      p(20,-6,26,0,41,12,41,20,35,23,26,16,21,5,20)
      p(21,-5,30,1,41,12,41,19,36,9,37,3,33)
      line(22,0,40,3,42,12,42,16,39)
      p(0,-5,24,1,39,6,42,3,35,1,28,4,20,14,17,3,16)
      p(10,1,24,9,21,22,26,20,21,10,17,4,19)
      p(12,1,24,10,22,22,27,18,23,10,20,3,22)
      line(13,4,23,9,22,14,24)
      p(0,-22,26,-17,34,-7,36,0,30,-1,17,-8,12,-20,14)
      p(20,-20,26,-16,33,-8,34,-2,30,-7,24,-16,22)
      p(21,-17,29,-14,33,-8,33,-11,29)
      line(22,-17,32,-13,34,-8,34)
      p(12,-17,21,-8,24,-11,19,-16,18)
      line(13,-16,20,-12,21)
      // The horn tips forward on impact.
      const tip = [44,50,30,39][f]
      p(0,-14,24,-22,33,-26,tip+3,-20,tip-2,-17,tip+2,-17,tip-5,-15,32,-8,29)
      p(20,-15,26,-21,34,-24,tip,-20,tip-4,-18,tip-1,-18,tip-6,-16,31,-11,29)
      line(22,-24,tip,-21,34,-16,28)
      line(21,-15,28,-11,29)
      line(21,-22,tip-4,-20,tip-6,-18,tip-5)
      line(22,-22,tip-3,-20,tip-5)
      line(21,5,34,9,37,14,36)
      line(21,17,33,20,29)
      line(20,6,15,11,14,17,16)
      p(0,-14,14,-21,13,-25,19,-20,17,-12,18)
      line(21,-23,17,-20,14,-16,14)
    })
  }
  function treant(f, t = 0) {
    const wave = Math.sin(t * 0.0038)
    const lean = [0,4,-6,5][f] + Math.round(1.5 * wave)
    const lift = [0,-6,2,-4][f] + Math.round(1.5 * Math.cos(t * 0.0038))
    // Stumpy roots stay planted under a swaying moss mantle.
    for (const s of [-1,1]) {
      const x = s * 10
      p(0,lean,27+lift,lean+s*14,24+lift,x+s*5,6,x+s*11,0,x-s*7,0,x-s*5,10)
      p(8,lean,24+lift,lean+s*12,22+lift,x+s*3,6,x+s*7,2,x-s*4,2,x-s*2,9)
      line(10,x-3,12,x-4,5,x-6,2)
      line(9,x,7,x+2,2)
    }
    shift(lean,lift,()=>{
      const hand = [-20,-17,-26,-16][f], y = [13,22,26,15][f]
      p(0,-8,32,-19,27,hand-4,y+3,hand-5,y-4,hand+3,y,hand+4,y+7,-7,22)
      line(10,-14,26,hand-2,y+3,hand-4,y-1)
      p(0,-14,36,11,40,17,24,15,13,4,10,-10,12,-15,19)
      p(30,-13,33,10,38,15,23,11,16,7,18,3,13,-3,17,-8,14,-13,22)
      p(31,-11,31,8,37,14,26,8,25,4,19,-2,24,-9,19)
      const ax = [18,21,-9,21][f], ay = [12,20,17,13][f] + Math.round(wave*2)
      p(0,7,32,17,28,ax+5,ay+3,ax+4,ay-4,ax,ay-1,ax-3,ay-5,ax-6,ay+1,10,20)
      p(9,9,29,15,26,ax+3,ay+3,ax+2,ay-1,ax,ay+2,ax-3,ay-2,ax-4,ay+2,12,21)
      line(11,11,28,ax-3,ay+2)
      p(30,4,35,14,36,20,25,15,26,12,22,7,26)
      line(31,10,34,15,32,18,27)
      // Pale heartwood mask, two dark eye sockets and one notched edge.
      p(0,-18,42,-10,49,5,48,13,41,10,29,-2,19,-14,24)
      p(33,-16,41,-10,47,5,46,11,40,8,30,-2,21,-13,25)
      p(34,-16,41,-10,47,3,45,6,38,3,31,-3,24,-12,26)
      p(35,-14,42,-8,46,0,44,-5,42,-7,35,-10,41)
      p(0,-14,36,-10,36,-9,31,-11,29,-14,31)
      p(0,-5,35,1,37,0,31,-3,29,-5,30)
      line(13,-13,32,-12,32)
      line(13,-3,32,-2,32)
      line(9,-8,27,-6,27)
      line(9,7,31,4,30,5,27)
      line(33,-9,45,-8,40,-6,38)
      // One crooked sapling with a pair of leaves.
      const tip = Math.round(4 * Math.sin(t*0.005-1)) - (f === 2 ? 7 : 0)
      p(0,-17,40,-16,47,-8,51,4,50,11,46,15,38,6,40,4,37,-2,43,-9,44)
      p(30,-16,42,-15,46,-8,50,4,49,10,45,13,40,6,42,4,39,-2,45,-10,45)
      p(31,-15,45,-9,49,2,49,9,45,5,44,0,46,-9,47)
      line(32,-13,47,-8,49,1,49)
      line(9,-2,49,tip,55,tip+4,59)
      line(11,-3,49,tip-1,55)
      shift(tip,55,()=>{
        p(0,0,0,3,7,13,9,9,2)
        p(31,1,1,4,6,11,8,8,3)
        line(32,2,3,5,6,10,7)
        p(0,0,0,-7,-1,-13,5,-5,6)
        p(31,-2,1,-7,0,-11,4,-5,5)
        line(32,-10,4,-6,4,-3,2)
      })
    })
  }
  for (let f = 0; f < 4; f++) {
    dx = f * 192 + 96
    dy = 275
    wolf(f)
    dy = 419
    beetle(f)
    dy = 563
    treant(f)
  }
  ctx.putImageData(data, 0, 0)
  // Keep deferred hero draws separate from monsters. The atlas stays immutable.
  const draws = [astral, wolf, beetle, treant]
  const strideBytes = tile.width * 4
  const cellBytes = 192 * 4
  const cells = Array.from({ length: 2 }, () => {
    const canvas = document.createElement('canvas')
    canvas.width = 192
    canvas.height = 144
    return canvas
  })
  tile.animate = (row, ...args) => {
    dx = 96
    dy = 131
    for (let y = 0; y < 144; y++) data.data.fill(0, y * strideBytes, y * strideBytes + cellBytes)
    draws[row](...args)
    const live = cells[row ? 1 : 0]
    live.getContext('2d').putImageData(data, 0, 0, 0, 0, 192, 144)
    return [live, 0, 0, 192, 144]
  }
  return tile
}
