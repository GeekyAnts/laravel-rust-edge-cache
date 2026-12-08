use edge_cache::EdgeCacheServiceProvider;
use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, OgType, Robots, TwitterCard};
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::{Post, User};
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(EdgeCacheServiceProvider);
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_head(|head, config| {
            head.defaults(
                Head::new()
                    .description("The latest links and discussions, shared by the community.")
                    .canonical()
                    .og_type(OgType::Website)
                    .og_site_name(&config.app.name)
                    .twitter_card(TwitterCard::Summary),
            );

            head.errors(Head::new().robots([Robots::NoIndex, Robots::Follow]));
        })
        .with_events(|events, _| {
            edge_cache::purge_on_change::<Post>(events);
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
