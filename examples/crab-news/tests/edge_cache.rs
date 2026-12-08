use app::models::{Post, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_front_page_can_be_cached_by_a_cdn(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_header(
            "cache-control",
            "public, max-age=0, s-maxage=86400, stale-while-revalidate=60",
        )
        .assert_header("cache-tag", "posts")
        .assert_header_missing("set-cookie");
}

#[laravel::test]
async fn a_story_page_is_tagged_with_its_post(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.get(format!("/posts/{}", post.id))
        .await
        .assert_header_contains("cache-control", "s-maxage")
        .assert_header("cache-tag", &format!("post-{}", post.id))
        .assert_header_missing("set-cookie");

    Ok(())
}

#[laravel::test]
async fn cached_pages_never_contain_the_visitor(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/").acting_as(&user).await.assert_inertia().missing("auth");

    Ok(())
}

#[laravel::test]
async fn inertia_visits_are_not_shared_and_never_see_the_marker(app: Application) {
    app.get("/?_inertia=1&page=2")
        .header("x-inertia", "true")
        .await
        .assert_header("cache-control", "private, no-cache")
        .assert_inertia()
        .url("/?page=2");
}

#[laravel::test]
async fn pages_with_a_session_are_not_shared(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_header_present("set-cookie")
        .assert_header_missing("cache-tag");
}

#[laravel::test]
async fn missing_stories_are_not_cached(app: Application) {
    app.get("/posts/999999")
        .await
        .assert_not_found()
        .assert_header_missing("cache-tag");
}

#[laravel::test]
async fn the_visitor_is_loaded_separately_and_never_cached(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { username: "alice" }).await?;

    app.get("/me")
        .await
        .assert_header("cache-control", "private, no-store")
        .assert_json(json!({ "user": null }));

    app.get("/me")
        .acting_as(&user)
        .await
        .assert_header("cache-control", "private, no-store")
        .assert_json_path("user.username", "alice");

    Ok(())
}

#[laravel::test]
async fn a_new_story_purges_the_story_lists(app: Application) -> laravel::Result<()> {
    let cdn = edge_cache::testing::fake(&app);
    let user = User::factory().create().await?;

    app.post("/posts")
        .acting_as(&user)
        .form([("title", "Fresh news")])
        .await
        .assert_redirect();

    cdn.assert_purged(&["posts"]);

    Ok(())
}

#[laravel::test]
async fn editing_or_deleting_a_story_purges_its_page_and_the_lists(app: Application) -> laravel::Result<()> {
    let mut post = Post::factory().create().await?;
    let page = format!("post-{}", post.id);

    let cdn = edge_cache::testing::fake(&app);

    update!(post { title: "Edited" }).await?;
    cdn.assert_purged(&["posts", &page]);

    post.delete().await?;
    assert_eq!(cdn.purges().len(), 2);

    Ok(())
}
