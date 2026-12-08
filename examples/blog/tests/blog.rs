use app::models::Post;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn the_index_is_cached_and_lists_published_posts(app: Application) -> laravel::Result<()> {
    Post::factory().count(2).create().await?;
    Post::factory().draft().create().await?;

    let response = app.get("/").await;

    response
        .assert_ok()
        .assert_header_contains("cache-control", "s-maxage")
        .assert_header("cache-tag", "posts")
        .assert_header_missing("set-cookie");

    response
        .assert_inertia()
        .component("Blog/Index")
        .has_count("posts.data", 2)
        .equals("posts.total", 2);

    Ok(())
}

#[laravel::test]
async fn the_index_shows_twenty_posts_a_page_newest_first(app: Application) -> laravel::Result<()> {
    Post::factory().count(21).create().await?;
    let newest = create!(Post::factory() {
        published_at: laravel::now().minus(1.minutes()),
    })
    .await?;

    app.get("/")
        .await
        .assert_inertia()
        .has_count("posts.data", 20)
        .equals("posts.data.0.slug", &newest.slug)
        .equals("posts.last_page", 2);

    Ok(())
}

#[laravel::test]
async fn a_post_is_cached_under_its_own_tag(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory() { title: "Caching at the edge" }).await?;

    let response = app.get(format!("/blog/{}", post.slug)).await;

    response
        .assert_header("cache-tag", &format!("post-{}", post.id))
        .assert_header_missing("set-cookie");

    response
        .assert_inertia()
        .component("Blog/Show")
        .equals("post.title", "Caching at the edge");

    response
        .assert_head()
        .title(&format!("Caching at the edge · {}", laravel::config().app.name))
        .meta("og:type", "article")
        .schema("BlogPosting");

    Ok(())
}

#[laravel::test]
async fn drafts_are_not_found_and_never_cached(app: Application) -> laravel::Result<()> {
    let draft = Post::factory().draft().create().await?;

    app.get(format!("/blog/{}", draft.slug))
        .await
        .assert_not_found()
        .assert_header_missing("cache-tag");

    Ok(())
}
