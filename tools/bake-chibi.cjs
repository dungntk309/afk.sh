// Regenerate the ANSI portrait atlas directly from the battle sprites.
const fs = require('node:fs')
const path = require('node:path')
global.window = {}
global.document = {
  createElement() {
    const canvas = {}
    const pixels = []
    const ctx = {
      fillRect(x, y, w = 1, h = 1) {
        const hex = this.fillStyle
        if (!indices.has(hex)) indices.set(hex, palette.push(hex)-1)
        if (!pixels.length) pixels.push(...Array(canvas.width * canvas.height).fill(' '))
        for (let j = y; j < Math.min(canvas.height, y + h); j++)
          for (let i = x; i < Math.min(canvas.width, x + w); i++)
            pixels[j * canvas.width + i] = String.fromCharCode(65 + indices.get(hex))
      },
    }
    return Object.assign(canvas, { pixels, getContext: () => ctx })
  },
}
const palette = [], tiles = {}, indices = new Map()
require('../mobile/src/chibi.js')
const heroes = require('../afk_sh/data/heroes.json')
const { skins } = require('../afk_sh/data/cosmetics.json')
const { hero, pet } = window.Chibi
for (let beat = 0; beat < 2; beat++) {
  heroes.forEach(({name}, id) => {
    for (const skin of [null, ...skins.filter(s => s.hero === name).map(s => s.id)])
      tiles[`h${id}:${skin ?? ''}:${beat}`] = hero(id, 0, beat, null, skin).pixels.join('')
  })
  for (let id = 0; id < 9; id++)
    for (let n = 0; n < 2; n++)
      tiles[`p${id}:${n}:${beat}`] = pet(id, !!n, beat).pixels.join('')
}
for (let step = 0; step < 8; step++)
  heroes.forEach(({name}, id) => {
    for (const skin of [null, ...skins.filter(s => s.hero === name).map(s => s.id)])
      tiles[`r${id}:${skin ?? ''}:${step}`] = window.Chibi.runner(id, step, null, skin).pixels.join('')
  })
for (let route = 0; route < 3; route++)
  tiles['trail' + route] = window.Chibi.landscape(route).pixels.join('')
// Bake the shared Bram renderer for terminals without inline graphics.
// Store the original skin pixels directly, shared by all loadouts.
require('../afk_sh/bram-data.js')
require('../afk_sh/bram.js')
require('../afk_sh/iris-data.js')
require('../afk_sh/iris.js')
require('../afk_sh/sora-data.js')
require('../afk_sh/elin-data.js')
require('../afk_sh/casters.js')
const sequences = {}, lines = new Map()
function pack(pixels, width) {
  const ids = []
  for (let i = 0; i < pixels.length; i += width) {
    const line = pixels.slice(i, i + width).join('').replace(/(.)\1{2,}/g, (run,ch) => run.length+ch)
    if (!lines.has(line)) lines.set(line, lines.size)
    ids.push(lines.get(line))
  }
  return ids
}
function layerTile(name, frame, skin, art) {
  const {pixels, width} = art.cell(name, frame, {skin})
  const tile = width === 32 ? pixels : Array.from({length:1024}, (_, i) =>
    pixels[(2*(i>>5)+1)*64+2*(i%32)+1])
  return pack(tile,32)
}
for (const [prefix,art,data,skins] of [
  ['',window.Bram,window.BramData,[null,0,1]], ['I',window.Iris,window.IrisData,[null,2,3]],
  ['S',window.Sora,window.SoraData,[null,4,5]], ['E',window.Elin,window.ElinData,[null,6,7]]
]) for (const skin of skins) {
  for (const name of ['face','trail']) {
    const memo = new Map()
    sequences[name+prefix+(skin??'')] = data.clips[name].map((id,f) => {
      if (!memo.has(id)) memo.set(id,layerTile(name,f,skin,art))
      return memo.get(id)
    })
  }
}
for(let r=0;r<3;r++)sequences['road'+r]=window.BramData.clips['road'+r].map((_,f)=>
  pack(window.Bram.cell('road'+r,f).pixels,128))
const bram = {sequences, lines:[...lines.keys()]}
fs.writeFileSync(path.join(__dirname, '../afk_sh/data/chibi.json'), JSON.stringify({palette, tiles, bram}) + '\n')
