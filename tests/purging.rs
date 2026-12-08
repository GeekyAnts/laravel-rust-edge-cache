mod common;

use edge_cache::PurgeEdgeCache;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test(app = common::create)]
async fn purges_are_queued_with_clean_tags(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();

    edge_cache::purge(["Posts", "post-7", "posts"]).await?;

    queue.assert_pushed_where::<PurgeEdgeCache>(|job| job.tags == ["posts", "post-7"]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn an_empty_purge_queues_nothing(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();

    edge_cache::purge(Vec::<String>::new()).await?;

    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_purge_job_purges_through_the_driver(app: Application) {
    let cdn = edge_cache::testing::fake(&app);

    app.job(PurgeEdgeCache {
        tags: vec!["posts".into()],
    })
    .await
    .assert_succeeded();

    cdn.assert_purged(&["posts"]);
    cdn.assert_not_purged(&["post-7"]);
}

#[laravel::test(app = common::create)]
async fn the_command_purges_tags(app: Application) {
    let cdn = edge_cache::testing::fake(&app);

    app.command("edge-cache:purge posts post-7")
        .await
        .assert_successful()
        .assert_error_output_contains("Purged posts, post-7");

    cdn.assert_purged(&["posts", "post-7"]);
}

#[laravel::test(app = common::create)]
async fn the_command_purges_everything_after_a_deploy(app: Application) {
    let cdn = edge_cache::testing::fake(&app);

    app.command("edge-cache:purge --all").await.assert_successful();

    cdn.assert_purged_everything();
}

#[laravel::test(app = common::create)]
async fn the_command_needs_tags_or_all(app: Application) {
    let cdn = edge_cache::testing::fake(&app);

    app.command("edge-cache:purge").await.assert_failed();

    cdn.assert_nothing_purged();
}

#[laravel::test]
async fn a_driver_without_its_credentials_stops_the_application_from_booting() {
    let error = common::configure()
        .with_envs([("EDGE_CACHE_DRIVER", "cloudflare")])
        .create()
        .boot()
        .await
        .expect_err("booting should fail")
        .to_string();

    assert!(error.contains("CLOUDFLARE_ZONE_ID"), "{error}");
}

#[laravel::test]
async fn an_unknown_driver_stops_the_application_from_booting() {
    let error = common::configure()
        .with_envs([("EDGE_CACHE_DRIVER", "akamai")])
        .create()
        .boot()
        .await
        .expect_err("booting should fail")
        .to_string();

    assert!(error.contains("isn't an edge cache driver"), "{error}");
}
