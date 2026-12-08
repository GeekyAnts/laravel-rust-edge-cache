use async_trait::async_trait;
use laravel::http::client;
use serde_json::{Value, json};

use crate::purge::{Purger, TagHeader};

const API: &str = "https://cloud.laravel.com/api";
const TAGS_PER_REQUEST: usize = 100;

/// Purges a Laravel Cloud environment's edge cache through the Cloud API.
#[derive(Debug, Clone)]
pub struct LaravelCloud {
    environment: String,
    api_token: String,
    purge_by_tag: bool,
}

impl LaravelCloud {
    pub fn new(environment: impl Into<String>, api_token: impl Into<String>) -> Self {
        Self {
            environment: environment.into(),
            api_token: api_token.into(),
            purge_by_tag: true,
        }
    }

    /// Tag purges need a dedicated edge network; without one, pass `false` to purge everything.
    pub fn purge_by_tag(mut self, enabled: bool) -> Self {
        self.purge_by_tag = enabled;
        self
    }

    async fn send(&self, body: Value) -> laravel::Result<()> {
        client::post(format!("{API}/environments/{}/purge-edge-cache", self.environment))
            .token(&self.api_token)
            .header("accept", "application/json")
            .json(body)
            .ensure_successful()
            .await?;

        Ok(())
    }
}

#[async_trait]
impl Purger for LaravelCloud {
    fn tag_header(&self) -> TagHeader {
        TagHeader::comma("Cache-Tag")
    }

    async fn purge(&self, tags: &[String]) -> laravel::Result<()> {
        if !self.purge_by_tag {
            return self.purge_everything().await;
        }

        for chunk in tags.chunks(TAGS_PER_REQUEST) {
            self.send(json!({ "tag": chunk })).await?;
        }

        Ok(())
    }

    async fn purge_everything(&self) -> laravel::Result<()> {
        self.send(json!({})).await
    }
}
