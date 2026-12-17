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
