use async_trait::async_trait;
use aws_sdk_cloudfront::Client;
use aws_sdk_cloudfront::types::{InvalidationBatch, Paths};
use laravel::str;

use crate::purge::{Purger, TagHeader};

const PATHS_PER_INVALIDATION: usize = 3000;

/// Invalidates a CloudFront distribution by cache tag. The distribution's `CacheTagConfig` must
/// name the same header this driver writes (`Cache-Tag`, or `EDGE_CACHE_TAG_HEADER`).
#[derive(Debug, Clone)]
pub struct CloudFront {
    client: Client,
    distribution_id: String,
}

impl CloudFront {
    pub fn new(client: Client, distribution_id: impl Into<String>) -> Self {
        Self {
            client,
            distribution_id: distribution_id.into(),
        }
    }

    /// Loads AWS credentials and region the usual way: environment variables, profile, or role.
    pub async fn from_environment(distribution_id: impl Into<String>) -> Self {
        let config = aws_config::load_from_env().await;

        Self::new(Client::new(&config), distribution_id)
    }

    async fn invalidate(&self, paths: Vec<String>) -> laravel::Result<()> {
        let batch = InvalidationBatch::builder()
            .caller_reference(str::uuid7().to_string())
            .paths(
                Paths::builder()
                    .quantity(i32::try_from(paths.len()).unwrap_or(i32::MAX))
                    .set_items(Some(paths))
                    .build()
                    .map_err(|error| laravel::abort_with(500, error.to_string()))?,
            )
            .build()
            .map_err(|error| laravel::abort_with(500, error.to_string()))?;

        self.client
            .create_invalidation()
            .distribution_id(&self.distribution_id)
            .invalidation_batch(batch)
            .send()
            .await
            .map_err(|error| laravel::abort_with(500, format!("CloudFront invalidation failed: {error}")))?;

        Ok(())
    }
}

#[async_trait]
impl Purger for CloudFront {
    fn tag_header(&self) -> TagHeader {
        TagHeader::comma("Cache-Tag")
    }

    async fn purge(&self, tags: &[String]) -> laravel::Result<()> {
        for chunk in tags.chunks(PATHS_PER_INVALIDATION) {
            self.invalidate(chunk.iter().map(|tag| format!("#{tag}")).collect())
                .await?;
        }

        Ok(())
    }

    async fn purge_everything(&self) -> laravel::Result<()> {
        self.invalidate(vec!["/*".to_owned()]).await
    }
}
