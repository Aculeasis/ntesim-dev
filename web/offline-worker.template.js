const CACHE_NAME = 'ntesim-offline-__CACHE_VERSION__';
const OPTIONAL_ASSETS = __OPTIONAL_ASSETS__;
const ASSETS_TO_CACHE = __ASSET_MANIFEST__;
const optionalAsset = (url) =>
  OPTIONAL_ASSETS.some((path) => new URL(path, self.location.href).href === url);
self.addEventListener('install', (event) => {
  event.waitUntil(caches.open(CACHE_NAME).then((cache) => cache.addAll(ASSETS_TO_CACHE)));
});
self.addEventListener('message', (event) => {
  if (event.data?.type === 'ACTIVATE_UPDATE') event.waitUntil(self.skipWaiting());
  if (event.data?.type === 'CACHE_LANGUAGE' && optionalAsset(event.data.url)) {
    const url = event.data.url;
    event.waitUntil(
      caches
        .open(CACHE_NAME)
        .then(async (cache) => {
          if (!(await cache.match(url))) await cache.add(url);
        })
        .catch(() => {}),
    );
  }
});
async function activate() {
  const current = await caches.open(CACHE_NAME);
  for (const key of await caches.keys()) {
    if (!key.startsWith('ntesim-offline-') || key === CACHE_NAME) continue;
    // Reuse downloaded languages only when the hashed file is still identical.
    const previous = await caches.open(key);
    for (const path of OPTIONAL_ASSETS) {
      const saved = await previous.match(path);
      if (saved) await current.put(path, saved).catch(() => {});
    }
    await caches.delete(key);
  }
  await self.clients.claim();
}
self.addEventListener('activate', (event) => event.waitUntil(activate()));
self.addEventListener('fetch', (event) => {
  if (event.request.method !== 'GET' || new URL(event.request.url).origin !== self.location.origin)
    return;
  event.respondWith(
    caches.open(CACHE_NAME).then(async (cache) => {
      const saved = await cache.match(event.request);
      if (saved) return saved;
      const response = await fetch(event.request);
      if (response.ok && optionalAsset(event.request.url)) {
        await cache.put(event.request, response.clone()).catch(() => {});
      }
      return response;
    }),
  );
});
