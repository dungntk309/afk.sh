const version="69571f2da359a03d594fff424ac068a8a5cc6e35501dd580373cc116956160d2",files=["arena-art.js", "bridge.py", "cast-bram.png", "cast-dawn.png", "cast-dusk.png", "cast-iris.png", "cast-lords.png", "cast-myth.png", "cast-night.png", "cast-sora.png", "cast-wild.png", "cast.js", "engine.zip", "game.js", "icon192.png", "icon512.png", "index.html", "manifest.webmanifest", "pyodide-lock.json", "pyodide.asm.js", "pyodide.asm.wasm", "pyodide.js", "python_stdlib.zip", "sprites.js", "style.css", "worker.js"];
const prefix = 'afk-mobile-' + self.registration.scope + '-'
const cacheName = prefix + version
self.oninstall = (event) =>
  event.waitUntil(
    caches
      .open(cacheName)
      .then((cache) => cache.addAll(files.map((f) => new Request(f, { cache: 'reload' })))),
  )
self.onactivate = (event) =>
  event.waitUntil(
    (async () => {
      for (const key of await caches.keys())
        if (key.startsWith(prefix) && key !== cacheName) await caches.delete(key)
      await clients.claim()
    })(),
  )
self.onfetch = (event) => {
  const url = new URL(event.request.url)
  if (event.request.method !== 'GET' || !url.href.startsWith(self.registration.scope)) return
  const path = url.pathname.slice(new URL(self.registration.scope).pathname.length) || 'index.html'
  if (files.includes(path))
    event.respondWith(
      caches
        .open(cacheName)
        .then(async (cache) => (await cache.match(path)) || fetch(event.request)),
    )
}
