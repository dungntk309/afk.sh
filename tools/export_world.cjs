// Bake the six static scenery layers per zone. Only integer rectangle
// commands and the initial positions of animated objects enter the binary.
const fs = require('node:fs')
const path = require('node:path')
const vm = require('node:vm')
const zlib = require('node:zlib')
const root = path.join(__dirname, '..')
const source = fs.readFileSync(path.join(root,'mobile/src/world.js'),'utf8')
const ctx = {window:{},document:{createElement:()=>({
  getContext(){
    return {
      globalAlpha:1,
      commands:[],
      fillRect(x,y,w,h) {
        const b=Buffer.alloc(16)
        ;[x,y,w,h].forEach((v,i)=>b.writeInt16LE(v,i*2))
        b.writeUInt32LE(parseInt(this.fillStyle.slice(1),16),8)
        b.writeFloatLE(this.globalAlpha,12)
        this.commands.push(b)
      }
    }
  }
})}}
vm.runInNewContext(source.replace('    themes,','    build, themes,'),ctx)
const {themes,build}=ctx.window.BattleWorld
const zones=themes.map(({p,weather},id)=>{
  const {sky,clouds,ridge,city,woods,flooring,...items}=build(id)
  const parts=[sky,clouds,ridge,city,woods,flooring].map(layer=>Buffer.concat(layer.commands))
  const header=Buffer.from(JSON.stringify({...items,weather,p:p.map(c=>parseInt(c.slice(1),16)),sizes:parts.map(p=>p.length)})+'\n')
  return Buffer.concat([header,...parts])
})
const file=path.join(root,'renderer/src/world.bin')
const data=Buffer.concat(zones.map(zone=>{
  const bytes=zlib.deflateSync(zone,{level:9})
  const size=Buffer.alloc(4)
  size.writeUInt32LE(bytes.length)
  return Buffer.concat([size,bytes])
}))
if(process.argv.includes('--check')){
  let bytes=fs.readFileSync(file)
  for(const zone of zones){
    const end=4+bytes.readUInt32LE()
    if(!zone.equals(zlib.inflateSync(bytes.subarray(4,end)))) throw Error('Run node tools/export_world.cjs')
    bytes=bytes.subarray(end)
  }
  if(bytes.length)throw Error('Trailing data')
}else fs.writeFileSync(file,data)

