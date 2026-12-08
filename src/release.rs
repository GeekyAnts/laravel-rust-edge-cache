use std::sync::atomic::{AtomicBool, Ordering};

use laravel::cache;
use laravel::container::Inject;
use laravel::prelude::*;

use crate::config::EdgeCacheConfig;
use crate::purge::purge_everything;

/// The name of the tick that purges for a new release, for `app.tick(..)` in tests.
pub const RELEASE_TICK: &str = "edge-cache:release";

/// Whether this process has finished both purges for its release, so its ticks stop asking the
/// cache.
#[derive(Debug, Default)]
pub struct ReleaseState {
    settled: AtomicBool,
}

/// Names the running release: `EDGE_CACHE_RELEASE`, or else a hash of the Vite build manifest,
/// which changes exactly when the asset files that cached pages point to change.
pub fn current_release() -> Option<String> {
    let config = laravel::config();

    if let Some(release) = config.section::<EdgeCacheConfig>().release.as_deref()
        && !release.trim().is_empty()
    {
        return Some(release.trim().to_owned());
    }

    let app = &config.app;

    [
        app.public_path("build/.vite/manifest.json"),
        app.public_path("build/manifest.json"),
    ]
    .into_iter()
    .find_map(|path| std::fs::read(path).ok())
    .map(|manifest| format!("assets-{:016x}", fnv1a(&manifest)))
}

/// Purges everything when a new release starts serving, and again once the settle window has
/// passed, sweeping up pages that the previous release's instances cached while they drained.
/// Each purge is recorded in the cache only after it succeeds, so one instance per release does
/// it, and a failure is retried on the next tick.
pub async fn purge_new_release(state: Inject<ReleaseState>) -> laravel::Result<()> {
    if state.settled.load(Ordering::Relaxed) {
        return Ok(());
    }

    let config = laravel::config();
    let section = config.section::<EdgeCacheConfig>();

    let Some(release) = current_release().filter(|_| section.purge_on_release) else {
        state.settled.store(true, Ordering::Relaxed);
        return Ok(());
    };

    let now = laravel::now().timestamp().as_second();
    let settle = i64::try_from(section.release_settle.as_secs()).unwrap_or(i64::MAX);

    let Some(purged_at) = cache::get::<i64>(&purged_key(&release)).await? else {
        tracing::info!(release, "Purging the edge cache for a new release");

        purge_everything().await?;
        cache::put(&purged_key(&release), now, 30.days()).await?;

        if settle == 0 {
            mark_settled(&state, &release).await?;
        }

        return Ok(());
    };

    if cache::has(&settled_key(&release)).await? {
        state.settled.store(true, Ordering::Relaxed);
        return Ok(());
    }

    if now - purged_at < settle {
        return Ok(());
    }

    tracing::info!(release, "Purging the edge cache again now the release has settled");

    purge_everything().await?;
    mark_settled(&state, &release).await
}

async fn mark_settled(state: &ReleaseState, release: &str) -> laravel::Result<()> {
    cache::put(&settled_key(release), true, 30.days()).await?;
    state.settled.store(true, Ordering::Relaxed);

    Ok(())
}

pub(crate) fn purged_key(release: &str) -> String {
    format!("edge-cache:release:{release}:purged-at")
}

pub(crate) fn settled_key(release: &str) -> String {
    format!("edge-cache:release:{release}:settled")
}

// Stable across Rust versions, unlike `DefaultHasher`, so every instance agrees on the release...
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[cfg(test)]
mod tests {
    use super::fnv1a;

    #[test]
    fn the_fingerprint_is_stable() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
    }
}
