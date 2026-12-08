use laravel::cookie::EncryptCookies;
use laravel::http::middleware::PreventRequestForgery;
use laravel::routing::{RouteGroup, Router};
use laravel::session::StartSession;

use crate::middleware::EdgeCache;

pub trait EdgeCacheRoutes {
    /// Starts a group of public pages the CDN may keep. Their routes run without the session,
    /// cookies, or CSRF checks, so a page never carries one visitor's data to another; load
    /// anything per-visitor from a separate endpoint after the page renders.
    ///
    /// ```ignore
    /// route.edge_cache(EdgeCache::new()).group(|route| {
    ///     route.get("/", posts::index);
    /// });
    /// ```
    fn edge_cache(&mut self, policy: EdgeCache) -> RouteGroup<'_>;
}

impl EdgeCacheRoutes for Router {
    fn edge_cache(&mut self, policy: EdgeCache) -> RouteGroup<'_> {
        self.without_middleware::<StartSession>()
            .without_middleware::<EncryptCookies>()
            .without_middleware::<PreventRequestForgery>()
            .middleware(policy)
    }
}
