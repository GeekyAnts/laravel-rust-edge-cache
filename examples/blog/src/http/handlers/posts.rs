use edge_cache::CacheTags;
use laravel::head::schema::BlogPosting;
use laravel::head::{self, Head, OgType};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Dates, Timestamp};
use serde::Serialize;

use crate::models::Post;

#[derive(Serialize)]
struct Summary {
    slug: String,
    title: String,
    excerpt: String,
    published_on: String,
}

#[derive(Serialize)]
struct Article {
    slug: String,
    title: String,
    body: String,
    published_on: String,
}

pub async fn index() -> laravel::Result<Page> {
    let posts = Post::query()
        .filter(Post::is_published())
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .paginate(20)
        .await?
        .map(|post| Summary {
            published_on: published_on(post.published_at),
            slug: post.slug,
            title: post.title,
            excerpt: post.excerpt,
        });

    head::merge(Head::new().paginated(&posts));
    edge_cache::tag(Post::list_tag());

    Ok(inertia::render("Blog/Index", props! { posts }))
}

pub async fn show(post: Post) -> laravel::Result<Page> {
    let Some(published_at) = post.published_at.filter(|at| *at <= laravel::now().timestamp()) else {
        return Err(laravel::abort(404));
    };

    head::merge(
        Head::new()
            .title(&post.title)
            .description(&post.excerpt)
            .og_type(OgType::Article)
            .schema(
                BlogPosting::new()
                    .headline(&post.title)
                    .description(&post.excerpt)
                    .url(route!(show, &post)?)
                    .date_published(published_at),
            ),
    );
    edge_cache::tag(post.cache_tag());

    let article = Article {
        published_on: published_on(post.published_at),
        slug: post.slug,
        title: post.title,
        body: post.body,
    };

    Ok(inertia::render("Blog/Show", props! { post => article }))
}

// Absolute dates stay true in a page the CDN keeps for a day, unlike "3 minutes ago"...
fn published_on(published_at: Option<Timestamp>) -> String {
    published_at.map_or_else(String::new, |at| at.format("%B %-d, %Y").to_string())
}
