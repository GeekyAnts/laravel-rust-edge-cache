mod common;

use laravel::testing::prelude::*;

#[laravel::test(app = common::create)]
async fn public_pages_can_be_kept_by_the_cdn(app: Application) {
    app.get("/articles")
        .await
        .assert_ok()
        .assert_header(
            "cache-control",
            "public, max-age=0, s-maxage=86400, stale-while-revalidate=60",
        )
        .assert_header("cache-tag", "articles")
        .assert_header_missing("set-cookie");
}

#[laravel::test(app = common::create)]
async fn tags_are_combined_and_deduplicated(app: Application) {
    app.get("/articles/7")
        .await
        .assert_header("cache-tag", "articles,article-7");
}

#[laravel::test(app = common::create)]
async fn tags_are_cleaned_for_cdn_headers(app: Application) {
    app.get("/featured").await.assert_header("cache-tag", "featured-posts");
}

#[laravel::test(app = common::create)]
async fn a_route_group_may_set_its_own_lifetime(app: Application) {
    app.get("/short")
        .await
        .assert_header("cache-control", "public, max-age=0, s-maxage=300");
}

#[laravel::test(app = common::create)]
async fn inertia_visits_stay_private(app: Application) {
    app.get("/articles")
        .header("x-inertia", "true")
        .await
        .assert_header("cache-control", "private, no-cache")
        .assert_header_missing("cache-tag");
}

#[laravel::test(app = common::create)]
async fn errors_are_never_cached(app: Application) {
    app.get("/missing")
        .await
        .assert_not_found()
        .assert_header_missing("cache-tag");
}

#[laravel::test(app = common::create)]
async fn pages_with_a_session_are_left_alone(app: Application) {
    app.get("/account")
        .await
        .assert_header_present("set-cookie")
        .assert_header_missing("cache-tag");
}

#[laravel::test(app = common::create)]
async fn a_public_page_that_sets_cookies_is_made_private(app: Application) {
    app.get("/leaky")
        .await
        .assert_header_present("set-cookie")
        .assert_header("cache-control", "private, no-store");
}

#[laravel::test(app = common::create)]
async fn the_inertia_visit_marker_never_reaches_the_application(app: Application) {
    app.get("/echo-url?_inertia=1&page=2")
        .await
        .assert_see("http://localhost/echo-url?page=2");

    let response = app.get("/echo-url?_inertia=1").await;

    assert_eq!(response.text(), "http://localhost/echo-url");
}

#[laravel::test]
async fn tags_may_share_a_zone_with_another_environment() {
    common::with_env(&[("EDGE_CACHE_TAG_PREFIX", "staging:")])
        .get("/articles/7")
        .await
        .assert_header("cache-tag", "staging:articles,staging:article-7");
}

#[laravel::test]
async fn each_cdn_gets_the_tag_header_it_reads() {
    let fastly = common::with_env(&[
        ("EDGE_CACHE_DRIVER", "fastly"),
        ("FASTLY_SERVICE_ID", "service"),
        ("FASTLY_API_TOKEN", "token"),
    ]);

    fastly
        .get("/articles/7")
        .await
        .assert_header("surrogate-key", "articles article-7");

    let bunny = common::with_env(&[
        ("EDGE_CACHE_DRIVER", "bunny"),
        ("BUNNY_PULL_ZONE_ID", "zone"),
        ("BUNNY_API_KEY", "key"),
    ]);

    bunny.get("/articles").await.assert_header("cdn-tag", "articles");

    let akamai = common::with_env(&[("EDGE_CACHE_TAG_HEADER", "Edge-Cache-Tag")]);

    akamai
        .get("/articles")
        .await
        .assert_header("edge-cache-tag", "articles")
        .assert_header_missing("cache-tag");
}
