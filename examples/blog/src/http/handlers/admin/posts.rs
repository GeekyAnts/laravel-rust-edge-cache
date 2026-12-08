use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Dates;
use serde::Serialize;

use crate::models::Post;

#[laravel::query]
#[derive(Serialize)]
pub struct PostSearch {
    #[validate(max_length(100))]
    q: Option<String>,
}

#[laravel::input(fills = Post)]
#[validate(authenticated)]
pub struct EditPost {
    #[validate(required, max_length(200))]
    pub title: String,
    #[validate(required, max_length(500))]
    pub excerpt: String,
    #[validate(required)]
    pub body: String,
}

#[derive(Serialize)]
struct Row {
    id: u64,
    slug: String,
    title: String,
    published_on: Option<String>,
}

#[derive(Serialize)]
struct Editable {
    id: u64,
    slug: String,
    title: String,
    excerpt: String,
    body: String,
    published: bool,
}

pub async fn index(Query(search): Query<PostSearch>) -> laravel::Result<Page> {
    let posts = Post::query()
        .when_some(search.q.clone(), |query, q| query.filter(Post::title.contains(q)))
        .order_by(Post::id.desc())
        .paginate(50)
        .await?
        .appends(&search)
        .map(|post| Row {
            id: post.id,
            slug: post.slug,
            title: post.title,
            published_on: post.published_at.map(|at| at.format("%b %-d, %Y").to_string()),
        });

    Ok(inertia::render("Admin/Posts/Index", props! { posts, search }))
}

pub async fn edit(post: Post) -> Page {
    let post = Editable {
        id: post.id,
        published: post.published_at.is_some_and(|at| at <= laravel::now().timestamp()),
        slug: post.slug,
        title: post.title,
        excerpt: post.excerpt,
        body: post.body,
    };

    inertia::render("Admin/Posts/Edit", props! { post })
}

pub async fn update(mut post: Post, Valid(input): Valid<EditPost>) -> laravel::Result<Redirect> {
    update!(post { ..input }).await?;

    inertia::flash("status", "Saved. The CDN purge is queued for this post.")?;

    Ok(redirect!(edit, &post))
}
