// Sample the common 10π second period of the three procedural monster sheets.
// Store deduplicated frames and a lookup table so WASM decodes only visible tiles.
const fs = require('node:fs'), zlib = require('node:zlib')
process.chdir(require('node:path').join(__dirname, '..'))
global.window = {}
global.document = {createElement: () => {
  const canvas = {}
  canvas.getContext = () => ({
    createImageData(w,h) {return {data: Buffer.alloc(w*h*4)}},
    putImageData({data}) {
      if (canvas.width !== 192) return
      canvas.bytes = Buffer.alloc(192*144*4)
      for (let y=0;y<144;y++) data.copy(canvas.bytes,y*768,y*3072,y*3072+768)
    }
  })
  return canvas
}}
require('../afk_sh/sprites.js')
const sheet=window.drawFieldCast()
const frames=[], seen=new Map(), lookup=Buffer.alloc(3*4*512*4)
let offset=lookup.length
for(let k=0;k<3;k++) for(let pose=0;pose<4;pose++) for(let i=0;i<512;i++){
  const [canvas]=sheet.animate(k+1,pose,i*10000*Math.PI/512)
  const key=require('node:crypto').createHash('sha256').update(canvas.bytes).digest('hex')
  if(!seen.has(key)){
    seen.set(key,offset)
    const bytes=zlib.deflateSync(canvas.bytes)
    frames.push(bytes)
    offset+=bytes.length
  }
  lookup.writeUInt32LE(seen.get(key),((k*4+pose)*512+i)*4)
}
const out=Buffer.concat([lookup,...frames])
const path='renderer/src/classic.bin'
if(process.argv.includes('--check')){if(!fs.readFileSync(path).equals(out))throw Error('Run node tools/export_classic.cjs')}
else fs.writeFileSync(path,out)
