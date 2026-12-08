//! The CDNs this package can purge. Each driver is a [`Purger`]; build one yourself to pass
//! settings from somewhere other than the environment.

mod bunny;
mod cloudflare;
#[cfg(feature = "cloudfront")]
mod cloudfront;
mod fastly;
mod laravel_cloud;
mod log;
mod varnish;

use std::sync::Arc;

use laravel::config::Config;

pub use bunny::Bunny;
pub use cloudflare::Cloudflare;
#[cfg(feature = "cloudfront")]
pub use cloudfront::CloudFront;
pub use fastly::Fastly;
pub use laravel_cloud::LaravelCloud;
pub use log::{Log, Null};
pub use varnish::Varnish;

use crate::config::{BunnyConfig, CloudflareConfig, EdgeCacheConfig, FastlyConfig, LaravelCloudConfig, VarnishConfig};
use crate::purge::Purger;

/// Builds the driver `EDGE_CACHE_DRIVER` names, failing when its settings are missing.
pub async fn from_config(config: &Config) -> laravel::Result<Arc<dyn Purger>> {
    let driver = config.section::<EdgeCacheConfig>().driver.as_str();

    Ok(match driver {
        "cloudflare" => {
            let settings = config.section::<CloudflareConfig>();

            Arc::new(Cloudflare::new(
                required(driver, "CLOUDFLARE_ZONE_ID", &settings.zone_id)?,
                required(driver, "CLOUDFLARE_API_TOKEN", &settings.api_token)?,
            ))
        }
        "laravel-cloud" => {
            let settings = config.section::<LaravelCloudConfig>();

            Arc::new(
                LaravelCloud::new(
                    required(driver, "LARAVEL_CLOUD_ENVIRONMENT", &settings.environment)?,
                    required(driver, "LARAVEL_CLOUD_API_TOKEN", &settings.api_token)?,
                )
                .purge_by_tag(settings.purge_by_tag),
            )
        }
        "fastly" => {
            let settings = config.section::<FastlyConfig>();

            Arc::new(
                Fastly::new(
                    required(driver, "FASTLY_SERVICE_ID", &settings.service_id)?,
                    required(driver, "FASTLY_API_TOKEN", &settings.api_token)?,
                )
                .soft_purge(settings.soft_purge),
            )
        }
        "bunny" => {
            let settings = config.section::<BunnyConfig>();

            Arc::new(Bunny::new(
                required(driver, "BUNNY_PULL_ZONE_ID", &settings.pull_zone_id)?,
                required(driver, "BUNNY_API_KEY", &settings.api_key)?,
            ))
        }
        "varnish" => {
            let settings = config.section::<VarnishConfig>();

            if settings.urls.is_empty() {
                return Err(missing(driver, "VARNISH_URLS"));
            }

            Arc::new(Varnish::from_config(settings)?)
        }
        "cloudfront" => cloudfront(config).await?,
        "log" => Arc::new(Log),
        "null" => Arc::new(Null),
        other => {
            return Err(laravel::abort_with(
                500,
                format!(
                    "`{other}` isn't an edge cache driver. Use cloudflare, laravel-cloud, fastly, bunny, cloudfront, varnish, log, or null, or register your own `Purger`."
                ),
            ));
        }
    })
}

#[cfg(feature = "cloudfront")]
async fn cloudfront(config: &Config) -> laravel::Result<Arc<dyn Purger>> {
    let settings = config.section::<crate::config::CloudFrontConfig>();
    let distribution_id = required("cloudfront", "CLOUDFRONT_DISTRIBUTION_ID", &settings.distribution_id)?;

    Ok(Arc::new(CloudFront::from_environment(distribution_id).await))
}

#[cfg(not(feature = "cloudfront"))]
async fn cloudfront(_config: &Config) -> laravel::Result<Arc<dyn Purger>> {
    Err(laravel::abort_with(
        500,
        "The `cloudfront` edge cache driver needs the package's `cloudfront` Cargo feature.",
    ))
}

fn required(driver: &str, variable: &str, value: &Option<String>) -> laravel::Result<String> {
    value
        .clone()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| missing(driver, variable))
}

fn missing(driver: &str, variable: &str) -> laravel::Error {
    laravel::abort_with(
        500,
        format!("The `{driver}` edge cache driver needs `{variable}` to be set."),
    )
}
