#![allow(dead_code)]

use edge_cache::{EdgeCache, EdgeCacheRoutes, EdgeCacheServiceProvider};
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;

pub fn configure() -> ApplicationBuilder {
    configure_at(env!("CARGO_MANIFEST_DIR"))
}

/// An application whose `public/` and `storage/` live in `base`.
pub fn configure_at(base: &str) -> ApplicationBuilder {
    Application::configure()
        .for_testing(base)
        .with_providers(|providers| {
            providers.add(EdgeCacheServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.edge_cache(EdgeCache::new()).group(|route| {
                    route.get("/articles", async || {
                        edge_cache::tag("articles");
                        "Articles"
                    });

                    route.get("/articles/{id}", async |Params(id): Params<u64>| {
                        edge_cache::tags(["articles".to_owned(), format!("article-{id}"), "articles".to_owned()]);
                        "Article"
                    });

                    route.get("/featured", async || {
                        edge_cache::tag("  Featured Posts ");
                        "Featured"
                    });

                    route.get("/missing", async || -> laravel::Result<&'static str> {
                        edge_cache::tag("missing");
                        Err(laravel::abort(404))
                    });

                    route.get("/echo-url", async |request: Request| request.full_url());
                });

                route
                    .edge_cache(EdgeCache::new().ttl(5.minutes()).stale_while_revalidate(0.seconds()))
                    .group(|route| {
                        route.get("/short", async || "Short");
                    });

                route.get("/account", async || "Account");

                // A route marked public while it still runs the session, as a mistake would...
                route.get("/leaky", async || "Leaky").middleware(EdgeCache::new());
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

pub fn with_env(variables: &[(&str, &str)]) -> Application {
    let variables: Vec<(String, String)> = variables
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();

    configure().with_envs(variables).create()
}
