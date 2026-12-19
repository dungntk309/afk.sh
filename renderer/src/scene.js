// Fixed logical geometry of the terminal canvas, shared by battle and replay.
let step=5
const canvas=new Canvas()
canvas.width=304*step
canvas.height=126*step
const c=canvas.getContext('2d')
const names=[],centers=[],team=[],forms=[],accent=[]
const roster=heroesData.map(h=>h.name)
const colorsByHero=['#66eaff','#66ffae','#d399ff','#ffbcdf','#ff627e','#aa93ff','#70dbff','#a2f89e','#ffe79a','#ff9054']
const clamp=x=>Math.min(1,Math.max(0,x))
const ease=v=>{v=clamp(v);return v*v*(3-2*v)}
const mix=(a,b,p)=>a+(b-a)*p
const closeRange=h=>[0,4,6,8,9].includes(h)
initCast([],0)
install()
function frame(state) {
  if (state.portrait) {
    const {hero, pet, evolved, look, dye} = state.portrait
    const beat = Math.floor(state.clock / 400) % 2
    Chibi.equip([hero], [look])
    const tile = pet != null ? Chibi.petAt(pet, evolved, state.clock)
      : hero <= 1 ? Chibi.portrait(hero, dye, state.clock) : Chibi.hero(hero, 0, beat, dye)
    const panel = new Surface(320,320)
    panel.portrait(tile.surface)
    return panel
  }
  if (state.wardrobeLeft && !window.bramHD) {
    const atlas=new Canvas()
    atlas.width=atlas.height=1254
    atlas.getContext().surface.atlas()
    initBram(atlas)
  }
  return renderGame(state)
}
