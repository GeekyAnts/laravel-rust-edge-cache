use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use laravel::prelude::*;

use crate::drivers;
use crate::middleware::{guard_shared_responses, strip_visit_marker};
use crate::purge::Purger;
use crate::release::{RELEASE_TICK, ReleaseState, purge_new_release};

/// Registers the configured CDN driver, the global safety middleware, the release purge, the
/// purge job, and the `edge-cache:*` commands.
pub struct EdgeCacheServiceProvider;

impl ServiceProvider for EdgeCacheServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton_as(async |app| drivers::from_config(app.config()).await);

        app.middleware()
            .append(strip_visit_marker)
            .append(guard_shared_responses);

        app.singleton(async |_| Ok(ReleaseState::default()));

        // Only the web server starts a release; `migrate` and other deploy commands run before it's live...
        app.ticks()
            .every(30.seconds(), purge_new_release)
            .name(RELEASE_TICK)
            .immediately()
            .when(|host| host.is_server());

        app.discover(env!("CARGO_CRATE_NAME"));
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        // A misconfigured CDN should stop a deploy, not surface on the first purge...
        app.resolve::<dyn Purger>().await?;

        Ok(())
    }
}
