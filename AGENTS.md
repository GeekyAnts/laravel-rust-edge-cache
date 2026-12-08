# laravel-rust-edge-cache

A Laravel for Rust package that lets a CDN cache public pages, tags them, and purges the tags when data changes. Applications import it as `edge_cache`. The README is the user-facing documentation; keep it in step with every change.

## Layout

- `src/lib.rs`: public API and re-exports.
- `src/provider.rs`: `EdgeCacheServiceProvider`: config discovery, the `dyn Purger` singleton, global middleware, command discovery, and the boot check that fails on a misconfigured driver.
- `src/middleware.rs`: `EdgeCache` (route middleware that writes `Cache-Control` and the tag header), `guard_shared_responses` (global: never share a response that sets a cookie), and `strip_visit_marker` (global: removes `?_inertia=1` before routing, including axum's `OriginalUri`).
- `src/routes.rs`: `EdgeCacheRoutes::edge_cache`, the route group without session, cookies, or CSRF.
- `src/tags.rs`: request tags kept in hidden context, `CacheTags`, and `purge_on_change` (behind the `models` feature).
- `src/release.rs`: the release purge, a server-only tick (`edge-cache:release`) that purges everything when a new release starts serving and again after the settle window, recording each step in the shared cache.
- `src/purge.rs`: the `Purger` trait, `TagHeader`, the `PurgeEdgeCache` job (`edge-cache.purge`), and tag normalization and prefixing.
- `src/drivers/`: one file per CDN, plus `from_config`, which maps `EDGE_CACHE_DRIVER` to a driver.
- `src/config.rs`: configuration sections read from the environment.
- `src/console.rs`: the `edge-cache:purge` and `edge-cache:status` commands.
- `src/testing.rs`: `testing::fake` and `FakePurger`.
- `js/inertia.ts`: the Inertia client helper that applications copy in. Its `VISIT_MARKER` must match `src/middleware.rs`.
- `skills/laravel-rust-edge-cache/`: the agent skill applications copy into `.agents/skills/`.
- `examples/`: runnable apps that depend on the package by path. `blog` (3,000 posts and an admin editor, selective purges), `crab-news` (SSR, SEO, login, per-visitor header), and `local-cdn` (a Node caching proxy that speaks the `varnish` driver's protocol). Each app keeps a copy of `js/inertia.ts` in `resources/js/lib/edge-cache.ts` and of the skill in `.agents/skills/`; CI fails when the helper copies drift.
- `art/`: the logo and the README's architecture diagram, as hand-written SVG.
- `tests/`: integration tests against a small application in `tests/common/mod.rs`. `tests/models.rs` needs the `models` feature and uses SQLite with `tests/migrations/`. `tests/release.rs` runs the release tick with `app.tick(..)` and `app.travel(..)`; `tests/fixtures/` holds a Vite build manifest.

## Commands

```sh
cargo test --features models                                  # every test
cargo clippy --all-targets --features models -- -D warnings
cargo fmt --check
cargo build                                                   # default features, as crates.io builds it
cargo check --features cloudfront                             # the AWS SDK driver
cargo publish --dry-run                                       # packaging check before a release
(cd examples/blog && cargo test)                              # each example's own tests
(cd examples/crab-news && cargo test)
```

When you change `js/inertia.ts` or the skill, copy them into both examples. When you change an API the examples use, update and test them in the same change.

Laravel for Rust's `database` feature needs a driver that the application picks, so nothing outside the `models` feature may use `laravel::model` or `laravel::db`. `cargo build` with default features must keep passing.

## Conventions

- Read the installed framework docs before using a Laravel API: they're in the `docs/` directory of the `laravel-rust` crate in `~/.cargo/registry/src/`. Never guess from Laravel PHP.
- Follow Laravel for Rust's style: short, direct functions, no speculative abstractions, comments only for a non-obvious *why*, ending with `...` when they introduce what follows.
- Public pages must never carry one visitor's data to another. Any change to the middleware or route group needs a test that a cached response has no `set-cookie` and no visitor data.
- Every driver is tested against `laravel::http::client::fake()` with the exact URL, method, auth header, and body from the CDN's API documentation. Link that documentation in the README section for the driver.
- Keep the package free of application assumptions (no Inertia dependency in Rust, no table names).

## Adding a CDN driver

1. Add `src/drivers/<cdn>.rs` with a struct implementing `Purger`: its tag header (`TagHeader::comma` or `TagHeader::space`), `purge` (chunked to the API's limit), and `purge_everything` (or a clear error when the CDN can't).
2. Add a config section in `src/config.rs` with `Option<String>` credentials, and a `from_config` arm in `src/drivers/mod.rs` that fails with the missing variable's name.
3. Add tests in `tests/drivers.rs` for the purge request and in `tests/middleware.rs` for the tag header.
4. Document it in the README's table and a section with its `.env` keys, the CDN-side setup, and its limits. Add it to `EdgeCacheConfig::driver`'s doc comment, the `from_config` error message, the skill, and the CHANGELOG.

A CDN whose API needs request signing (AWS SigV4, Akamai EdgeGrid) goes behind a Cargo feature, using the vendor's SDK when one exists.

## Releasing

1. Update `CHANGELOG.md`, and bump `version` in `Cargo.toml` (and the README's install snippet on a minor or major bump).
2. Run every command above.
3. Commit, tag `vX.Y.Z`, push the tag, then `cargo publish`.
