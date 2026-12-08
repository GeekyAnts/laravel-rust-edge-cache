#!/usr/bin/env node
// A tiny caching proxy that plays the CDN in front of an example app, so you can watch pages get
// cached and purged without a CDN account. It keeps shared-cacheable pages by URL (ignoring
// `Vary`, like Cloudflare), indexes them by the `xkey` header, and drops tags on a `PURGE` request
// with an `xkey-purge` header: the protocol the package's `varnish` driver speaks.
//
//   ORIGIN=http://127.0.0.1:8000 PORT=8080 node server.mjs
//
// For demos only: it keeps everything in memory and buffers whole responses.

import http from 'node:http';

const port = Number(process.env.PORT ?? 8080);
const origin = new URL(process.env.ORIGIN ?? 'http://127.0.0.1:8000');

const hopByHop = new Set([
    'connection',
    'keep-alive',
    'proxy-authenticate',
    'proxy-authorization',
    'te',
    'trailer',
    'transfer-encoding',
    'upgrade',
    'host',
    'accept-encoding',
]);

/** @type {Map<string, { status: number, headers: Record<string, string | string[]>, body: Buffer, tags: string[], storedAt: number, expiresAt: number }>} */
const pages = new Map();

const server = http.createServer(async (request, response) => {
    try {
        if (request.method === 'PURGE') {
            return purge(request, response);
        }

        if (request.url === '/__cdn') {
            return inventory(response);
        }

        await serve(request, response);
    } catch (error) {
        log('ERROR', request.url, String(error));
        response.writeHead(502, { 'content-type': 'text/plain' }).end(`Origin unreachable: ${error}\n`);
    }
});

server.listen(port, () => {
    console.log(`Local CDN on http://127.0.0.1:${port}, in front of ${origin.origin}`);
    console.log(`See what it holds at http://127.0.0.1:${port}/__cdn`);
});

async function serve(request, response) {
    const cacheable = request.method === 'GET' || request.method === 'HEAD';
    const cached = cacheable ? pages.get(request.url) : undefined;

    if (cached && cached.expiresAt > Date.now()) {
        log('HIT', request.url, cached.tags.join(' '));
        return send(response, request.method, cached, 'HIT');
    }

    const upstream = await forward(request);
    const cacheControl = String(upstream.headers['cache-control'] ?? '');
    const ttl = Number(/(?:^|,)\s*s-maxage=(\d+)/i.exec(cacheControl)?.[1] ?? 0);
    const tags = String(upstream.headers.xkey ?? '')
        .split(/\s+/)
        .filter(Boolean);

    const storable =
        cacheable && upstream.status === 200 && /\bpublic\b/.test(cacheControl) && ttl > 0 && !upstream.headers['set-cookie'];

    if (!storable) {
        log('BYPASS', `${request.method} ${request.url}`);
        return send(response, request.method, { ...upstream, tags }, 'BYPASS');
    }

    const page = { ...upstream, tags, storedAt: Date.now(), expiresAt: Date.now() + ttl * 1000 };
    pages.set(request.url, page);

    log('MISS', request.url, tags.join(' '));
    send(response, request.method, page, 'MISS');
}

function purge(request, response) {
    const tags = String(request.headers['xkey-purge'] ?? '')
        .split(/\s+/)
        .filter(Boolean);

    let dropped = 0;

    for (const [url, page] of pages) {
        if (page.tags.some((tag) => tags.includes(tag))) {
            pages.delete(url);
            dropped++;
        }
    }

    log('PURGE', tags.join(' '), `dropped ${dropped} page${dropped === 1 ? '' : 's'}`);
    response.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify({ tags, dropped }) + '\n');
}

function inventory(response) {
    const now = Date.now();
    const listing = [...pages].map(([url, page]) => ({
        url,
        tags: page.tags,
        age: Math.round((now - page.storedAt) / 1000),
    }));

    response.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(listing, null, 2) + '\n');
}

function forward(request) {
    return new Promise((resolve, reject) => {
        const headers = Object.fromEntries(
            Object.entries(request.headers).filter(([name]) => !hopByHop.has(name.toLowerCase())),
        );

        const upstream = http.request(
            {
                host: origin.hostname,
                port: origin.port,
                method: request.method,
                path: request.url,
                headers: { ...headers, host: origin.host, 'x-forwarded-host': request.headers.host ?? '' },
            },
            (reply) => {
                const chunks = [];
                reply.on('data', (chunk) => chunks.push(chunk));
                reply.on('end', () =>
                    resolve({ status: reply.statusCode ?? 502, headers: reply.headers, body: Buffer.concat(chunks) }),
                );
                reply.on('error', reject);
            },
        );

        upstream.on('error', reject);
        request.pipe(upstream);
    });
}

function send(response, method, page, verdict) {
    const headers = Object.fromEntries(
        Object.entries(page.headers).filter(([name]) => !hopByHop.has(name) && name !== 'xkey' && name !== 'content-length'),
    );

    headers['x-cache'] = verdict;

    if (page.tags.length > 0) {
        headers['x-cache-tags'] = page.tags.join(' ');
    }

    if (verdict === 'HIT') {
        headers.age = String(Math.round((Date.now() - page.storedAt) / 1000));
    }

    headers['content-length'] = String(page.body.length);
    response.writeHead(page.status, headers);
    response.end(method === 'HEAD' ? undefined : page.body);
}

function log(verdict, ...details) {
    const colors = { HIT: 32, MISS: 33, BYPASS: 90, PURGE: 35, ERROR: 31 };
    const time = new Date().toLocaleTimeString('en-GB');

    console.log(`${time} \x1b[${colors[verdict] ?? 0}m${verdict.padEnd(6)}\x1b[0m ${details.filter(Boolean).join('  ')}`);
}
