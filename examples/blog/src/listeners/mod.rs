use edge_cache::CacheTags;
use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use crate::models::Post;

#[listener]
pub async fn purge_lists_for_new_post(_event: Event<Created<Post>>) -> laravel::Result<()> {
    edge_cache::purge([Post::list_tag()]).await
}

/// Purges the edited post's own page, and the blog index only when something it shows changed,
/// so fixing a typo in one of thousands of posts leaves every other page cached.
#[listener]
pub async fn purge_edited_post(event: Event<Updated<Post>>) -> laravel::Result<()> {
    let changes = &event.changes;
    let mut tags = vec![event.model.cache_tag()];

    if changes.has(Post::title) || changes.has(Post::excerpt) || changes.has(Post::published_at) {
        tags.push(Post::list_tag());
    }

    edge_cache::purge(tags).await
}

#[listener]
pub async fn purge_deleted_post(event: Event<Deleted<Post>>) -> laravel::Result<()> {
    edge_cache::purge([Post::list_tag(), event.model.cache_tag()]).await
}
