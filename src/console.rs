use laravel::console::{Console, command};

use crate::purge::{purge_everything, purge_now};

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
