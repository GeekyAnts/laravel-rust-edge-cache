use edge_cache::{EdgeCache, EdgeCacheRoutes};
use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::Head;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{current_user, posts, registrations, sessions};

pub fn routes(route: &mut Router) {
    route.edge_cache(EdgeCache::new()).group(|route| {
        route.get("/", posts::index);
        resource!(posts::{show});
    });

    route.get("/me", current_user::show);

    route.middleware(Authenticate).group(|route| {
        resource!(posts::{create, store}).with_head(Head::new().title("Submit").hidden_from_robots());

        route.post("/logout", sessions::destroy);
    });

    route
        .middleware(RedirectIfAuthenticated)
        .with_head(Head::new().hidden_from_robots())
        .group(|route| {
            route
                .get("/login", sessions::create)
                .with_head(Head::new().title("Login"));
            route.post("/login", sessions::store);

            route
                .get("/register", registrations::create)
                .with_head(Head::new().title("Create account"));
            route.post("/register", registrations::store);
        });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
