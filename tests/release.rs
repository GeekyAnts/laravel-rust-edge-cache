mod common;

use edge_cache::{RELEASE_TICK, current_release};
use laravel::http::client;
use laravel::prelude::*;
use laravel::testing::prelude::*;

fn on_release() -> Application {
    common::with_env(&[("EDGE_CACHE_RELEASE", "abc123")])
}

fn with_a_vite_build() -> Application {
    common::configure_at(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures")).create()
}

#[laravel::test(app = on_release)]
async fn a_new_release_purges_everything_then_again_once_it_settles(app: Application) -> laravel::Result<()> {
    let cdn = edge_cache::testing::fake(&app);

    app.tick(RELEASE_TICK).await?;
    assert_eq!(cdn.everything_purges(), 1);

    // Another instance of the same release starting up...
    app.tick(RELEASE_TICK).await?;
    assert_eq!(cdn.everything_purges(), 1);

    app.travel(2.minutes());
    app.tick(RELEASE_TICK).await?;
    assert_eq!(cdn.everything_purges(), 2);

    app.travel(1.hours());
    app.tick(RELEASE_TICK).await?;
    assert_eq!(cdn.everything_purges(), 2);
    assert!(cdn.purges().is_empty(), "only purge-everything runs on release");

    Ok(())
}

#[laravel::test]
async fn the_settle_purge_can_be_turned_off() -> laravel::Result<()> {
    let app = common::with_env(&[("EDGE_CACHE_RELEASE", "abc123"), ("EDGE_CACHE_RELEASE_SETTLE", "0")]);
    let cdn = edge_cache::testing::fake(&app);

    app.tick(RELEASE_TICK).await?;
    app.travel(1.hours());
    app.tick(RELEASE_TICK).await?;

    assert_eq!(cdn.everything_purges(), 1);

    Ok(())
}

#[laravel::test]
async fn release_purges_can_be_turned_off() -> laravel::Result<()> {
    let app = common::with_env(&[
        ("EDGE_CACHE_RELEASE", "abc123"),
        ("EDGE_CACHE_PURGE_ON_RELEASE", "false"),
    ]);
    let cdn = edge_cache::testing::fake(&app);

    app.tick(RELEASE_TICK).await?;

    cdn.assert_nothing_purged();

    Ok(())
}

#[laravel::test(app = common::create)]
async fn without_a_release_nothing_is_purged(app: Application) -> laravel::Result<()> {
    let cdn = edge_cache::testing::fake(&app);

    assert_eq!(current_release(), None);

    app.tick(RELEASE_TICK).await?;

    cdn.assert_nothing_purged();

    Ok(())
}

#[laravel::test(app = with_a_vite_build)]
async fn the_vite_build_manifest_names_the_release(app: Application) -> laravel::Result<()> {
    let cdn = edge_cache::testing::fake(&app);

    let release = current_release().expect("the fixture has a build manifest");
    assert!(release.starts_with("assets-"), "{release}");

    app.tick(RELEASE_TICK).await?;

    cdn.assert_purged_everything();

    Ok(())
}

#[laravel::test]
async fn a_failed_release_purge_is_retried() -> laravel::Result<()> {
    let app = common::with_env(&[
        ("EDGE_CACHE_RELEASE", "abc123"),
        ("EDGE_CACHE_DRIVER", "cloudflare"),
        ("CLOUDFLARE_ZONE_ID", "zone-1"),
        ("CLOUDFLARE_API_TOKEN", "cf-token"),
    ]);

    app.scope(async || {
        let failing = client::fake().with("api.cloudflare.com/*", 503);
        assert!(app.tick(RELEASE_TICK).await.is_err());
        drop(failing);

        let http = client::fake();
        app.tick(RELEASE_TICK).await?;

        http.assert_sent(|request| request.data() == json!({ "purge_everything": true }));

        Ok(())
    })
    .await
}

#[laravel::test(app = on_release)]
async fn the_status_command_shows_the_release(app: Application) -> laravel::Result<()> {
    edge_cache::testing::fake(&app);

    app.command("edge-cache:status")
        .await
        .assert_successful()
        .assert_output_contains("abc123");

    app.tick(RELEASE_TICK).await?;

    app.command("edge-cache:status")
        .await
        .assert_output_contains("Purged for this release");

    Ok(())
}
