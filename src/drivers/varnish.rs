use async_trait::async_trait;
use laravel::http::{Method, client};

use crate::config::VarnishConfig;
use crate::purge::{Purger, TagHeader};

/// Purges self-hosted Varnish servers (or any cache with a tag-purge endpoint), such as Varnish
/// with the xkey vmod.
#[derive(Debug, Clone)]
pub struct Varnish {
    urls: Vec<String>,
    method: Method,
    tag_header: String,
    purge_header: String,
}

impl Varnish {
    pub fn from_config(config: &VarnishConfig) -> laravel::Result<Self> {
        let method = Method::from_bytes(config.purge_method.as_bytes()).map_err(|_| {
            laravel::abort_with(
                500,
                format!(
                    "`{}` isn't an HTTP method for VARNISH_PURGE_METHOD.",
                    config.purge_method
                ),
            )
        })?;

        Ok(Self {
            urls: config.urls.clone(),
            method,
            tag_header: config.tag_header.clone(),
            purge_header: config.purge_header.clone(),
        })
    }
}

#[async_trait]
impl Purger for Varnish {
    fn tag_header(&self) -> TagHeader {
        TagHeader::space(self.tag_header.clone())
    }

    async fn purge(&self, tags: &[String]) -> laravel::Result<()> {
        for url in &self.urls {
            client::request(self.method.clone(), url)
                .header(self.purge_header.as_str(), tags.join(" "))
                .ensure_successful()
                .await?;
        }

        Ok(())
    }

    async fn purge_everything(&self) -> laravel::Result<()> {
        Err(laravel::abort_with(
            500,
            "Varnish can't purge everything through a tag purge. Ban all objects in your VCL or restart Varnish.",
        ))
    }
}
