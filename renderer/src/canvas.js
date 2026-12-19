// Only the drawing operations used by the shared AFK art scripts are exposed.
// Surface owns pixels, blending, clipping, rasterization and image transforms.
const window = globalThis
const document = {createElement: () => new Canvas()}
const performance = {now: elapsedMs}
const palette = new Map()
function rgba(value) {
  if (palette.has(value)) return palette.get(value)
  const rgb=parseColor(value)
  if (palette.size > 8192) palette.clear()
  palette.set(value,rgb)
  return rgb
}
class Canvas {
  getContext() {
    if (!this.ctx) {
      this.surface = new Surface(this.width,this.height)
      this.ctx = new Pen(this)
    }
    return this.ctx
  }
}
class Pen {
  constructor(canvas) {
    this.canvas={width:canvas.width,height:canvas.height}
    this.surface=canvas.surface
    this.stack=[]
    this.globalAlpha=1
    this.fillStyle=this.strokeStyle='#000'
    this.lineWidth=1
    this.filter='none'
    this.globalCompositeOperation='source-over'
    this.imageSmoothingEnabled=false
  }
  save() {
    this.surface.save()
    this.stack.push([this.globalAlpha,this.fillStyle,this.strokeStyle,
      this.lineWidth,this.filter,this.globalCompositeOperation,this.imageSmoothingEnabled])
  }
  restore() {
    const state=this.stack.pop()
    if (!state) return
    this.surface.restore()
    ;[this.globalAlpha,this.fillStyle,this.strokeStyle,
      this.lineWidth,this.filter,this.globalCompositeOperation,this.imageSmoothingEnabled]=state
  }
  setTransform(...matrix){this.surface.matrix(...matrix)}
  getTransform(){return {a:this.surface.xx()}}
  translate(x,y){this.surface.translate(x,y)}
  scale(x,y){this.surface.scale(x,y)}
  rotate(angle){this.surface.rotate(angle)}
  createRadialGradient() {
    return {stops:[], addColorStop(i,col){this.stops.push(rgba(col))}}
  }
  fillRect(x,y,w,h) {
    if (this.fillStyle.stops) return this.surface.backdrop(...this.fillStyle.stops)
    this.surface.rect(x,y,w,h,rgba(this.fillStyle),this.globalAlpha,this.globalCompositeOperation==='lighter')
  }
  drawImage(src,...p) {
    if (p.length===2) p.push(src.width,src.height)
    if (p.length===4) p.unshift(0,0,src.width,src.height)
    this.surface.image(src.surface,p,this.globalAlpha,
      this.filter==='none'?1:parseInt(this.filter.slice(11))/100,this.imageSmoothingEnabled)
  }
  beginPath(){this.surface.begin()}
  moveTo(x,y){this.surface.point(x,y)}
  lineTo(x,y){this.surface.point(x,y)}
  closePath(){this.surface.close()}
  rect(...args){this.surface.outline(...args)}
  strokeRect(...p){this.rect(...p);this.stroke()}
  arc(x,y,r,start,end){this.surface.ellipse(x,y,r,r,start,end)}
  ellipse(x,y,w,h,rotation,start,end){this.surface.ellipse(x,y,w,h,start,end)}
  path(width,col){this.surface.finish(width,rgba(col),this.globalAlpha,this.globalCompositeOperation==='lighter')}
  clip(){this.path(-1,'#000')}
  fill(){this.path(0,this.fillStyle)}
  stroke(){this.path(this.lineWidth,this.strokeStyle)}
}
