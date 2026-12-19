// Export the fixed five-bit alphabet and icons used by both renderers.
const fs = require('node:fs')
const path = require('node:path')
const vm = require('node:vm')
const source = fs.readFileSync(path.join(__dirname,'../afk_sh/pixel-hud.js'),'utf8')
const ctx = {window:{}}
vm.runInNewContext(source.replace('return { draw, floating }','return { glyph, font, icons, colors }'),ctx)
const {glyph,font,icons,colors} = ctx.window.PixelHUD
const alphabet = new Set(Object.keys(font))
for(let i=192;i<=0x1ef9;i++){
  const ch=String.fromCharCode(i)
  if(ch===ch.toUpperCase() && /^[AEIOUY][\u0300-\u036f]+$/u.test(ch.normalize('NFD'))) alphabet.add(ch)
}
const table={glyphs:Object.fromEntries([...alphabet].map(ch=>[ch,glyph(ch)])),icons,colors}
const data=JSON.stringify(table)+'\n'
const dest=path.join(__dirname,'../renderer/src/hud.json')
if(process.argv.includes('--check')){
  if(fs.readFileSync(dest,'utf8')!==data) throw Error('Run node tools/export_hud.cjs')
}else fs.writeFileSync(dest,data)

