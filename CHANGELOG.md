# Changelog

All notable changes to this package are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0] - 2026-12-09

First release, for Laravel Rust 0.3.

- `EdgeCache` middleware and the `route.edge_cache(..)` group helper, which serve public pages without a session and with `Cache-Control: public, max-age=0, s-maxage=..`.
- `edge_cache::tag` and `edge_cache::tags` to tag the page a request renders, written in the header each CDN reads.
- `CacheTags` and, with the `models` feature, `purge_on_change::<Model>()` to purge a model's pages when it changes.
- Queued `purge`, immediate `purge_now`, and `purge_everything`, plus the `edge-cache:purge` command.
- Purging on release: the web server of a new release purges everything as it starts and again after a settle window, once per release across instances. The release is `EDGE_CACHE_RELEASE` or a hash of the Vite build manifest.
- The `edge-cache:status` command, which shows the driver, the running release, and whether it has been purged.
- Drivers for Cloudflare, Laravel Cloud, Fastly, bunny.net, Varnish, CloudFront (with the `cloudfront` feature), `log`, and `null`, and the `Purger` trait for any other CDN.
- A global guard that stops any public response that sets a cookie from being cached.
- The `?_inertia=1` visit marker and the `js/inertia.ts` client helper, which keep Inertia visits working behind CDNs that ignore `Vary: X-Inertia`.
- `edge_cache::testing::fake` for asserting purges in tests.
- An agent skill for applications in `skills/laravel-rust-edge-cache`.
- Examples: a blog with 3,000 posts and an admin editor that purges only what an edit changes, the Crab News Hacker News style app, and a local caching proxy for watching purges without a CDN.
- A logo and an architecture diagram in the README.

[Unreleased]: https://github.com/GeekyAnts/laravel-rust-edge-cache/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/GeekyAnts/laravel-rust-edge-cache/releases/tag/v0.1.0
