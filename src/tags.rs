use laravel::context;
#[cfg(feature = "models")]
use laravel::event::{Dispatcher, Event};
#[cfg(feature = "models")]
use laravel::model::{Created, Deleted, Updated};

#[cfg(feature = "models")]
use crate::purge::purge;

const CONTEXT_KEY: &str = "edge_cache.tags";

/// Tags the page this request renders, so a later purge of the tag drops it from the CDN.
pub fn tag(tag: impl Into<String>) {
    tags([tag]);
}

/// Tags the page this request renders with several tags at once.
pub fn tags<T: Into<String>>(tags: impl IntoIterator<Item = T>) {
    let mut current: Vec<String> = context::get_hidden(CONTEXT_KEY).unwrap_or_default();

    current.extend(tags.into_iter().map(Into::into));

    context::add_hidden(CONTEXT_KEY, current);
}

pub(crate) fn take() -> Vec<String> {
    let tags = context::get_hidden(CONTEXT_KEY).unwrap_or_default();

    context::forget_hidden(CONTEXT_KEY);

    tags
}

/// The tags a model's pages carry: one for every page that lists models of its kind, and one
/// for the pages that show this record.
pub trait CacheTags {
    /// The tag on pages that list these models, like `posts`.
    fn list_tag() -> String;

    /// The tag on pages that show this record, like `post-42`.
    fn cache_tag(&self) -> String;
}

/// Purges a model's pages whenever one is created, updated, or deleted. Call it from
/// `with_events` in `src/app.rs`. Needs the `models` feature.
#[cfg(feature = "models")]
pub fn purge_on_change<M>(events: &mut Dispatcher)
where
    M: CacheTags + Send + Sync + 'static,
{
    events.listen(async |_event: Event<Created<M>>| purge([M::list_tag()]).await);

    events.listen(async |event: Event<Updated<M>>| purge([M::list_tag(), event.model.cache_tag()]).await);

    events.listen(async |event: Event<Deleted<M>>| purge([M::list_tag(), event.model.cache_tag()]).await);
}
