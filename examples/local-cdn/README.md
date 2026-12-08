# Local CDN

A dependency-free caching proxy for trying the examples without a CDN account. It sits in front of an app, keeps the pages a CDN would keep, and drops them when the app purges their tags.

```shell
node server.mjs                                       # http://127.0.0.1:8080, in front of http://127.0.0.1:8000
ORIGIN=http://127.0.0.1:8000 PORT=8080 node server.mjs
```

Point the app's `varnish` driver at it:

```ini
EDGE_CACHE_DRIVER=varnish
VARNISH_URLS=http://127.0.0.1:8080
```

What it does:

- Keeps `GET` and `HEAD` responses that are `public` with an `s-maxage` and set no cookie, keyed by URL. Like Cloudflare, it ignores `Vary`, so it shows why Inertia apps need the package's client helper.
- Reads each page's tags from the `xkey` header, which the `varnish` driver writes.
- Drops every page carrying a tag when it receives `PURGE` with an `xkey-purge: <tags>` header, which the `varnish` driver sends.
- Adds `x-cache: HIT | MISS | BYPASS` and `x-cache-tags` to responses, logs each one, and lists what it holds at http://127.0.0.1:8080/__cdn.

It keeps everything in memory and buffers whole responses, so use it for demos only. In production, use a real CDN driver.
