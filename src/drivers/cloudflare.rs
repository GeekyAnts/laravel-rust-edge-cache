use async_trait::async_trait;
use laravel::http::client;
use serde_json::{Value, json};

use crate::purge::{Purger, TagHeader};

// Cloudflare caps how many tags one purge request may carry...
const TAGS_PER_REQUEST: usize = 30;

/// Purges a Cloudflare zone by its `Cache-Tag` header.
#[derive(Debug, Clone)]
pub struct Cloudflare {
    zone_id: String,
    api_token: String,
}

impl Cloudflare {
    pub fn new(zone_id: impl Into<String>, api_token: impl Into<String>) -> Self {
        Self {
            zone_id: zone_id.into(),
            api_token: api_token.into(),
        }
    }

    async fn send(&self, body: Value) -> laravel::Result<()> {
        client::post(format!(
            "https://api.cloudflare.com/client/v4/zones/{}/purge_cache",
            self.zone_id
        ))
        .token(&self.api_token)
        .json(body)
        .ensure_successful()
        .await?;

        Ok(())
    }
}

#[async_trait]
impl Purger for Cloudflare {
    fn tag_header(&self) -> TagHeader {
        TagHeader::comma("Cache-Tag")
    }

    async fn purge(&self, tags: &[String]) -> laravel::Result<()> {
        for chunk in tags.chunks(TAGS_PER_REQUEST) {
            self.send(json!({ "tags": chunk })).await?;
        }

        Ok(())
    }

    async fn purge_everything(&self) -> laravel::Result<()> {
        self.send(json!({ "purge_everything": true })).await
    }
}
