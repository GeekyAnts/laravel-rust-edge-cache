---
name: laravel-rust-edge-cache
description: Caches public Laravel for Rust pages at a CDN (Cloudflare, Laravel Cloud, Fastly, bunny.net, CloudFront, Varnish) with laravel-rust-edge-cache, tags them, and purges the tags when data changes. Use when making a page CDN-cacheable, tagging or purging pages, adding CacheTags to a model, loading per-visitor parts of a cached page, choosing or configuring a CDN driver, or debugging stale, uncached, or leaked cached pages.
---

# CDN Edge Caching with laravel-rust-edge-cache

The package lets a CDN keep public pages, tags each page by the data it shows, and purges those tags when the data changes (like `cacheTag` and `revalidateTag` in Next.js). Its README covers every driver's setup. Read the installed version's copy:

```sh
cat "$(.agents/skills/laravel-rust-edge-cache/scripts/package-path.sh)/README.md"
```

Rust code imports it as `edge_cache`. `purge_on_change` needs the crate's `models` feature in `Cargo.toml`.

## Decide What May Be Cached

A page belongs in an edge-cached group only when **every visitor gets the same HTML**: landing pages, blog posts, docs, product and listing pages. Keep these out:

- Anything behind login, or that differs per visitor, locale cookie, A/B cookie, or cart.
- Forms that rely on session flash, old input, or validation errors (`POST` routes are never cached anyway, but the page showing the form needs the session).
- Pages whose content changes every request and can't be purged by tag.

## Make Pages Cacheable

```rust
// src/routes/web.rs
use edge_cache::{EdgeCache, EdgeCacheRoutes};

route.edge_cache(EdgeCache::new()).group(|route| {
    route.get("/", pages::home);
    resource!(posts::{index, show});
});

route.edge_cache(EdgeCache::new().ttl(5.minutes())).group(|route| {
    route.get("/trending", trending::index);
});
```

- Routes in the group run **without** `StartSession`, `EncryptCookies`, or `PreventRequestForgery`. Inside them, `Auth<User>`, `Authenticated<User>`, `request.session()`, flash data, and validation errors are unavailable; don't use them.
- Successful `GET`/`HEAD` responses get `public, max-age=0, s-maxage=EDGE_CACHE_TTL, stale-while-revalidate=..`. Inertia visits get `private, no-cache`. Errors and responses that already set `Cache-Control` are left alone.
- Never add `edge_cache` grouping to a route that needs the visitor. A global guard turns any public response that sets a cookie into `private, no-store`, but treat a guard warning in the logs as a bug to fix.

## Tag Every Cached Page

Call `edge_cache::tag` (or `tags`) in the handler for every record or list the page shows, so a change to any of them can purge it:

```rust
pub async fn show(mut post: Post) -> laravel::Result<Page> {
    post.load(Post::user).await?;

    edge_cache::tag(post.cache_tag());      // post-42
    edge_cache::tag(post.user.cache_tag()); // user-7, the page shows the author

    Ok(inertia::render("Posts/Show", props! { post }))
}

pub async fn index() -> laravel::Result<Page> {
    edge_cache::tag(Post::list_tag());      // posts
    // ...
}
```

Give each cached model its tags next to the model (`src/models/post.rs`), and purge them on writes in `src/app.rs`:

```rust
impl edge_cache::CacheTags for Post {
    fn list_tag() -> String {
        "posts".to_owned()
    }

    fn cache_tag(&self) -> String {
        format!("post-{}", self.id)
    }
}

.with_events(|events, _| {
    edge_cache::purge_on_change::<Post>(events);
})
```

`purge_on_change` purges the list tag on create, and the list and record tags on update and delete. It follows model events, so bulk query writes (`update!` or `delete` on a query, `insert`, `upsert`) don't purge: call `edge_cache::purge([...]).await?` after them. `purge` queues the work with retries; `purge_now` purges before returning.

Tags are lowercased, and spaces and commas become `-`. Keep them short and stable (`post-42`, not titles), because some CDNs limit tags per page (CloudFront keeps 50) or purge one tag per request (bunny.net).

## Load Per-Visitor Parts After the Page

Cached HTML must never contain the visitor. With Inertia, share the visitor only when a session exists:

```rust
// src/http/middleware/handle_inertia_requests.rs
let user: Option<Option<User>> = match request.session().ok() {
    Some(_) => Some(request.user().await?),
    None => None,
};

Ok(props! {
    if let Some(user) = user {
        "auth.user" => user,
    }
})
```

Then fetch the visitor from a session route (for example `GET /me` returning `Json` with `cache-control: private, no-store`) in a React component that renders a fixed-size placeholder during SSR and fills in after hydration. Compute anything time-relative ("3 minutes ago") in the browser after hydration too, or the cached HTML goes stale. Use `useSyncExternalStore` with a `null` server snapshot so hydration matches the server.

Inertia apps must install the client helper once, before `createInertiaApp`, by copying `js/inertia.ts` from the package into `resources/js/lib/edge-cache.ts`:

```ts
import { edgeCacheSafeVisits } from './lib/edge-cache';

if (typeof window !== 'undefined') {
    edgeCacheSafeVisits();
}
```

It adds `?_inertia=1` to Inertia visits so CDNs that ignore `Vary: X-Inertia` (Cloudflare, Laravel Cloud) never answer a visit with a cached HTML page, and falls back to a full page load if one does. The server strips the marker before routing, so handlers and `page.url` never see it.

## Configure the CDN

```ini
EDGE_CACHE_DRIVER=log   # cloudflare, laravel-cloud, fastly, bunny, cloudfront, varnish, log, null
```

Each driver needs its credentials (for example `CLOUDFLARE_ZONE_ID` and `CLOUDFLARE_API_TOKEN`), and booting fails when they're missing. Use `log` locally and in CI. The CDN side needs setup too, such as a Cloudflare Cache Rule that makes HTML eligible for cache, or a CloudFront `CacheTagConfig`: follow the README's section for the driver. For any other CDN (Akamai, for example), implement `edge_cache::Purger` and register it with `singleton_as` in `with_services`.

## Production and Deploys

- **Purges need a queue worker.** Content purges are queued jobs. Production must run `queue:work` (or Laravel Cloud's managed queues, `QUEUE_CONNECTION=cloud`), or pages stay stale until `EDGE_CACHE_TTL`.
- **Releases purge themselves.** The web server of a new release purges everything as it starts and again after `EDGE_CACHE_RELEASE_SETTLE` (120s), once per release across instances. A release is `EDGE_CACHE_RELEASE` (set it to a commit SHA or image tag to purge on every deploy) or else a hash of the Vite build manifest. It needs a shared `CACHE_STORE` (`database` or `redis`) to purge once rather than once per instance.
- **Don't add `edge-cache:purge --all` to deploy commands** such as Laravel Cloud's: they run before the new release is live, so old instances refill the cache. Only purge from a pipeline after the rollout finishes, with `EDGE_CACHE_PURGE_ON_RELEASE=false`.
- **Check it** with `laravel edge-cache:status` (driver, release, whether both release purges ran) and `curl -sI` against the live site.

## Test It

```rust
#[laravel::test]
async fn publishing_purges_the_lists(app: Application) -> laravel::Result<()> {
    let cdn = edge_cache::testing::fake(&app);
    let user = User::factory().create().await?;

    app.post("/posts").acting_as(&user).form([("title", "Hello")]).await.assert_redirect();

    cdn.assert_purged(&["posts"]);

    Ok(())
}

#[laravel::test]
async fn the_front_page_is_cacheable(app: Application) {
    app.get("/")
        .await
        .assert_header_contains("cache-control", "s-maxage")
        .assert_header("cache-tag", "posts")
        .assert_header_missing("set-cookie");
}
```

Also assert that cached pages leave the visitor out (`.acting_as(&user)` then `.assert_inertia().missing("auth")`). Check a running app with `curl -sI http://127.0.0.1:8000/` and look for `cache-control`, the tag header, and no `set-cookie`.
