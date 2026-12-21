// Opens the offline cashier screen when the server can't be reached. Everything else goes to the server as usual.
const CACHE = 'pos-buah';
const OFFLINE_SCREEN = '/offline-sales/create';
const BUILD = '/build/';
const ASSETS = '/build/assets/';
const PAGE_TIMEOUT_MS = 10_000;

self.addEventListener('install', (event) => {
    event.waitUntil(refreshCopies().then(() => self.skipWaiting()));
});

self.addEventListener('activate', (event) => {
    event.waitUntil(self.clients.claim());
});

self.addEventListener('fetch', (event) => {
    if (event.request.mode === 'navigate') {
        event.respondWith(openPage(event));
    } else if (new URL(event.request.url).pathname.startsWith(ASSETS)) {
        event.respondWith(openAsset(event.request));
    }
});

async function openPage(event) {
    try {
        const response = await fetch(event.request, { signal: AbortSignal.timeout(PAGE_TIMEOUT_MS) });
        event.waitUntil(refreshCopies());

        return response;
    } catch {
        return (await caches.match(OFFLINE_SCREEN, { ignoreVary: true })) ?? Response.error();
    }
}

async function openAsset(request) {
    return (await caches.match(request, { ignoreVary: true })) ?? fetch(request);
}

/** Keeps the offline screen with the files of the same build, then drops the files of older builds. */
async function refreshCopies() {
    // Without cookies the screen holds nobody's data, whoever is logged in now.
    const screen = await fetchFresh(OFFLINE_SCREEN, { credentials: 'omit' });
    const manifest = await (await fetchFresh(`${BUILD}manifest.json`)).json();
    const files = new Set(
        Object.values(manifest).flatMap(({ file, css = [], assets = [] }) =>
            [file, ...css, ...assets].map((path) => BUILD + path),
        ),
    );

    const cache = await caches.open(CACHE);
    const kept = (await cache.keys()).map((request) => new URL(request.url).pathname);

    await cache.addAll([...files].filter((path) => !kept.includes(path)));
    await cache.put(OFFLINE_SCREEN, screen);
    await Promise.all(
        kept.filter((path) => path.startsWith(BUILD) && !files.has(path)).map((path) => cache.delete(path)),
    );
}

async function fetchFresh(url, options) {
    const response = await fetch(url, { cache: 'no-cache', ...options });
    if (!response.ok) {
        throw new Error(`${url} answered ${response.status}`);
    }

    return response;
}
