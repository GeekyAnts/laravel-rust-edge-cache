use laravel::config::Section;
use laravel::time::ExactDuration;

/// Which CDN sits in front of the application, and how long it may keep public pages.
#[derive(Debug, Clone, Section)]
pub struct EdgeCacheConfig {
    /// `cloudflare`, `laravel-cloud`, `fastly`, `bunny`, `cloudfront`, `varnish`, `log`, or `null`.
    #[env("EDGE_CACHE_DRIVER", default = "log")]
    pub driver: String,
    /// How long the CDN keeps a page (`s-maxage`), unless a purge drops it sooner.
    #[env("EDGE_CACHE_TTL", seconds, default = 86400)]
    pub ttl: ExactDuration,
    /// How long the CDN may keep serving an expired page while it fetches a fresh one.
    #[env("EDGE_CACHE_STALE_WHILE_REVALIDATE", seconds, default = 60)]
    pub stale_while_revalidate: ExactDuration,
    /// Put before every tag, so environments that share a CDN zone don't purge each other's pages.
    #[env("EDGE_CACHE_TAG_PREFIX")]
    pub tag_prefix: Option<String>,
    /// Replaces the driver's tag header, such as `Edge-Cache-Tag` for Akamai.
    #[env("EDGE_CACHE_TAG_HEADER")]
    pub tag_header: Option<String>,
    /// Purge everything when a new release starts serving, so no cached page points at the
    /// previous release's assets.
    #[env("EDGE_CACHE_PURGE_ON_RELEASE", default = true)]
    pub purge_on_release: bool,
    /// Names the release, such as a commit SHA, to purge on every deploy. Without it, the release
    /// is a hash of the Vite build manifest, so deploys that don't change assets keep the cache.
    #[env("EDGE_CACHE_RELEASE")]
    pub release: Option<String>,
    /// How long after a release's first purge to purge again, for pages the previous release's
    /// instances cached while they drained. `0` skips the second purge.
    #[env("EDGE_CACHE_RELEASE_SETTLE", seconds, default = 120)]
    pub release_settle: ExactDuration,
}

#[derive(Debug, Clone, Section)]
pub struct CloudflareConfig {
    #[env("CLOUDFLARE_ZONE_ID")]
    pub zone_id: Option<String>,
    /// A token with the zone's `Cache Purge` permission.
    #[env("CLOUDFLARE_API_TOKEN")]
    pub api_token: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct LaravelCloudConfig {
    /// The environment's identifier, as Laravel Cloud's API names it.
    #[env("LARAVEL_CLOUD_ENVIRONMENT")]
    pub environment: Option<String>,
    /// A Cloud API token with the `environment_edge_cache.purge` permission.
    #[env("LARAVEL_CLOUD_API_TOKEN")]
    pub api_token: Option<String>,
    /// Purging by tag needs a dedicated edge network. Without one, set this to `false` to purge
    /// everything instead.
    #[env("LARAVEL_CLOUD_PURGE_BY_TAG", default = true)]
    pub purge_by_tag: bool,
}

#[derive(Debug, Clone, Section)]
pub struct FastlyConfig {
    #[env("FASTLY_SERVICE_ID")]
    pub service_id: Option<String>,
    #[env("FASTLY_API_TOKEN")]
    pub api_token: Option<String>,
    /// Mark purged pages stale instead of removing them, so Fastly can still serve them if the
    /// application is down.
    #[env("FASTLY_SOFT_PURGE", default = false)]
    pub soft_purge: bool,
}

#[derive(Debug, Clone, Section)]
pub struct BunnyConfig {
    #[env("BUNNY_PULL_ZONE_ID")]
    pub pull_zone_id: Option<String>,
    #[env("BUNNY_API_KEY")]
    pub api_key: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct CloudFrontConfig {
    /// AWS credentials come from the usual chain: environment variables, a profile, or a role.
    #[env("CLOUDFRONT_DISTRIBUTION_ID")]
    pub distribution_id: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct VarnishConfig {
    /// Every Varnish server to send purges to, such as `http://10.0.0.5:6081`.
    #[env("VARNISH_URLS", separator = ",")]
    pub urls: Vec<String>,
    #[env("VARNISH_PURGE_METHOD", default = "PURGE")]
    pub purge_method: String,
    /// The response header your VCL indexes tags from (`xkey` for the xkey vmod).
    #[env("VARNISH_TAG_HEADER", default = "xkey")]
    pub tag_header: String,
    /// The request header your VCL reads tags to purge from.
    #[env("VARNISH_PURGE_HEADER", default = "xkey-purge")]
    pub purge_header: String,
}
