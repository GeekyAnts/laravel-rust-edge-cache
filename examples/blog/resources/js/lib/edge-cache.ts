import { http, router } from '@inertiajs/core';
import type { HttpRequestHeaders } from '@inertiajs/core';

/** Matches `edge_cache::VISIT_MARKER` on the server, which strips it before routing. */
export const VISIT_MARKER = '_inertia';

/**
 * Keeps Inertia's client-side visits working behind CDNs that ignore `Vary: X-Inertia`, such as
 * Cloudflare and Laravel Cloud:
 *
 * - Every visit carries a `?_inertia=1` marker, so it never shares a cache entry with the full
 *   page at the same URL.
 * - If a CDN still answers a visit with a cached full page, load that page normally instead of
 *   showing Inertia's error dialog.
 *
 * Call it once in the browser, before `createInertiaApp`. Returns a function that undoes it.
 */
export function edgeCacheSafeVisits(): () => void {
    let lastVisit: string | undefined;

    const stopMarking = http.onRequest((config) => {
        if (config.method !== 'get' || !isInertiaVisit(config.headers)) {
            return config;
        }

        const url = new URL(config.url, window.location.href);
        url.searchParams.set(VISIT_MARKER, '1');

        return { ...config, url: url.toString() };
    });

    const stopTracking = router.on('start', (event) => {
        lastVisit = event.detail.visit.url.href;
    });

    const stopFallingBack = router.on('httpException', (event) => {
        if (event.detail.response.status !== 200 || !lastVisit) {
            return;
        }

        event.preventDefault();
        window.location.href = lastVisit;
    });

    return () => {
        stopMarking();
        stopTracking();
        stopFallingBack();
    };
}

function isInertiaVisit(headers: HttpRequestHeaders | undefined) {
    return Object.entries(headers ?? {}).some(([name, value]) => name.toLowerCase() === 'x-inertia' && Boolean(value));
}
