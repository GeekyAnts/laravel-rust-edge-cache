use laravel::head::schema::Thing;
use laravel::head::{self, Head, OgType};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use edge_cache::CacheTags;

use crate::models::{Post, User};

#[laravel::input(fills = Post)]
#[validate(authenticated)]
pub struct NewPost {
    #[validate(required, max_length(80))]
    pub title: String,
    #[validate(url, max_length(2048))]
    pub url: Option<String>,
    #[validate(max_length(10000))]
    pub text: Option<String>,
}

#[derive(Serialize)]
struct Story {
    id: u64,
    title: String,
    url: Option<String>,
    text: Option<String>,
    author: String,
    age: String,
    created_at: Timestamp,
}

impl From<Post> for Story {
    fn from(post: Post) -> Self {
        Self {
            id: post.id,
            author: post.user.username.clone(),
            age: post.created_at.for_humans(),
            created_at: post.created_at,
            title: post.title,
            url: post.url,
            text: post.text,
        }
    }
}

pub async fn index() -> laravel::Result<Page> {
    let posts = Post::query()
        .with(Post::user)
        .order_by(Post::created_at.desc())
        .order_by(Post::id.desc())
        .paginate(30)
        .await?
        .map(Story::from);

    head::merge(Head::new().paginated(&posts));
    edge_cache::tag(Post::list_tag());

    Ok(inertia::render("Posts/Index", props! { posts }))
}

pub async fn show(mut post: Post) -> laravel::Result<Page> {
    post.load(Post::user).await?;

    head::merge(
        Head::new()
            .title(&post.title)
            .description(description(&post))
            .og_type(OgType::Article)
            .schema(discussion(&post)?),
    );

    edge_cache::tag(post.cache_tag());

    Ok(inertia::render("Posts/Show", props! { post => Story::from(post) }))
}

pub async fn create() -> Page {
    inertia::render("Posts/Create", ())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewPost>,
) -> laravel::Result<Redirect> {
    let post = create!(Post { user: &user, ..input }).await?;

    Ok(redirect!(show, &post))
}

fn description(post: &Post) -> String {
    match &post.text {
        Some(text) => text.squish().limit(155),
        None => format!("{}, submitted by {}.", post.title, post.user.username),
    }
}

fn discussion(post: &Post) -> laravel::Result<Thing> {
    let mut posting = Thing::new("DiscussionForumPosting")
        .set("headline", &post.title)
        .set("url", route!(show, post)?)
        .set("datePublished", post.created_at.to_string())
        .set("author", Thing::new("Person").set("name", &post.user.username));

    if let Some(text) = &post.text {
        posting = posting.set("text", text);
    }

    if let Some(url) = &post.url {
        posting = posting.set("sharedContent", Thing::new("WebPage").set("url", url));
    }

    Ok(posting)
}
