use edge_cache::{EdgeCache, EdgeCacheRoutes};
use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::Head;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{posts, sessions};

pub fn routes(route: &mut Router) {
    route.edge_cache(EdgeCache::new()).group(|route| {
        route.get("/", posts::index);
        route.get("/blog/{post:slug}", posts::show);
    });

    route
        .middleware(RedirectIfAuthenticated)
        .with_head(Head::new().title("Login").hidden_from_robots())
        .group(|route| {
            route.get("/login", sessions::create);
            route.post("/login", sessions::store);
        });

    route
        .middleware(Authenticate)
        .with_head(Head::new().title("Admin").hidden_from_robots())
        .group(|route| {
            route.redirect("/admin", "/admin/posts");

            route.prefix("/admin").group(|route| {
                use crate::http::handlers::admin::posts;

                resource!(posts::{index, edit, update});
            });

            route.post("/logout", sessions::destroy);
        });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
