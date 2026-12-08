use async_trait::async_trait;
use laravel::http::client;
use serde_json::{Value, json};

use crate::purge::{Purger, TagHeader};

/// Purges a bunny.net pull zone by its `CDN-Tag` header.
#[derive(Debug, Clone)]
pub struct Bunny {
    pull_zone_id: String,
    api_key: String,
}

impl Bunny {
    pub fn new(pull_zone_id: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            pull_zone_id: pull_zone_id.into(),
            api_key: api_key.into(),
        }
    }

    async fn send(&self, body: Value) -> laravel::Result<()> {
        client::post(format!(
            "https://api.bunny.net/pullzone/{}/purgeCache",
            self.pull_zone_id
        ))
        .header("accesskey", &self.api_key)
        .json(body)
        .ensure_successful()
        .await?;

        Ok(())
    }
}

#[async_trait]
impl Purger for Bunny {
    fn tag_header(&self) -> TagHeader {
        TagHeader::comma("CDN-Tag")
    }

    // Bunny purges one tag per request...
    async fn purge(&self, tags: &[String]) -> laravel::Result<()> {
        for tag in tags {
            self.send(json!({ "CacheTag": tag })).await?;
        }

        Ok(())
    }

    async fn purge_everything(&self) -> laravel::Result<()> {
        self.send(json!({})).await
    }
}
