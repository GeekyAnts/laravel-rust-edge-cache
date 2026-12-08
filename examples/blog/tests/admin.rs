use app::http::handlers::sessions;
use app::models::{Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admin_pages_need_a_login(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.get("/admin/posts")
        .await
        .assert_redirect_to(route!(sessions::create)?);

    app.put(format!("/admin/posts/{}", post.id))
        .form([("title", "Hijacked"), ("excerpt", "x"), ("body", "x")])
        .await
        .assert_redirect();

    assert_eq!(Post::find_or_fail(post.id).await?.title, post.title);

    Ok(())
}

#[laravel::test]
async fn admins_can_search_posts(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    create!(Post::factory() { title: "Purging by tag" }).await?;
    Post::factory().count(3).create().await?;

    app.get("/admin/posts?q=purging")
        .acting_as(&admin)
        .await
        .assert_header_missing("cache-tag")
        .assert_inertia()
        .component("Admin/Posts/Index")
        .has_count("posts.data", 1)
        .equals("posts.data.0.title", "Purging by tag");

    Ok(())
}

#[laravel::test]
async fn editing_a_post_body_purges_only_that_post(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let post = Post::factory().create().await?;
    let cdn = edge_cache::testing::fake(&app);

    app.put(format!("/admin/posts/{}", post.id))
        .acting_as(&admin)
        .form([
            ("title", post.title.as_str()),
            ("excerpt", post.excerpt.as_str()),
            ("body", "A corrected body."),
        ])
        .await
        .assert_redirect();

    assert_eq!(Post::find_or_fail(post.id).await?.body, "A corrected body.");
    cdn.assert_purged(&[&format!("post-{}", post.id)]);
    cdn.assert_not_purged(&["posts"]);

    Ok(())
}

#[laravel::test]
async fn editing_a_post_title_also_purges_the_index(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let post = Post::factory().create().await?;
    let cdn = edge_cache::testing::fake(&app);

    app.put(format!("/admin/posts/{}", post.id))
        .acting_as(&admin)
        .form([
            ("title", "A better title"),
            ("excerpt", post.excerpt.as_str()),
            ("body", post.body.as_str()),
        ])
        .await
        .assert_redirect();

    cdn.assert_purged(&[&format!("post-{}", post.id), "posts"]);

    Ok(())
}

#[laravel::test]
async fn saving_without_changes_purges_nothing(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let post = Post::factory().create().await?;
    let cdn = edge_cache::testing::fake(&app);

    app.put(format!("/admin/posts/{}", post.id))
        .acting_as(&admin)
        .form([
            ("title", post.title.as_str()),
            ("excerpt", post.excerpt.as_str()),
            ("body", post.body.as_str()),
        ])
        .await
        .assert_redirect();

    cdn.assert_nothing_purged();

    Ok(())
}

#[laravel::test]
async fn a_post_needs_a_title(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let post = Post::factory().create().await?;

    app.put(format!("/admin/posts/{}", post.id))
        .acting_as(&admin)
        .from(&format!("/admin/posts/{}/edit", post.id))
        .form([("title", ""), ("excerpt", "x"), ("body", "x")])
        .await
        .assert_invalid(&["title"]);

    Ok(())
}

#[laravel::test]
async fn admins_can_log_in(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { username: "admin" }).await?;

    app.post("/login")
        .form([("username", "admin"), ("password", "password")])
        .await
        .assert_authenticated_as(&admin);

    Ok(())
}
