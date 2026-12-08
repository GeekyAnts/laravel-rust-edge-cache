use axum::extract::OriginalUri;
use http::Uri;
use laravel::http::header::{CACHE_CONTROL, HeaderName, SET_COOKIE};
use laravel::http::{HeaderValue, Method, Middleware, Next, Request, Response, middleware};
use laravel::time::ExactDuration;

use crate::config::EdgeCacheConfig;
use crate::purge::{Purger, TagHeader, prepare};
use crate::tags;

/// The query parameter the Inertia client helper adds to its visits, so CDNs that ignore
/// `Vary: X-Inertia` keep them apart from full page loads.
pub const VISIT_MARKER: &str = "_inertia";

const INERTIA_VISIT: &str = "private, no-cache";

/// Lets the CDN keep a route's successful `GET` responses, tagged with whatever the handler passed
/// to [`tag`](crate::tag). Attach it with [`EdgeCacheRoutes::edge_cache`](crate::EdgeCacheRoutes),
/// which also takes the session and cookies off the routes.
#[derive(Debug, Clone, Default)]
pub struct EdgeCache {
    ttl: Option<ExactDuration>,
    stale_while_revalidate: Option<ExactDuration>,
}

impl EdgeCache {
    /// Uses the defaults from `EDGE_CACHE_TTL` and `EDGE_CACHE_STALE_WHILE_REVALIDATE`.
    pub fn new() -> Self {
        Self::default()
    }

    /// How long the CDN keeps these pages, such as `1.hours()`.
    pub fn ttl(mut self, ttl: impl Into<ExactDuration>) -> Self {
        self.ttl = Some(ttl.into());
        self
    }

    /// How long the CDN may serve an expired page while it fetches a fresh one.
    pub fn stale_while_revalidate(mut self, window: impl Into<ExactDuration>) -> Self {
        self.stale_while_revalidate = Some(window.into());
        self
    }

    fn cache_control(&self, config: &EdgeCacheConfig) -> String {
        let ttl = self.ttl.unwrap_or(config.ttl);
        let stale = self.stale_while_revalidate.unwrap_or(config.stale_while_revalidate);

        // Browsers can't be purged, so only the CDN keeps the page...
        let mut directives = format!("public, max-age=0, s-maxage={}", ttl.as_secs());

        if stale.as_secs() > 0 {
            directives.push_str(&format!(", stale-while-revalidate={}", stale.as_secs()));
        }

        directives
    }
}

impl Middleware for EdgeCache {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let cacheable = matches!(*request.method(), Method::GET | Method::HEAD);
        let inertia_visit = request.header("x-inertia").is_some();

        let mut response = next.run(request).await;
        let tags = tags::take();

        if !cacheable || !response.status().is_success() || response.headers().contains_key(CACHE_CONTROL) {
            return Ok(response);
        }

        if inertia_visit {
            response
                .headers_mut()
                .insert(CACHE_CONTROL, HeaderValue::from_static(INERTIA_VISIT));
            return Ok(response);
        }

        let config = laravel::config();
        let section = config.section::<EdgeCacheConfig>();

        response
            .headers_mut()
            .insert(CACHE_CONTROL, HeaderValue::try_from(self.cache_control(section))?);

        let tags = prepare(tags);

        if !tags.is_empty() {
            let header = tag_header(section).await?;

            response.headers_mut().insert(
                HeaderName::try_from(header.name.as_str())?,
                HeaderValue::try_from(header.format(&tags))?,
            );
        }

        Ok(response)
    }
}

async fn tag_header(config: &EdgeCacheConfig) -> laravel::Result<TagHeader> {
    let header = laravel::resolve::<dyn Purger>().await?.tag_header();

    Ok(match &config.tag_header {
        Some(name) => TagHeader {
            name: name.clone(),
            ..header
        },
        None => header,
    })
}

/// Keeps shared caches away from any response that sets a cookie, such as a session cookie on a
/// route that was marked public by mistake. Runs globally, after cookies are written.
#[middleware]
pub async fn guard_shared_responses(request: Request, next: Next) -> Response {
    let path = request.path().to_owned();

    let mut response = next.run(request).await;

    let shared = response
        .headers()
        .get(CACHE_CONTROL)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.contains("public") || value.contains("s-maxage"));

    if shared && response.headers().contains_key(SET_COOKIE) {
        tracing::warn!(
            path,
            "Not caching a public response at the edge because it sets a cookie"
        );

        response
            .headers_mut()
            .insert(CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    }

    response
}

/// Removes the client helper's visit marker before routing, so handlers, pagination, and
/// Inertia's page URL never see it.
#[middleware]
pub async fn strip_visit_marker(request: Request, next: Next) -> Response {
    let Some(query) = request.uri().query() else {
        return next.run(request).await;
    };

    if !query
        .split('&')
        .any(|pair| pair.split('=').next() == Some(VISIT_MARKER))
    {
        return next.run(request).await;
    }

    let remaining: Vec<&str> = query
        .split('&')
        .filter(|pair| pair.split('=').next() != Some(VISIT_MARKER))
        .collect();

    let path_and_query = if remaining.is_empty() {
        request.uri().path().to_owned()
    } else {
        format!("{}?{}", request.uri().path(), remaining.join("&"))
    };

    let mut http = request.into_http();

    let mut parts = http.uri().clone().into_parts();
    parts.path_and_query = path_and_query.parse().ok();

    if let Ok(uri) = Uri::from_parts(parts) {
        // Laravel reads the URI the client sent from axum's `OriginalUri`, so replace it too...
        if http.extensions().get::<OriginalUri>().is_some() {
            http.extensions_mut().insert(OriginalUri(uri.clone()));
        }

        *http.uri_mut() = uri;
    }

    next.run(Request::from_http(http)).await
}
