<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/GeekyAnts/laravel-rust-edge-cache/main/art/logo-wordmark-dark.svg">
    <img alt="laravel-rust-edge-cache" src="https://raw.githubusercontent.com/GeekyAnts/laravel-rust-edge-cache/main/art/logo-wordmark-light.svg" width="480">
  </picture>
</p>

# laravel-rust-edge-cache

[![crates.io](https://img.shields.io/crates/v/laravel-rust-edge-cache.svg)](https://crates.io/crates/laravel-rust-edge-cache)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-edge-cache)](https://docs.rs/laravel-rust-edge-cache)
[![CI](https://github.com/GeekyAnts/laravel-rust-edge-cache/actions/workflows/ci.yml/badge.svg)](https://github.com/GeekyAnts/laravel-rust-edge-cache/actions/workflows/ci.yml)
[![MIT license](https://img.shields.io/crates/l/laravel-rust-edge-cache.svg)](LICENSE)

CDN edge caching for [Laravel Rust](https://laravel.com/rust/docs): let a CDN keep your public pages, tag them by the data they show, and purge those tags when the data changes. It's the same idea as `cacheTag` and `revalidateTag` in Next.js, for any CDN in front of your app.

Built and maintained by [GeekyAnts](https://geekyants.com). Requires Laravel Rust 0.3 and Rust 1.99 or later.

| CDN | Driver | Tag header | Purge |
| --- | --- | --- | --- |
| Cloudflare | `cloudflare` | `Cache-Tag` | Purge by tag (all plans since April 2025) |
| Laravel Cloud | `laravel-cloud` | `Cache-Tag` | Cloud API, by tag on a dedicated edge network |
| Fastly | `fastly` | `Surrogate-Key` | Batch surrogate-key purge, optional soft purge |
| bunny.net | `bunny` | `CDN-Tag` | Purge by tag, one tag per request |
| Amazon CloudFront | `cloudfront` (Cargo feature) | `Cache-Tag` | Tag invalidation (`#tag` paths) |
| Varnish / self-hosted | `varnish` | `xkey` | `PURGE` with `xkey-purge` |
| Akamai, anything else | your own `Purger` | `EDGE_CACHE_TAG_HEADER` | Your code |
| Local development | `log` / `null` | `Cache-Tag` | Logged / ignored |

## How it works

<p align="center">
  <img alt="A browser asks the CDN for a page; on a miss the Laravel Rust app renders it without a session and tags it, and the CDN keeps it. Saving a post queues a purge job, and a worker purges the post's tags through the CDN's API, so the next visit gets a fresh page. A new release purges everything when its web server starts." src="https://raw.githubusercontent.com/GeekyAnts/laravel-rust-edge-cache/main/art/architecture.svg" width="100%">
</p>

1. **Public pages run without a session.** Routes in an `edge_cache` group skip the session, cookies, and CSRF middleware, and answer with `Cache-Control: public, max-age=0, s-maxage=…`. No response a CDN keeps can carry one visitor's data to another. Browsers always revalidate (`max-age=0`), because you can purge a CDN but not a browser.
2. **Handlers tag what they render.** `edge_cache::tag("posts")` on the list, `edge_cache::tag(post.cache_tag())` on a post's page. The middleware writes the tags in the header your CDN reads.
3. **Writes purge tags.** `purge_on_change::<Post>()` purges `posts` when a post is created, and `posts` plus `post-42` when post 42 is updated or deleted. Purges run on your queue with retries, so a slow CDN API never slows a request.
4. **New releases purge everything.** When the web server of a new release starts serving, it purges the CDN once, and again after a short settle window, so no cached page points at assets the deploy replaced. Nothing to wire into your deploy script.
5. **Per-visitor bits load after the page.** The login button, a cart count, anything personal: fetch it from a normal (session) route once the cached page is in the browser.
6. **Safety nets.** A global middleware downgrades any `public` response that sets a cookie to `private, no-store`. Booting fails if the chosen CDN driver is missing its credentials.

## Examples

| Example | What it shows |
| --- | --- |
| [`examples/blog`](examples/blog) | 3,000 posts and an admin editor. Editing a post's body purges only that post's page; changing its title also purges the index. Every other page stays cached. |
| [`examples/crab-news`](examples/crab-news) | A Hacker News style app: SSR and SEO, username login, a per-visitor header loaded after hydration, and purges on every new story. |
| [`examples/local-cdn`](examples/local-cdn) | A tiny caching proxy that plays the CDN on your machine, so you can watch `HIT`, `MISS`, and `PURGE` without a CDN account. It speaks the `varnish` driver's protocol. |

Watch an edit purge a live cache in four commands:

```shell
node examples/local-cdn/server.mjs                     # terminal 1: the CDN, on :8080

cd examples/blog                                       # terminal 2: the blog, on :8000
laravel key:generate && npm install && laravel migrate --seed
EDGE_CACHE_DRIVER=varnish VARNISH_URLS=http://127.0.0.1:8080 laravel dev
```

Browse the blog through the CDN at http://127.0.0.1:8080, then edit a post at http://127.0.0.1:8000/admin/posts (`admin` / `password`). The CDN's log shows `PURGE post-<id>  dropped 1 page`, the post's next request is a `MISS` with your edit, and every other page is still a `HIT`.

## Installing

Add the crate:

```sh
cargo add laravel-rust-edge-cache --features models
```

```toml
# Cargo.toml
[dependencies]
laravel-rust-edge-cache = { version = "0.1", features = ["models"] }
```

Your code imports it as `edge_cache`. Features:

| Feature | Adds |
| --- | --- |
| `models` | `purge_on_change::<Model>()`, which purges a model's pages on writes. Uses your app's database driver. |
| `cloudfront` | The CloudFront driver and the AWS SDK it signs requests with. |

Register the provider, and purge a model's pages when it changes:

```rust
// src/app.rs
use edge_cache::EdgeCacheServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(EdgeCacheServiceProvider);
    })
    .with_events(|events, _| {
        edge_cache::purge_on_change::<Post>(events);
    })
```

Put your public pages in an edge-cached group:

```rust
// src/routes/web.rs
use edge_cache::{EdgeCache, EdgeCacheRoutes};

route.edge_cache(EdgeCache::new()).group(|route| {
    route.get("/", posts::index);
    resource!(posts::{show});
});

// A group may keep its pages for less time than EDGE_CACHE_TTL.
route.edge_cache(EdgeCache::new().ttl(5.minutes())).group(|route| {
    route.get("/trending", trending::index);
});
```

Give the model its tags, and tag pages as you render them:

```rust
// src/models/post.rs
impl edge_cache::CacheTags for Post {
    fn list_tag() -> String {
        "posts".to_owned()
    }

    fn cache_tag(&self) -> String {
        format!("post-{}", self.id)
    }
}

// src/http/handlers/posts.rs
pub async fn show(post: Post) -> Page {
    edge_cache::tag(post.cache_tag());
    edge_cache::tag(post.author.cache_tag()); // the page also shows the author

    inertia::render("Posts/Show", props! { post })
}
```

For anything `purge_on_change` doesn't cover, purge directly: `edge_cache::purge(["homepage"]).await?` (queued) or `edge_cache::purge_now([...])` (right away).

### Inertia apps

Your shared Inertia props must not include the visitor on edge-cached pages, since those pages have no session. Leave them out when there's no session:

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

Then load the visitor from a session route (such as `GET /me`, sent with `Cache-Control: private, no-store`) in a component that renders a placeholder during SSR and fills in after hydration.

Also install the client helper. Copy [`js/inertia.ts`](js/inertia.ts) into your app (it imports `@inertiajs/core`, which every Inertia adapter installs; add it to `package.json` if your package manager doesn't hoist dependencies):

```sh
curl -o resources/js/lib/edge-cache.ts https://raw.githubusercontent.com/GeekyAnts/laravel-rust-edge-cache/main/js/inertia.ts
```

Then call it before `createInertiaApp`:

```ts
// resources/js/app.tsx
import { edgeCacheSafeVisits } from './lib/edge-cache';

if (typeof window !== 'undefined') {
    edgeCacheSafeVisits();
}
```

Why: an Inertia visit asks for the same URL as a full page load, and Inertia answers with `Vary: X-Inertia`. Cloudflare (and so Laravel Cloud) ignore `Vary` for caching, so a CDN can hand the cached HTML page to an Inertia visit that expects JSON. The helper adds `?_inertia=1` to every visit, so visits and full pages never share a cache entry (the server strips the marker before routing). If a CDN still answers a visit with a cached page, the helper loads that page normally instead of showing Inertia's error dialog. Inertia visits themselves are sent `private, no-cache`, so the CDN never stores them.

## Configuration

```ini
EDGE_CACHE_DRIVER=cloudflare        # cloudflare, laravel-cloud, fastly, bunny, cloudfront, varnish, log, null
EDGE_CACHE_TTL=86400                # s-maxage, in seconds
EDGE_CACHE_STALE_WHILE_REVALIDATE=60
EDGE_CACHE_TAG_PREFIX=              # e.g. "staging:" when environments share a zone
EDGE_CACHE_TAG_HEADER=              # replaces the driver's tag header
EDGE_CACHE_PURGE_ON_RELEASE=true    # purge everything when a new release starts serving
EDGE_CACHE_RELEASE=                 # names the release, e.g. a commit SHA; defaults to a hash of the Vite build manifest
EDGE_CACHE_RELEASE_SETTLE=120       # seconds until the second release purge; 0 skips it
```

### Cloudflare

```ini
EDGE_CACHE_DRIVER=cloudflare
CLOUDFLARE_ZONE_ID=...
CLOUDFLARE_API_TOKEN=...            # token with the zone's Cache Purge permission
```

Cloudflare doesn't cache HTML unless you ask it to. Add a Cache Rule for your public paths with **Eligible for cache** and **Edge TTL: use cache-control header if present**. Cloudflare reads `Cache-Tag` and strips it before responses reach browsers. Purges send up to 30 tags per request.

### Laravel Cloud

```ini
EDGE_CACHE_DRIVER=laravel-cloud
LARAVEL_CLOUD_ENVIRONMENT=...       # the environment's identifier
LARAVEL_CLOUD_API_TOKEN=...         # Cloud API token with environment_edge_cache.purge
LARAVEL_CLOUD_PURGE_BY_TAG=true     # false without a dedicated edge network: purges everything instead
```

Purges go to `POST https://cloud.laravel.com/api/environments/{environment}/purge-edge-cache` with up to 100 tags per request. Purging by tag needs a dedicated edge network. Laravel Cloud's edge is Cloudflare, so install the Inertia client helper. Reports say Cloud caches HTML when the origin sends `public, s-maxage` and purges the edge cache on every deploy by default; check both against your environment's settings.

### Fastly

```ini
EDGE_CACHE_DRIVER=fastly
FASTLY_SERVICE_ID=...
FASTLY_API_TOKEN=...
FASTLY_SOFT_PURGE=false             # true marks pages stale instead of removing them
```

Fastly honors `Vary: X-Inertia` and strips `Surrogate-Key` before responses reach browsers. Purges batch up to 256 keys per request.

### bunny.net

```ini
EDGE_CACHE_DRIVER=bunny
BUNNY_PULL_ZONE_ID=...
BUNNY_API_KEY=...
```

Bunny purges one tag per API call and rate-limits purges, so keep tag lists short. Tag purges don't work with Perma-Cache. bunny.net doesn't document how to put several tags in one `CDN-Tag` header; this driver separates them with commas, so check a multi-tag page purges by each tag before relying on it.

### Amazon CloudFront

```toml
laravel-rust-edge-cache = { version = "0.1", features = ["models", "cloudfront"] }
```

```ini
EDGE_CACHE_DRIVER=cloudfront
CLOUDFRONT_DISTRIBUTION_ID=...
# AWS credentials from the usual chain: AWS_ACCESS_KEY_ID/AWS_SECRET_ACCESS_KEY, a profile, or a role
```

Add a `CacheTagConfig` with `HeaderName: Cache-Tag` to the distribution, and use a cache policy that includes the query string (for the Inertia marker) or the `X-Inertia` header. CloudFront keeps up to 50 tags per object, and each tag counts toward your invalidation quota.

### Varnish

```ini
EDGE_CACHE_DRIVER=varnish
VARNISH_URLS=http://10.0.0.5:6081,http://10.0.0.6:6081
VARNISH_PURGE_METHOD=PURGE
VARNISH_TAG_HEADER=xkey
VARNISH_PURGE_HEADER=xkey-purge
```

With the [xkey vmod](https://github.com/varnish/varnish-modules), handle the purge in VCL:

```vcl
import xkey;

sub vcl_recv {
    if (req.method == "PURGE") {
        if (client.ip !~ purgers) { return (synth(403)); }
        set req.http.n-gone = xkey.purge(req.http.xkey-purge);
        return (synth(200, "Purged " + req.http.n-gone));
    }
}
```

Varnish honors `Vary`, so Inertia visits are kept apart without the helper. `--all` isn't supported; ban everything in VCL instead.

### Akamai and other CDNs

Implement `Purger` and register it after the provider; your registration wins:

```rust
use std::sync::Arc;

use async_trait::async_trait;
use edge_cache::{Purger, TagHeader};

struct Akamai { /* EdgeGrid credentials */ }

#[async_trait]
impl Purger for Akamai {
    fn tag_header(&self) -> TagHeader {
        TagHeader::comma("Edge-Cache-Tag")
    }

    async fn purge(&self, tags: &[String]) -> laravel::Result<()> {
        // POST /ccu/v3/invalidate/tag/production with {"objects": tags}, signed with EdgeGrid...
        Ok(())
    }

    async fn purge_everything(&self) -> laravel::Result<()> {
        Ok(())
    }
}

Application::configure().with_services(|app| {
    app.singleton_as(async |_| Ok(Arc::new(Akamai { /* ... */ }) as Arc<dyn Purger>));
})
```

## When purges happen

| Trigger | What's purged | When |
| --- | --- | --- |
| A model registered with `purge_on_change` is created | Its list tag, like `posts` | Once the transaction commits, a queued job calls the CDN |
| ... updated or deleted | Its list tag and its own tag, like `posts` and `post-42` | Same |
| `edge_cache::purge([...])` | The tags you pass | Queued, like model writes. `purge_now` purges before returning |
| A new release starts serving | Everything | Right away, and again after `EDGE_CACHE_RELEASE_SETTLE` |
| `laravel edge-cache:purge --all` or `laravel edge-cache:purge posts post-42` | Everything, or those tags | Right away; exits non-zero if the CDN refuses |
| Nothing at all | The page expires | After `EDGE_CACHE_TTL` (one day by default) |

## Going to production

### Checklist

1. **Set the driver and its credentials** (`EDGE_CACHE_DRIVER` and the keys in its section below). The app refuses to boot when they're missing, so a bad deploy fails instead of serving stale pages.
2. **Run a queue worker.** Content purges are queued jobs; without a worker they wait in the queue and pages stay stale until they expire. On Laravel Cloud, use managed queues (`QUEUE_CONNECTION=cloud` with Laravel Rust's `sqs` feature); elsewhere, run `./your-app queue:work` next to the server and restart it on every deploy.
3. **Share the cache store across instances** (`CACHE_STORE=database` or `redis`). Release purges record what they've done in the cache, so ten instances of a release purge once. With the `memory` store, every instance purges on startup: harmless, just more purges.
4. **Make the CDN cache HTML** for your public paths (see your driver's section).
5. **Install the Inertia client helper** if you use Inertia.

### Purging on release

A deploy replaces the asset files cached pages point to (`/build/assets/app-<hash>.js`) and changes Inertia's asset version. Pages cached before the deploy would load missing scripts, or force a full reload on every click until they expire. So the package purges for you:

- **What's a release.** `EDGE_CACHE_RELEASE` if you set it, otherwise a hash of the Vite build manifest. The default purges exactly when the assets change, and a Rust-only deploy keeps its warm cache. Set `EDGE_CACHE_RELEASE` to your commit SHA or image tag to purge on every deploy. In local development there's no build manifest, so nothing is purged.
- **Who purges.** The web server (`serve`) of the new release, on a 30-second tick that runs as soon as it starts. `migrate`, other one-off commands, and queue workers never purge, because deploy commands run before the new release is live, when a purge would let the old instances fill the cache again.
- **Twice.** Once at startup, and again after `EDGE_CACHE_RELEASE_SETTLE` (two minutes by default), to sweep up pages that old instances cached while a rolling deploy drained them. Set it to at least your rollout's length.
- **Once per release.** Each purge is recorded in the shared cache after it succeeds. Other instances and restarts of the same release skip it, and a failed purge is retried on the next tick.

`laravel edge-cache:status` (or `./your-app edge-cache:status` on a server) shows the driver, the running release, and whether both purges have run. The server's log says `Purging the edge cache for a new release` when they do.

To purge from your pipeline instead, set `EDGE_CACHE_PURGE_ON_RELEASE=false` and run `./your-app edge-cache:purge --all` **after** the new release is live and the old one has stopped serving.

### Deploying to Laravel Cloud

```shell
# Build commands
cargo build --release
npm ci && npm run build

# Deploy commands (run before the new version is live: don't purge here)
your-app migrate --force
```

```ini
EDGE_CACHE_DRIVER=laravel-cloud
LARAVEL_CLOUD_ENVIRONMENT=...
LARAVEL_CLOUD_API_TOKEN=...
CACHE_STORE=database                # or your Valkey cache
QUEUE_CONNECTION=cloud              # managed queues, with laravel-rust's `sqs` feature
```

The release purge runs when Cloud starts your new instances. Reports say Cloud also purges its edge cache on every deploy; if yours does, the release purge only empties an empty cache, and you may set `EDGE_CACHE_PURGE_ON_RELEASE=false`.

### Deploying to your own servers

Run the web server and a worker under your process manager, from the app's directory, and deploy in this order:

```shell
cargo build --release && npm ci && npm run build
./your-app migrate --force
# restart both processes, e.g. with systemd:
sudo systemctl restart your-app your-app-worker
```

The new web server purges as it starts. Behind a load balancer with several servers, the shared cache store makes the first one purge and the rest skip.

### Deploying with Docker or Kubernetes

Build one image and run it twice: a web deployment (`./your-app`) and a worker deployment (`./your-app queue:work`). Run migrations as a Job or init container. Pass the image tag as the release, so every rollout purges:

```yaml
env:
  - name: EDGE_CACHE_RELEASE
    value: "1.4.2"            # your image tag or commit SHA
  - name: EDGE_CACHE_RELEASE_SETTLE
    value: "300"              # at least as long as a rolling update takes
```

### Checking it works

```shell
curl -sI https://your-site.com/ | grep -iE 'cache-control|cache-tag|surrogate-key|cdn-tag|set-cookie|cf-cache-status|x-cache|cdn-cache'
```

A cacheable page has `cache-control: public, max-age=0, s-maxage=...`, your tag header (CDNs often strip it before it reaches you), no `set-cookie`, and on the second request a hit from the CDN: `cf-cache-status: HIT` on Cloudflare and Laravel Cloud, `x-cache: HIT` on Fastly, `x-cache: Hit from cloudfront` on CloudFront, or `cdn-cache: HIT` on bunny.net. Edit a record and the next request is a miss.

## Testing

```rust
#[laravel::test]
async fn publishing_purges_the_front_page(app: Application) -> laravel::Result<()> {
    let cdn = edge_cache::testing::fake(&app);

    app.post("/posts").acting_as(&user).form([("title", "Hello")]).await;

    cdn.assert_purged(&["posts"]);

    Ok(())
}
```

`assert_purged`, `assert_not_purged`, `assert_nothing_purged`, and `assert_purged_everything` are available, along with `purges()` for custom checks.

## Agent skill

The package ships an [Agent Skill](https://agentskills.io) that teaches coding agents this pattern: what may be cached, tagging, purging, keeping visitors out of cached pages, drivers, and tests. Copy it next to your app's other Laravel skills:

```sh
cp -R "$(dirname "$(cargo metadata --format-version 1 | python3 -c 'import json,sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"] == "laravel-rust-edge-cache"))')")/skills/laravel-rust-edge-cache" .agents/skills/
```

Then list it in your `AGENTS.md`:

```md
- `laravel-rust-edge-cache`: CDN edge caching, cache tags, purging, and per-visitor parts of cached pages.
```

## What's tested

The package's tests cover the response headers, the cookie guard, the Inertia marker, model purges, release purges (startup, settle, retries, and once per release), the purge job and commands, boot checks, and the exact API requests for Cloudflare, Laravel Cloud, Fastly, bunny.net, and Varnish (against a faked HTTP client, not the live services). The CloudFront driver uses the AWS SDK's own client and is compile-checked only.

## Contributing

Issues and pull requests are welcome. [AGENTS.md](AGENTS.md) describes the layout, the commands CI runs, and how to add a CDN driver.

## License

MIT. See [LICENSE](LICENSE).
