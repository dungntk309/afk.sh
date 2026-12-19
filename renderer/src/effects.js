// The shared battle script calls these with logical coordinates and CSS colors.
function effect(kind,ink,...args) {
  c.surface.effect(kind,rgba(ink),step,c.globalAlpha,c.globalCompositeOperation==='lighter',args)
}
function box(x,y,w,h,ink){effect('box',ink,x,y,w,h)}
function streak(x,y,u,v,w,ink){effect('streak',ink,x,y,u,v,w)}
function poly(ink,...points){effect('poly',ink,...points.flat())}
function ring(x,y,r,aspect,ink,weight=1){effect('ring',ink,x,y,r,aspect,weight)}
function flare(x,y,r,ink){effect('flare',ink,x,y,r)}
function cut(x,y,r,a,ink){effect('cut',ink,x,y,r,a)}
function spellArt(style,d,x,y,ink){effect('spell',ink,x,y,style,d)}
