/* Only public assets and the public offline shell. Never cache account or progress APIs. */
const SHELL = "lingo-offline-shell-v1",
  STATIC = "lingo-public-static-v1",
  AUDIO = "lingo-course-audio-v1";
self.addEventListener("install", (event) =>
  event.waitUntil(
    caches
      .open(SHELL)
      .then((cache) => cache.add("/offline"))
      .then(() => self.skipWaiting()),
  ),
);
self.addEventListener("activate", (event) => event.waitUntil(self.clients.claim()));
self.addEventListener("fetch", (event) => {
  const request = event.request,
    url = new URL(request.url);
  if (request.method !== "GET" || url.origin !== self.location.origin) return;
  if (request.mode === "navigate") {
    event.respondWith(
      fetch(request).catch(async () => {
        const saved = await caches.match("/offline");
        return (
          saved ??
          new Response("Offline. Open Duoslav online once to prepare your lessons.", { status: 503, headers: { "Content-Type": "text/plain;charset=utf-8" } })
        );
      }),
    );
    return;
  }
  if (url.pathname.startsWith("/_next/static/")) {
    event.respondWith(
      caches.open(STATIC).then(async (cache) => {
        const old = await cache.match(request);
        if (old) return old;
        const r = await fetch(request);
        if (r.ok) {
          await cache.put(request, r.clone());
          const keys = await cache.keys();
          if (keys.length > 300) await cache.delete(keys[0]);
        }
        return r;
      }),
    );
    return;
  }
  if (/^\/api\/v1\/audio\/[a-f0-9]{64}\.mp3$/.test(url.pathname)) {
    // Cached full files also satisfy Safari's range probes while offline.
    event.respondWith(
      caches.open(AUDIO).then(async (cache) => {
        const full = await cache.match(url.pathname);
        if (!full) return fetch(request);
        const range = request.headers.get("range");
        if (!range) return full;
        const bytes = await full.arrayBuffer(),
          match = /^bytes=(\d*)-(\d*)$/.exec(range);
        if (!match) return fetch(request);
        const size = bytes.byteLength;
        let start = match[1] ? Number(match[1]) : Math.max(0, size - Number(match[2]));
        let end = match[1] && match[2] ? Math.min(Number(match[2]), size - 1) : size - 1;
        if (start > end || start >= size) return new Response(null, { status: 416, headers: { "Content-Range": `bytes */${size}` } });
        return new Response(bytes.slice(start, end + 1), {
          status: 206,
          headers: {
            "Content-Type": "audio/mpeg",
            "Content-Range": `bytes ${start}-${end}/${size}`,
            "Content-Length": String(end - start + 1),
            "Accept-Ranges": "bytes",
          },
        });
      }),
    );
  }
});
