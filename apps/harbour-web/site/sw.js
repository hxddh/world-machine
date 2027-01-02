// Keeps the page, so that it opens without a connection. build.sh writes in
// what it was built from: a new build is fetched whole, and takes over once
// the old one is closed, so that no page is ever half of each.
const BUILD = 'BUILD', KEPT = 'harbour-' + BUILD;
const ALL = ['./', 'game.js', 'wasm.js', 'licences.txt', 'manifest.webmanifest', 'icon-192.png', 'fonts/zh.woff2', 'fonts/en.woff2', 'fonts/ja.woff2'];

self.addEventListener('install', e => e.waitUntil((async () => {
  const kept = await caches.open(KEPT);
  await kept.addAll(ALL.map(name => new Request(name, { cache: 'reload' })));
})()));
self.addEventListener('activate', e => e.waitUntil((async () => {
  for (const name of await caches.keys()) if (name.startsWith('harbour-') && name !== KEPT) await caches.delete(name);
})()));
self.addEventListener('fetch', e => {
  const url = new URL(e.request.url);
  if (e.request.method !== 'GET' || url.origin !== location.origin) return;
  e.respondWith((async () => {
    const kept = await caches.open(KEPT), base = new URL('./', location).pathname;
    const home = url.pathname === base || url.pathname === base + 'index.html';
    const had = await kept.match(home ? './' : e.request, { ignoreSearch: true });
    if (had) return had;
    const got = await fetch(e.request);
    // The letters of moving pictures are only kept once they are wanted.
    if (got.ok && /\/fonts\//.test(url.pathname)) await kept.put(e.request, got.clone()).catch(() => {});
    return got;
  })());
});
