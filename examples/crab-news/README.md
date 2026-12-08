# Crab News example

A small Hacker News style site built with Laravel Rust, Inertia, and React. Anyone can read the front page and stories, which are server-rendered, SEO-ready, and cached at the edge. Logged-in users (username and password, nothing else) can submit stories.

It shows:

- **SSR and SEO:** titles, descriptions, canonical and `prev`/`next` links, Open Graph, and `DiscussionForumPosting` JSON-LD from `laravel::head`, with `noindex` on login, register, and submit.
- **Edge caching:** the front page (`posts`) and stories (`post-<id>`) are tagged and cached without a session, and `purge_on_change::<Post>` purges them when stories change.
- **Per-visitor parts of cached pages:** the header's login/logout menu comes from `GET /me` after hydration (`resources/js/components/UserMenu.tsx`), and relative times are recomputed in the browser (`TimeAgo.tsx`), so cached HTML never contains a visitor or goes stale.
- **Inertia behind CDNs:** `resources/js/lib/edge-cache.ts` is the package's client helper.

## Run it

```shell
laravel key:generate        # creates .env from .env.example with a fresh APP_KEY
npm install
laravel migrate --seed      # SQLite, 45 stories, and the user demo / password
laravel dev
```

Open http://127.0.0.1:8000. To watch the cache, run the [local CDN](../local-cdn) and start the app with `EDGE_CACHE_DRIVER=varnish VARNISH_URLS=http://127.0.0.1:8080 laravel dev`, then browse http://127.0.0.1:8080.

```shell
cargo test
```
