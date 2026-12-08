use async_trait::async_trait;

use crate::purge::Purger;

/// Logs purges instead of sending them, for local development.
#[derive(Debug, Clone, Default)]
pub struct Log;

#[async_trait]
impl Purger for Log {
    async fn purge(&self, tags: &[String]) -> laravel::Result<()> {
        tracing::info!(?tags, "Edge cache purge (log driver)");

        Ok(())
    }

    async fn purge_everything(&self) -> laravel::Result<()> {
        tracing::info!("Edge cache purge of everything (log driver)");

        Ok(())
    }
}

/// Ignores purges.
#[derive(Debug, Clone, Default)]
pub struct Null;

#[async_trait]
impl Purger for Null {
    async fn purge(&self, _tags: &[String]) -> laravel::Result<()> {
        Ok(())
    }

    async fn purge_everything(&self) -> laravel::Result<()> {
        Ok(())
    }
}
