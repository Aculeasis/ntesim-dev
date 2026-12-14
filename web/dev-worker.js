// A release previously served on this address can still intercept the dev page.
// Take over without a fetch handler and let the next navigation reach Vite.
self.addEventListener('install', (event) => {
  event.waitUntil(self.skipWaiting());
});
self.addEventListener('activate', (event) => {
  event.waitUntil(retire());
});

async function retire() {
  await self.registration.unregister();
  for (const name of await caches.keys()) {
    if (!name.startsWith('ntesim-offline-')) continue;
    const cache = await caches.open(name);
    const scope = self.registration.scope;
    if (!(await cache.match(scope))) continue;
    // Identical builds under two paths share a content hash and a cache.
    const requests = await cache.keys();
    if (requests.some(({ url }) => url !== scope && url.endsWith('/'))) continue;
    await caches.delete(name);
  }
}
