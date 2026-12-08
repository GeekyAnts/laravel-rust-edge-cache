mod common;

use laravel::http::{Method, client};
use laravel::testing::prelude::*;

#[laravel::test]
async fn cloudflare_purges_by_cache_tag() -> laravel::Result<()> {
    let app = common::with_env(&[
        ("EDGE_CACHE_DRIVER", "cloudflare"),
        ("CLOUDFLARE_ZONE_ID", "zone-1"),
        ("CLOUDFLARE_API_TOKEN", "cf-token"),
    ]);

    app.scope(async || {
        let http = client::fake();

        edge_cache::purge_now(["posts", "post-7"]).await?;
        edge_cache::purge_everything().await?;

        http.assert_sent(|request| {
            request.method() == Method::POST
                && request.url() == "https://api.cloudflare.com/client/v4/zones/zone-1/purge_cache"
                && request.has_header("authorization", "Bearer cf-token")
                && request.data() == json!({ "tags": ["posts", "post-7"] })
        });
        http.assert_sent(|request| request.data() == json!({ "purge_everything": true }));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn cloudflare_splits_large_purges() -> laravel::Result<()> {
    let app = common::with_env(&[
        ("EDGE_CACHE_DRIVER", "cloudflare"),
        ("CLOUDFLARE_ZONE_ID", "zone-1"),
        ("CLOUDFLARE_API_TOKEN", "cf-token"),
    ]);

    app.scope(async || {
        let http = client::fake();

        edge_cache::purge_now((0..31).map(|id| format!("post-{id}"))).await?;

        http.assert_sent_count(2);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn laravel_cloud_purges_through_the_cloud_api() -> laravel::Result<()> {
    let app = common::with_env(&[
        ("EDGE_CACHE_DRIVER", "laravel-cloud"),
        ("LARAVEL_CLOUD_ENVIRONMENT", "env-123"),
        ("LARAVEL_CLOUD_API_TOKEN", "cloud-token"),
    ]);

    app.scope(async || {
        let http = client::fake();

        edge_cache::purge_now(["posts"]).await?;
        edge_cache::purge_everything().await?;

        http.assert_sent(|request| {
            request.method() == Method::POST
                && request.url() == "https://cloud.laravel.com/api/environments/env-123/purge-edge-cache"
                && request.has_header("authorization", "Bearer cloud-token")
                && request.data() == json!({ "tag": ["posts"] })
        });
        http.assert_sent(|request| request.data() == json!({}));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn laravel_cloud_without_a_dedicated_edge_purges_everything() -> laravel::Result<()> {
    let app = common::with_env(&[
        ("EDGE_CACHE_DRIVER", "laravel-cloud"),
        ("LARAVEL_CLOUD_ENVIRONMENT", "env-123"),
        ("LARAVEL_CLOUD_API_TOKEN", "cloud-token"),
        ("LARAVEL_CLOUD_PURGE_BY_TAG", "false"),
    ]);

    app.scope(async || {
        let http = client::fake();

        edge_cache::purge_now(["posts"]).await?;

        http.assert_sent_count(1);
        http.assert_sent(|request| request.data() == json!({}));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn fastly_purges_surrogate_keys() -> laravel::Result<()> {
    let app = common::with_env(&[
        ("EDGE_CACHE_DRIVER", "fastly"),
        ("FASTLY_SERVICE_ID", "svc-9"),
        ("FASTLY_API_TOKEN", "fastly-token"),
        ("FASTLY_SOFT_PURGE", "true"),
    ]);

    app.scope(async || {
        let http = client::fake();

        edge_cache::purge_now(["posts", "post-7"]).await?;
        edge_cache::purge_everything().await?;

        http.assert_sent(|request| {
            request.url() == "https://api.fastly.com/service/svc-9/purge"
                && request.has_header("fastly-key", "fastly-token")
                && request.has_header("fastly-soft-purge", "1")
                && request.data() == json!({ "surrogate_keys": ["posts", "post-7"] })
        });
        http.assert_sent(|request| request.url() == "https://api.fastly.com/service/svc-9/purge_all");

        Ok(())
    })
    .await
}

#[laravel::test]
async fn bunny_purges_one_tag_per_request() -> laravel::Result<()> {
    let app = common::with_env(&[
        ("EDGE_CACHE_DRIVER", "bunny"),
        ("BUNNY_PULL_ZONE_ID", "42"),
        ("BUNNY_API_KEY", "bunny-key"),
    ]);

    app.scope(async || {
        let http = client::fake();

        edge_cache::purge_now(["posts", "post-7"]).await?;

        http.assert_sent_count(2);
        http.assert_sent(|request| {
            request.url() == "https://api.bunny.net/pullzone/42/purgeCache"
                && request.has_header("accesskey", "bunny-key")
                && request.data() == json!({ "CacheTag": "post-7" })
        });

        Ok(())
    })
    .await
}

#[laravel::test]
async fn varnish_sends_a_purge_to_every_server() -> laravel::Result<()> {
    let app = common::with_env(&[
        ("EDGE_CACHE_DRIVER", "varnish"),
        ("VARNISH_URLS", "http://cache-1:6081,http://cache-2:6081"),
    ]);

    app.scope(async || {
        let http = client::fake();

        edge_cache::purge_now(["posts", "post-7"]).await?;

        http.assert_sent_count(2);
        http.assert_sent(|request| {
            request.method().as_str() == "PURGE"
                && request.url().starts_with("http://cache-2:6081")
                && request.has_header("xkey-purge", "posts post-7")
        });

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_failing_cdn_fails_the_purge() {
    let app = common::with_env(&[
        ("EDGE_CACHE_DRIVER", "cloudflare"),
        ("CLOUDFLARE_ZONE_ID", "zone-1"),
        ("CLOUDFLARE_API_TOKEN", "cf-token"),
    ]);

    app.scope(async || {
        let _http = client::fake().with("api.cloudflare.com/*", 403);

        let result = edge_cache::purge_now(["posts"]).await;

        assert!(result.is_err());
    })
    .await;
}
