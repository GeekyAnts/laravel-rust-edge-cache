use async_trait::async_trait;
use laravel::queue::{Queueable, job};

use crate::config::EdgeCacheConfig;

/// A CDN that caches pages by tag and can drop them again. Implement it to support a CDN this
/// package doesn't ship a driver for, then register it with `singleton_as`.
#[async_trait]
pub trait Purger: Send + Sync {
    /// The response header the CDN reads a page's tags from.
    fn tag_header(&self) -> TagHeader {
        TagHeader::comma("Cache-Tag")
    }

    /// Drops every cached page that carries any of these tags.
    async fn purge(&self, tags: &[String]) -> laravel::Result<()>;

    /// Drops every page the CDN has cached for the application.
    async fn purge_everything(&self) -> laravel::Result<()>;
}

/// The response header a CDN reads tags from, and how several tags are joined in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagHeader {
    pub name: String,
    pub separator: &'static str,
}

impl TagHeader {
    pub fn comma(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            separator: ",",
        }
    }

    pub fn space(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            separator: " ",
        }
    }

    pub fn format(&self, tags: &[String]) -> String {
        tags.join(self.separator)
    }
}

/// Queues a purge of these tags, so a slow or failing CDN API never holds up the request.
pub async fn purge<T: Into<String>>(tags: impl IntoIterator<Item = T>) -> laravel::Result<()> {
    let tags = prepare(tags);

    if !tags.is_empty() {
        PurgeEdgeCache { tags }.dispatch().await?;
    }

    Ok(())
}

/// Purges these tags right away, such as from a deploy script that should fail when the CDN does.
pub async fn purge_now<T: Into<String>>(tags: impl IntoIterator<Item = T>) -> laravel::Result<()> {
    let tags = prepare(tags);

    if tags.is_empty() {
        return Ok(());
    }

    laravel::resolve::<dyn Purger>().await?.purge(&tags).await
}

/// Purges every page the CDN has cached for the application, such as after a deploy changes the
/// asset files that cached pages point to.
pub async fn purge_everything() -> laravel::Result<()> {
    laravel::resolve::<dyn Purger>().await?.purge_everything().await
}

#[derive(Queueable)]
pub struct PurgeEdgeCache {
    pub tags: Vec<String>,
}

#[job(name = "edge-cache.purge", tries = 5, backoff = [10.seconds(), 1.minutes(), 5.minutes()])]
impl PurgeEdgeCache {
    async fn handle(self) -> laravel::Result<()> {
        laravel::resolve::<dyn Purger>().await?.purge(&self.tags).await
    }
}

/// Cleans, prefixes, and de-duplicates tags, the same way for the response header and the purge.
pub(crate) fn prepare<T: Into<String>>(tags: impl IntoIterator<Item = T>) -> Vec<String> {
    let config = laravel::config();
    let prefix = config
        .section::<EdgeCacheConfig>()
        .tag_prefix
        .as_deref()
        .unwrap_or_default();

    let mut prepared: Vec<String> = Vec::new();

    for tag in tags {
        let tag = normalize(&tag.into());

        if tag.is_empty() {
            continue;
        }

        let tag = format!("{prefix}{tag}");

        if !prepared.contains(&tag) {
            prepared.push(tag);
        }
    }

    prepared
}

// CDNs split tag headers on commas or spaces and compare tags case-insensitively...
fn normalize(tag: &str) -> String {
    tag.trim()
        .chars()
        .map(|c| {
            if c.is_ascii_graphic() && c != ',' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect()
}
