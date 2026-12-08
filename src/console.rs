use laravel::cache;
use laravel::console::{Console, command};

use crate::config::EdgeCacheConfig;
use crate::purge::{purge_everything, purge_now};
use crate::release::{current_release, purged_key, settled_key};

/// Purge pages from the CDN by cache tag, or everything with --all.
#[command("edge-cache:purge")]
pub async fn purge_command(
    /// The cache tags to purge, such as `posts` or `post-42`.
    tags: Vec<String>,
    /// Purge every page the CDN has cached, such as after a deploy.
    #[arg(long)]
    all: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    if all {
        purge_everything().await?;
        console.success("Purged everything from the edge cache.");

        return Ok(());
    }

    if tags.is_empty() {
        console.error("Pass the tags to purge, or --all to purge everything.");

        return Err(laravel::abort_with(500, "No tags to purge."));
    }

    purge_now(&tags).await?;
    console.success(format!("Purged {} from the edge cache.", tags.join(", ")));

    Ok(())
}

/// Show the edge cache driver, the running release, and whether it has been purged.
#[command("edge-cache:status")]
pub async fn status_command(console: &mut Console) -> laravel::Result<()> {
    let config = laravel::config();
    let section = config.section::<EdgeCacheConfig>();
    let release = current_release();

    let (purged, settled) = match &release {
        Some(release) => (
            cache::has(&purged_key(release)).await?,
            cache::has(&settled_key(release)).await?,
        ),
        None => (false, false),
    };

    let rows = [
        ["Driver".to_owned(), section.driver.clone()],
        [
            "Release".to_owned(),
            release.unwrap_or_else(|| "unknown (no EDGE_CACHE_RELEASE or Vite build manifest)".to_owned()),
        ],
        ["Purge on release".to_owned(), yes_no(section.purge_on_release)],
        ["Purged for this release".to_owned(), yes_no(purged)],
        ["Settle purge done".to_owned(), yes_no(settled)],
        [
            "Settle window".to_owned(),
            format!("{}s", section.release_settle.as_secs()),
        ],
        [
            "Page lifetime (s-maxage)".to_owned(),
            format!("{}s", section.ttl.as_secs()),
        ],
    ];

    console.table(
        ["Edge cache", "Value"],
        rows.iter().map(|[name, value]| [name.as_str(), value.as_str()]),
    );

    Ok(())
}

fn yes_no(value: bool) -> String {
    if value { "yes" } else { "no" }.to_owned()
}
