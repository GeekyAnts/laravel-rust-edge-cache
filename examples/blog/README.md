# Blog example

A blog with 3,000 posts whose public pages are cached at the edge, and a small admin to edit them. It answers one question: **when I fix one post on a live site, what gets purged?** Only that post's page. Change its title or excerpt, which the index shows, and the index pages are purged too. Every other page stays cached.

## Run it

You need Rust 1.99+, Node.js, and the [Laravel CLI](https://laravel.com/rust/docs/installation#installing-the-laravel-cli).

```shell
laravel key:generate        # creates .env from .env.example with a fresh APP_KEY
npm install
laravel migrate --seed      # SQLite, 3,000 posts, 5 drafts, and an admin user
laravel dev
```

Open http://127.0.0.1:8000 for the blog and http://127.0.0.1:8000/admin/posts for the admin (`admin` / `password`). With the default `log` driver, the queue worker's output shows each purge.

## Watch purges empty a real cache

Run the [local CDN](../local-cdn) in another terminal, and start the blog with the `varnish` driver pointed at it:

```shell
node ../local-cdn/server.mjs
EDGE_CACHE_DRIVER=varnish VARNISH_URLS=http://127.0.0.1:8080 laravel dev
```

1. Browse the blog through the CDN at http://127.0.0.1:8080. The CDN logs a `MISS` for each page, then a `HIT`. http://127.0.0.1:8080/__cdn lists what it holds and each page's tags.
2. Edit a post's body in the admin and save. The CDN logs `PURGE post-<id>  dropped 1 page`. That post's next request is a `MISS` showing your edit; the index and every other post are still a `HIT`.
3. Change the title and save. The CDN logs `PURGE post-<id> posts`, dropping the post and the index pages you've visited.

## Where to look

- `src/routes/web.rs`: the public pages sit in `route.edge_cache(EdgeCache::new())`; login and admin pages keep the session.
- `src/http/handlers/posts.rs`: the index tags itself `posts`, and a post tags itself `post-<id>`. Dates are absolute, so a page cached for a day never shows a stale "3 minutes ago".
- `src/models/post.rs`: `CacheTags` for `Post`.
- `src/listeners/mod.rs`: purges the edited post always, and the index only when the title, excerpt, or publish date changed. For the simpler purge-everything-related-on-every-write behavior, use `edge_cache::purge_on_change::<Post>(events)` instead.
- `tests/admin.rs`: tests that a body edit purges only the post, a title edit purges the index too, and an unchanged save purges nothing.

```shell
cargo test
```
