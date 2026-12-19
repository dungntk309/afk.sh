// Canvas transport for the Rust compositor. Copy each view before WASM grows its memory.
const renderReady = (async () => {
  const response = await fetch('afk_render.wasm')
  if (!response.ok) throw Error('afk-render: ' + response.status)
  return (await WebAssembly.instantiate(await response.arrayBuffer())).instance.exports
})()
let painter
const utf8 = new TextEncoder()
function paintLayer(layer, data, target) {
  const bytes = utf8.encode(JSON.stringify(data))
  const ptr = painter.input(bytes.length)
  new Uint8Array(painter.memory.buffer, ptr, bytes.length).set(bytes)
  const pixels = painter.paint(layer)
  if (!pixels) throw Error('Invalid drawing request')
  const { width, height } = target.canvas
  const rgba = new Uint8ClampedArray(painter.memory.buffer, pixels, width * height * 4)
  target.putImageData(new ImageData(rgba, width, height), 0, 0)
}
const BattleWorld = (() => {
  const field = Object.assign(document.createElement('canvas'), {width:480, height:200})
  const ctx = field.getContext('2d')
  return {
    themes: ['Moonlit Forest','Ancient Ruins','Crimson Volcano','Frozen Abyss',
      'Enchanted Sakura Valley','Desert Kingdom','Storm Fortress','Poison Swamp',
      'Celestial Sanctuary','Eclipse Realm'].map(name => ({name})),
    draw(c,zone,now,low,events,time,pos,party,transition=true) {
      paintLayer(0,[zone,now,low,events.slice(-5),time,pos,party,transition],ctx)
      c.drawImage(field,0,0,c.canvas.width,c.canvas.height)
    },
    preview(zone,t=0) {
      paintLayer(1,[zone,t],ctx)
      return field
    },
  }
})()
function paintHud(c,s,featured,names,zone,labels) {
  paintLayer(2,[s,featured,names,zone,labels],c)
  c.save()
  c.imageSmoothingEnabled = false
  s.heroes.forEach((h,i) => {
    if (h < 0) return
    const x = 4 + (2-i)*505
    c.globalAlpha = s.hp[i] ? 1 : 0.4
    const portrait = Chibi.portrait(h,pixelCast.dye(h),h <= 3 && !s.reduced ? s.clock : 0)
    if (h <= 3) c.drawImage(portrait,x+14,540,80,80)
    else c.drawImage(portrait,x+6,544,96,96)
  })
  c.restore()
}
const decoder = new TextDecoder()
function renderMenu(data, op = "menu") {
  const bytes = utf8.encode(JSON.stringify(data))
  const ptr = painter.input(bytes.length)
  new Uint8Array(painter.memory.buffer,ptr,bytes.length).set(bytes)
  const size = painter[op]()
  return decoder.decode(new Uint8Array(painter.memory.buffer,painter.output(),size))
}

// Rust retains its sprite cache. Copy the current raster before the next call.
const sceneCanvas = document.createElement('canvas')
function sprite(op, args) {
  const bytes = utf8.encode(JSON.stringify([op, args]))
  const ptr = painter.input(bytes.length)
  new Uint8Array(painter.memory.buffer,ptr,bytes.length).set(bytes)
  const size = painter.sprite()
  if (!size) return
  const w = size >>> 16, h = size & 65535
  const image = op === 'scene' ? sceneCanvas : document.createElement('canvas')
  if (image.width !== w || image.height !== h) {
    image.width = w
    image.height = h
  }
  const rgba = new Uint8ClampedArray(painter.memory.buffer,painter.pixels(),w*h*4)
  image.getContext('2d').putImageData(new ImageData(rgba,w,h),0,0)
  return image
}
const outfits = new Map()
const pixelCast = {
  ramp: n => n >= 232 ? Array(3).fill(8+(n-232)*10) :
    [36,6,1].map(d=>[0,95,135,175,215,255][Math.floor((n-16)/d)%6]),
  dress(h,palette) {outfits.set(h,palette?.map(pixelCast.ramp))},
  dye: h => outfits.get(h),
}
const Chibi = {
  equip: (...args) => sprite('equip',args),
  hero: (...args) => sprite('hero',args),
  portrait: (...args) => sprite('portrait',args),
  pet: (...args) => sprite('pet',args),
  beast: (...args) => sprite('beast',args),
  expedition: (ctx,...args) => ctx.drawImage(sprite('expedition',args),0,0),
  plan: data => JSON.parse(renderMenu(data,'plan')),
}
