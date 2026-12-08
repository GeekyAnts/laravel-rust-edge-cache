//! CDN edge caching for Laravel Rust.
//!
//! Public pages run without a session or cookies, so a CDN may keep them. Handlers tag the
//! pages they render, and model changes purge those tags through the configured CDN driver.
//! See the README for setup with Cloudflare, Laravel Cloud, Fastly, bunny.net, CloudFront, and
//! Varnish.

mod config;
mod console;
pub mod drivers;
mod middleware;
mod provider;
mod purge;
mod release;
mod routes;
mod tags;
pub mod testing;

pub use config::{
    BunnyConfig, CloudFrontConfig, CloudflareConfig, EdgeCacheConfig, FastlyConfig, LaravelCloudConfig, VarnishConfig,
};
pub use middleware::{EdgeCache, VISIT_MARKER, guard_shared_responses, strip_visit_marker};
pub use provider::EdgeCacheServiceProvider;
pub use purge::{PurgeEdgeCache, Purger, TagHeader, purge, purge_everything, purge_now};
pub use release::{RELEASE_TICK, ReleaseState, current_release, purge_new_release};
pub use routes::EdgeCacheRoutes;
#[cfg(feature = "models")]
pub use tags::purge_on_change;
pub use tags::{CacheTags, tag, tags};
