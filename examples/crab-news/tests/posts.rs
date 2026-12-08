use app::http::handlers::{posts, sessions};
use app::models::{Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn the_front_page_lists_the_newest_stories_first(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let older = create!(Post::factory() {
        created_at: laravel::now().minus(2.hours()),
    })
    .await?;
    let newer = create!(Post::factory() {
        user: &author,
        created_at: laravel::now().minus(5.minutes()),
    })
    .await?;

    app.get("/")
        .await
        .assert_inertia()
        .component("Posts/Index")
        .has_count("posts.data", 2)
        .first("posts.data", |story| {
            story
                .equals("id", newer.id)
                .equals("author", &author.username)
                .equals("age", "5 minutes ago")
                .etc()
        })
        .equals("posts.data.1.id", older.id);

    Ok(())
}

#[laravel::test]
async fn the_front_page_shows_thirty_stories_per_page(app: Application) -> laravel::Result<()> {
    Post::factory().count(31).create().await?;

    app.get("/")
        .await
        .assert_inertia()
        .has_count("posts.data", 30)
        .equals("posts.from", 1)
        .satisfies("posts.next_page_url", |url: Option<String>| url.is_some());

    app.get("/?page=2")
        .await
        .assert_inertia()
        .has_count("posts.data", 1)
        .equals("posts.from", 31)
        .equals("posts.next_page_url", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_front_page_is_indexable(app: Application) -> laravel::Result<()> {
    app.get("/")
        .await
        .assert_head()
        .title(&laravel::config().app.name)
        .link("canonical", &route!(posts::index)?)
        .meta("og:type", "website")
        .has("description")
        .missing("robots");

    Ok(())
}

#[laravel::test]
async fn anyone_can_read_a_story(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = create!(Post::factory() {
        user: &author,
        title: "A tiny crab",
        url: "https://example.com/crab",
    })
    .await?;

    let response = app.get(route!(posts::show, &post)?).await;

    response
        .assert_inertia()
        .component("Posts/Show")
        .equals("post.title", "A tiny crab")
        .equals("post.url", "https://example.com/crab")
        .equals("post.author", &author.username);

    response
        .assert_head()
        .title(&format!("A tiny crab · {}", laravel::config().app.name))
        .meta(
            "description",
            &format!("A tiny crab, submitted by {}.", author.username),
        )
        .meta("og:type", "article")
        .link("canonical", &route!(posts::show, &post)?)
        .schema("DiscussionForumPosting")
        .missing("robots");

    Ok(())
}

#[laravel::test]
async fn a_discussion_is_described_by_its_text(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory().discussion() {
        text: "Has anyone tried\nLaravel Rust in production yet?",
    })
    .await?;

    app.get(route!(posts::show, &post)?)
        .await
        .assert_head()
        .meta("description", "Has anyone tried Laravel Rust in production yet?");

    Ok(())
}

#[laravel::test]
async fn a_missing_story_is_not_found(app: Application) {
    app.get("/posts/999999").await.assert_not_found();
}

#[laravel::test]
async fn guests_are_sent_to_login_before_submitting(app: Application) -> laravel::Result<()> {
    app.get("/posts/create")
        .await
        .assert_redirect_to(route!(sessions::create)?);

    app.post("/posts")
        .form([("title", "Sneaky")])
        .await
        .assert_redirect_to(route!(sessions::create)?);

    app.assert_database_empty("posts").await;

    Ok(())
}

#[laravel::test]
async fn the_submit_page_is_hidden_from_search_engines(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app.get("/posts/create").acting_as(&user).await;

    response.assert_inertia().component("Posts/Create");
    response.assert_head().has("robots");

    Ok(())
}

#[laravel::test]
async fn users_can_submit_a_story(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/posts")
        .acting_as(&user)
        .form([("title", "Laravel Rust is out"), ("url", "https://laravel.com/rust")])
        .await;

    let post = Post::query().first_or_fail().await?;

    response.assert_redirect_to(route!(posts::show, &post)?);
    assert_eq!(post.user_id, user.id);
    assert_eq!(post.title, "Laravel Rust is out");
    assert_eq!(post.url.as_deref(), Some("https://laravel.com/rust"));

    Ok(())
}

#[laravel::test]
async fn a_story_needs_a_short_title_and_a_valid_url(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/posts")
        .acting_as(&user)
        .from("/posts/create")
        .form([("title", "x".repeat(81)), ("url", "not a url".to_string())])
        .await
        .assert_redirect_back()
        .assert_invalid(&["title", "url"]);

    app.post("/posts")
        .acting_as(&user)
        .form([("title", "")])
        .await
        .assert_invalid(&["title"]);

    app.assert_database_empty("posts").await;

    Ok(())
}
