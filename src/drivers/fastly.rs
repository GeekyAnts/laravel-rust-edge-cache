use async_trait::async_trait;
use laravel::http::client;
use serde_json::json;

use crate::purge::{Purger, TagHeader};

const KEYS_PER_REQUEST: usize = 256;

/// Purges a Fastly service by the `Surrogate-Key` header.
#[derive(Debug, Clone)]
pub struct Fastly {
    service_id: String,
    api_token: String,
    soft_purge: bool,
}

impl Fastly {
    pub fn new(service_id: impl Into<String>, api_token: impl Into<String>) -> Self {
        Self {
            service_id: service_id.into(),
            api_token: api_token.into(),
            soft_purge: false,
        }
    }

    /// Marks purged pages stale instead of removing them.
    pub fn soft_purge(mut self, enabled: bool) -> Self {
        self.soft_purge = enabled;
        self
    }

    fn request(&self, path: &str) -> client::PendingRequest {
        let request = client::post(format!("https://api.fastly.com/service/{}/{path}", self.service_id))
            .header("fastly-key", &self.api_token)
            .header("accept", "application/json");

        if self.soft_purge {
            request.header("fastly-soft-purge", "1")
        } else {
            request
        }
    }
}

#[async_trait]
impl Purger for Fastly {
    fn tag_header(&self) -> TagHeader {
        TagHeader::space("Surrogate-Key")
    }

    async fn purge(&self, tags: &[String]) -> laravel::Result<()> {
        for chunk in tags.chunks(KEYS_PER_REQUEST) {
            self.request("purge")
                .json(json!({ "surrogate_keys": chunk }))
                .ensure_successful()
                .await?;
        }

        Ok(())
    }

    async fn purge_everything(&self) -> laravel::Result<()> {
        self.request("purge_all").ensure_successful().await?;

        Ok(())
    }
}
