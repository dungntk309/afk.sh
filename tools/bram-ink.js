// Bram • 128px idle study. One letter per ink, transparent dots.
// Origin at upper left; anchor between boots (68,121).
function bramInk() {
  const palette = {
    K: '0c0d21',
    N: '191831',
    B: '292548',
    D: '38416a',
    M: '596997',
    S: '94acd3',
    I: 'cbe1ef',
    W: 'ffffed',
    C: '7af2ee',
    V: '235677',
    R: '621936',
    A: 'ae1b3e',
    F: 'ed3342',
    H: 'ff7654',
    L: '432035',
    T: '713838',
    O: 'aa5534',
    G: 'e18c45',
    Y: 'ffcb71',
    Z: 'fff0ab',
    P: 'ca6a50',
    U: 'ffa870',
    E: 'ffdb9d',
  }
  const grid = Array.from({ length: 128 }, () => Array(128).fill('.'))
  function row(x, y, s) {
    for (const ch of s) {
      if (ch !== '.') grid[y][x] = ch
      x++
    }
  }
  function stamp(x, y, lines) {
    lines.forEach((s, j) => row(x, y + j, s))
  }
  function box(c, x, y, w, h = 1) {
    for (let i = 0; i < h; i++) row(x, y + i, c.repeat(w))
  }
  function fill(c, ...p) {
    const ys = p.filter((v, i) => i % 2)
    for (let y = Math.min(...ys); y < Math.max(...ys); y++) {
      const cuts = []
      for (let i = 0, j = p.length - 2; i < p.length; j = i, i += 2) {
        if (p[i + 1] > y != p[j + 1] > y)
          cuts.push(Math.round(p[i] + ((y + 0.5 - p[i + 1]) * (p[j] - p[i])) / (p[j + 1] - p[i + 1])))
      }
      cuts.sort((a, b) => a - b)
      for (let i = 0; i < cuts.length; i += 2) box(c, cuts[i], y, cuts[i + 1] - cuts[i])
    }
  }
  // Split scarf. Ragged trailing edge and warm rim on the upward folds.
  fill(
    'R',
    73,
    25,
    55,
    25,
    44,
    31,
    32,
    32,
    20,
    28,
    11,
    29,
    2,
    36,
    12,
    33,
    22,
    36,
    30,
    41,
    42,
    41,
    58,
    34,
    69,
    35,
  )
  fill('A', 66, 26, 54, 25, 41, 32, 32, 32, 19, 27, 10, 29, 4, 34, 16, 31, 27, 37, 39, 39, 52, 34)
  fill('F', 58, 24, 42, 31, 33, 32, 46, 33, 63, 26)
  fill('F', 9, 30, 18, 27, 34, 32, 25, 32, 17, 29)
  row(52, 26, 'HHHFF')
  fill('A', 58, 30, 41, 40, 30, 46, 20, 46, 11, 49, 6, 55, 14, 51, 10, 56, 22, 51, 31, 51, 42, 47, 57, 36)
  fill('F', 52, 35, 33, 46, 21, 46, 13, 49, 26, 48, 34, 48, 47, 41)
  // Front leg, knee plate, strapped boot
  fill(
    'N',
    63,
    59,
    79,
    55,
    89,
    74,
    94,
    83,
    89,
    101,
    89,
    112,
    101,
    117,
    102,
    120,
    80,
    120,
    80,
    112,
    81,
    104,
    80,
    89,
    77,
    81,
    65,
    75,
  )
  fill('B', 68, 66, 80, 62, 89, 78, 90, 83, 81, 80)
  fill('D', 76, 66, 81, 65, 90, 80, 83, 75)
  fill('K', 74, 78, 85, 81, 81, 83, 91, 82, 82, 87)
  fill('T', 80, 85, 94, 82, 93, 88, 82, 90)
  fill('G', 82, 86, 94, 83, 93, 85)
  fill('B', 82, 91, 92, 88, 88, 106, 84, 110)
  fill('D', 89, 90, 92, 89, 88, 102, 86, 105)
  fill('T', 80, 94, 91, 96, 90, 99, 80, 97)
  row(88, 96, 'YOG')
  fill('T', 80, 104, 90, 101, 89, 104, 80, 107)
  row(85, 103, 'GGTO')
  stamp(80, 110, [
    'NBBNNNNDD',
    'KTTOOOTTB',
    'NNNNNNNBBB',
    'NBBBNNNNBDD',
    'NBBNNNKNNNBDM',
    'NNNNKKNNNNNBBMSS',
    'NKKKKKKNNNNNBBBDDDD',
    'KTTTTTKKKNNNNNNNNNNNN',
    'KNNNNNKKKKKKKKKKKKKKKK',
  ])
  // Back leg
  fill(
    'N',
    55,
    56,
    72,
    61,
    65,
    74,
    59,
    84,
    48,
    102,
    44,
    113,
    47,
    121,
    30,
    121,
    30,
    116,
    36,
    108,
    41,
    91,
    47,
    81,
  )
  fill('B', 57, 69, 66, 70, 56, 84, 51, 84)
  fill('D', 50, 77, 62, 70, 54, 80, 46, 85)
  fill('K', 46, 82, 56, 84, 48, 85, 57, 87, 51, 91, 42, 88)
  fill('T', 43, 85, 56, 88, 54, 92, 42, 89)
  fill('G', 43, 85, 55, 88, 47, 88)
  row(47, 87, 'ZYOG')
  fill('D', 41, 90, 52, 92, 43, 104, 36, 111)
  fill('M', 40, 90, 43, 91, 38, 103, 35, 108)
  fill('B', 46, 92, 51, 93, 44, 103, 40, 105)
  fill('T', 39, 94, 50, 97, 48, 100, 38, 97)
  row(42, 96, 'YOG')
  fill('T', 35, 105, 45, 102, 43, 106, 34, 109)
  row(36, 106, 'GGO')
  stamp(30, 109, [
    '....MBNNNNBBB',
    '...MBDNNNNNNBB',
    '...DTTOOOOTTTT',
    '..MBBKKKNNNNNN',
    '..DBNNNNNNNNBB',
    '..BBNNKNNNNBBB',
    '.MBNNNNNNNBDDD',
    'SDBNNNNNBDDDMMM',
    'DNNNNBDMMMSSSSMM',
    'NNNBBBBBBBBBBBBB',
    'KTTTTTTTTTTTTTTTK',
    'KKKKKKKKKKKKKKKKK',
  ])
  // Navy coat, split tails and narrow waist
  fill(
    'N',
    57,
    27,
    75,
    23,
    86,
    32,
    82,
    46,
    78,
    52,
    80,
    61,
    85,
    79,
    72,
    71,
    67,
    85,
    59,
    81,
    40,
    88,
    50,
    71,
    56,
    55,
    54,
    43,
  )
  fill('B', 57, 29, 80, 29, 83, 39, 76, 51, 64, 53, 57, 42)
  fill('D', 65, 31, 81, 31, 83, 39, 76, 43, 70, 41)
  fill('M', 72, 33, 82, 34, 82, 38)
  fill('K', 59, 40, 69, 46, 78, 45, 69, 49)
  fill('B', 57, 60, 68, 62, 56, 76, 41, 87)
  fill('D', 56, 62, 61, 62, 52, 75, 41, 85)
  fill('M', 53, 66, 57, 64, 47, 77)
  fill('B', 66, 63, 72, 62, 65, 79, 56, 81)
  fill('G', 46, 84, 61, 78, 66, 71, 62, 79)
  row(58, 78, 'YYO')
  fill('R', 69, 57, 78, 57, 75, 68, 68, 85, 69, 76, 64, 82)
  fill('F', 72, 58, 75, 59, 72, 71, 67, 79)
  fill('A', 73, 59, 77, 61, 74, 71, 69, 82)
  // Cross belt and fastenings
  fill('K', 75, 30, 81, 32, 61, 56, 54, 54)
  fill('T', 76, 31, 79, 33, 59, 55, 56, 53)
  fill('O', 76, 31, 77, 32, 57, 54)
  stamp(68, 37, ['.YGG', 'YTTG', 'GTYO', '.OO'])
  fill('K', 54, 51, 78, 54, 79, 62, 54, 59)
  fill('T', 54, 52, 79, 55, 78, 59, 54, 56)
  fill('O', 53, 52, 76, 54, 75, 55)
  stamp(68, 54, ['YYGGGGG', 'YKKKKTG', 'GKTYYOG', 'GKKKKTO', 'OGGGGGO'])
  stamp(53, 54, [
    'KKKKKKKKKK',
    'KOOOOOOOTK',
    'KTTTTTTTTK',
    'KLTTGTTTLK',
    'KLLLYLLLLK',
    'KTTTTTTTLK',
    'KTTTTTTTLK',
    'KLLLLLLLKK',
    'KKKKKKKKK',
  ])
  // Forearm on shield side
  fill('N', 80, 33, 85, 34, 90, 47, 95, 55, 82, 58, 79, 46)
  fill('B', 81, 34, 84, 35, 87, 42, 81, 41)
  fill('T', 82, 42, 87, 43, 91, 51, 83, 55)
  fill('P', 83, 42, 87, 43, 89, 49, 86, 48)
  row(84, 43, 'UUE')
  row(81, 40, 'OTGG')
  fill('D', 74, 42, 80, 38, 78, 43)
  row(78, 39, 'SM')
  // Silver hair swept into a few directional locks
  stamp(61, 6, [
    '............I....W',
    '...........IW..WWI..I',
    '.......I.IIWWWWWWIIII',
    '...I..IIWWWWIIWWIISIIWI',
    '....IIIWWIIIIIWISSIIISII',
    '.IIIIISSSIIWIISSMISMMISSI',
    '...SSSSIIISSSISMMMSPOMSI',
    '...MMSSSMMMSISMMTMPUUPMM',
    'SSSMMDMMDMMSMPTTTPUEEUM',
    '...MDDMMMDDMTPUPTPPTTTU',
    '..DMMDDBDDDMUPTPUEPKKKK',
    '.DDDBDBBDDBMTPPTPEEWCNU',
    '...DBBDBNNBLLPTTPUEEUPUU',
    '..DDBBNBNBBGLLTTPPUEEUT',
    '....BNNNBBBYLTTTTPPUUUP',
    '...BNNNNNBBLLTTTTUPTTT',
    '.....NNNNNLLLTTTTTPUEU',
    '........NNLLLTTTTTTPUP',
    '.........NLLLLLLTTTTT',
  ])
  fill('R', 57, 22, 69, 23, 77, 27, 85, 26, 85, 32, 75, 37, 63, 32, 55, 29)
  fill('A', 55, 21, 67, 22, 78, 27, 86, 26, 83, 32, 73, 33, 65, 29)
  fill('F', 56, 22, 66, 22, 78, 27, 85, 26, 78, 30, 68, 27)
  fill('H', 60, 22, 68, 23, 74, 26)
  row(80, 30, 'FFH')
  row(74, 31, 'RRAAFF')
  row(74, 32, 'AARR')
  row(52, 28, 'AFFH')
  row(49, 30, 'FA')
  // Shoulder and exposed arm
  fill('T', 52, 32, 61, 38, 55, 49, 49, 57, 40, 66, 34, 63, 40, 50, 45, 46)
  fill('P', 46, 43, 53, 45, 47, 55, 42, 53, 39, 55)
  fill('U', 45, 45, 51, 45, 46, 51, 42, 52)
  fill('E', 46, 45, 48, 45, 43, 51)
  fill('N', 48, 38, 60, 41, 54, 48, 44, 44)
  fill('B', 47, 39, 54, 43, 50, 46, 45, 44)
  fill('T', 45, 43, 56, 46, 55, 48, 44, 45)
  stamp(44, 26, [
    '.........KKKKKKKK',
    '......KSSIWWWWWIIIK',
    '.....KSIWWIISSSSSSMK',
    '....KIWISSSMMMMMMMDMK',
    '...KWIISSMMDDBBBDDMMMK',
    '..KIISSSMMDMSSSSSMDDDK',
    '..KISSMMDMMSIIIIISMDNK',
    '.KISSMMDMSSSSMMMDDSMKK',
    '.KSMMDMSSMMDDDBBBBDDK',
    'KMMDDSSMDDDBBNNNNNDK',
    'KDDMSSDDDBBBBBNNNNK',
    'KMSIISMMDDDDDBBNNK',
    'KSMMDDDDSSMMDDBNK',
    'KDBBNNNNBBBDMMDK',
    'KNNDDMMMDDDDBBK',
    'KSSSSSSMMMMDDK',
    'KDDDBBBBBDMMK',
    '..KNNNNNBBBK',
  ])
  fill('D', 40, 51, 50, 55, 41, 68, 33, 65)
  fill('S', 40, 51, 48, 54, 41, 65, 34, 63)
  for (let j = 0; j < 3; j++) {
    let x = 40 - 2 * j,
      y = 51 + 4 * j
    fill('M', x, y, x + 9, y + 4, x + 8, y + 5, x - 1, y + 2)
    fill('I', x, y, x + 6, y + 3, x - 2, y + 3)
  }
  // Sword silhouette, cold cutting edge, hilt
  fill('N', 29, 71, 36, 76, 9, 112, 3, 118, 6, 107)
  fill('S', 29, 73, 35, 76, 8, 111, 4, 116)
  fill('W', 29, 73, 31, 75, 5, 114)
  fill('M', 32, 76, 35, 76, 8, 111)
  fill('C', 28, 76, 30, 76, 20, 91)
  fill('T', 29, 75, 39, 60, 43, 62, 33, 77)
  stamp(24, 69, [
    'GGY',
    'GOYYG',
    '..OGGGG',
    '....TOYYG',
    '......OYZZG',
    '........GYGO',
    '..........GGO',
    '............GO',
    '.............G',
    '.............T',
  ])
  stamp(31, 63, [
    '...KTTOTTTK',
    '..KTLLTTTTK',
    '.KTTTLKTLK',
    '.KTOOTTLKK',
    'KTTTOTTNK',
    'KTTTLLKK',
    'KLLLKNK',
    '.KKKK',
  ])
  row(34, 65, 'GOOT')
  row(32, 67, 'TOOT')
  row(34, 68, 'OTT')
  row(37, 65, 'LT')
  row(39, 64, 'T')
  row(42, 94, 'SSMM')
  row(82, 90, 'MDDD')
  row(81, 107, 'OO')
  // Hammered bronze round shield, turned away from viewer
  function oval(x, y, w, h, c) {
    for (let j = -h; j <= h; j++) {
      const span = Math.round(w * Math.sqrt(1 - (j / h) ** 2))
      box(c, x - span - Math.round(j * 0.14), y + j, span * 2 + 1)
    }
  }
  oval(95, 59, 15, 25, 'K')
  oval(95, 58, 15, 24, 'L')
  oval(97, 58, 14, 24, 'G')
  oval(98, 59, 14, 23, 'T')
  oval(98, 59, 13, 22, 'O')
  oval(98, 59, 12, 21, 'K')
  oval(98, 59, 11, 20, 'B')
  oval(97, 61, 10, 17, 'N')
  fill('D', 89, 54, 93, 45, 99, 41, 103, 43, 94, 48)
  fill('M', 88, 56, 92, 48, 98, 44, 94, 49)
  fill('T', 88, 66, 91, 69, 99, 76, 93, 74)
  for (const [x, y] of [
    [99, 37],
    [90, 42],
    [85, 54],
    [85, 65],
    [89, 76],
    [96, 80],
    [105, 72],
    [110, 59],
    [109, 47],
  ]) {
    row(x - 1, y, 'GY')
    row(x - 1, y + 1, 'OT')
  }
  fill('Y', 90, 44, 95, 36, 103, 34, 96, 38)
  row(96, 36, 'YZZZY')
  fill('G', 99, 42, 102, 53, 109, 59, 101, 65, 96, 76, 95, 65, 87, 59, 96, 52)
  fill('Y', 99, 42, 99, 59, 88, 59, 96, 52)
  oval(99, 59, 7, 11, 'K')
  oval(99, 59, 6, 10, 'O')
  oval(100, 59, 5, 9, 'G')
  oval(101, 60, 5, 8, 'T')
  oval(101, 58, 4, 6, 'O')
  oval(100, 56, 3, 4, 'Y')
  row(99, 54, 'ZZZ')
  row(99, 55, 'ZZ')
  row(98, 64, 'OGG')
  row(98, 55, 'WZZY')
  row(99, 59, 'GGGOT')
  row(99, 60, 'OOTTT')
  row(97, 65, 'GOT')
  row(100, 44, 'G')
  row(99, 45, 'YG')
  row(107, 60, 'OG')
  const canvas = document.createElement('canvas')
  canvas.width = canvas.height = 128
  const ctx = canvas.getContext('2d')
  for (let y = 0; y < 128; y++)
    for (let x = 0; x < 128; x++) {
      let ch = grid[y][x]
      if (
        ch === '.' &&
        [grid[y - 1]?.[x], grid[y + 1]?.[x], grid[y][x - 1], grid[y][x + 1]].some((p) => palette[p])
      )
        ch = 'K'
      if (palette[ch]) {
        ctx.fillStyle = '#' + palette[ch]
        ctx.fillRect(x, y, 1, 1)
      }
    }
  return canvas
}
