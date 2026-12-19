// Adapt the remaining Chibi portrait objects to the native HUD.
window.PixelHUD = {
  floating(c, str, x, y, z, color, width) {
    c.surface.floating(String(str).toUpperCase().normalize('NFC'), [x,y,z,width], rgba(color), c.globalAlpha)
  },
  draw(c, s, featured, names, zone) {
    c.save()
    c.setTransform(1,0,0,1,0,0)
    c.imageSmoothingEnabled = false
    c.surface.hud(JSON.stringify([s,featured,names,zone]).normalize('NFC'))
    for (let i=2;i>=0;i--) {
      const h=s.heroes[i], x=4+(2-i)*505
      if (h<0) continue
      c.globalAlpha=s.hp[i]?1:0.4
      const dye=window.pixelCast.dye(h)
      if (h===0 || h===1) c.drawImage(Chibi.portrait(h,dye,s.reduced?0:s.clock),x+14,540,80,80)
      else c.drawImage(Chibi.portrait(h,dye),x+6,544,96,96)
    }
    c.restore()
  }
}
