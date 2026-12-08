//! A fake CDN for your tests, so purges are recorded instead of sent.
//!
//! ```ignore
//! let cdn = edge_cache::testing::fake(&app);
//!
//! app.post("/posts").acting_as(&user).form([("title", "Hello")]).await;
//!
//! cdn.assert_purged(&["posts"]);
//! ```

use std::sync::{Arc, Mutex, PoisonError};

use async_trait::async_trait;
use laravel::Application;

use crate::purge::Purger;

/// Swaps the application's CDN driver for a fake and returns it for assertions.
pub fn fake(app: &Application) -> Arc<FakePurger> {
    let fake = Arc::new(FakePurger::default());

    app.swap_as(Arc::clone(&fake) as Arc<dyn Purger>);

    fake
}

#[derive(Debug, Default)]
pub struct FakePurger {
    purges: Mutex<Vec<Vec<String>>>,
    everything: Mutex<usize>,
}

impl FakePurger {
    /// Every purge so far, each as the tags it carried.
    pub fn purges(&self) -> Vec<Vec<String>> {
        self.purges.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    #[track_caller]
    pub fn assert_purged(&self, tags: &[&str]) {
        let purged: Vec<String> = self.purges().concat();
        let missing: Vec<&&str> = tags.iter().filter(|tag| !purged.iter().any(|p| p == **tag)).collect();

        assert!(
            missing.is_empty(),
            "Expected tags {missing:?} to be purged, but purged {purged:?}."
        );
    }

    #[track_caller]
    pub fn assert_not_purged(&self, tags: &[&str]) {
        let purged: Vec<String> = self.purges().concat();
        let found: Vec<&&str> = tags.iter().filter(|tag| purged.iter().any(|p| p == **tag)).collect();

        assert!(found.is_empty(), "Expected tags {found:?} not to be purged.");
    }

    #[track_caller]
    pub fn assert_nothing_purged(&self) {
        let purges = self.purges();
        let everything = *self.everything.lock().unwrap_or_else(PoisonError::into_inner);

        assert!(
            purges.is_empty() && everything == 0,
            "Expected no purges, but purged {purges:?} and everything {everything} time(s)."
        );
    }

    /// How many times everything was purged.
    pub fn everything_purges(&self) -> usize {
        *self.everything.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[track_caller]
    pub fn assert_purged_everything(&self) {
        let everything = *self.everything.lock().unwrap_or_else(PoisonError::into_inner);

        assert!(everything > 0, "Expected everything to be purged.");
    }
}

#[async_trait]
impl Purger for FakePurger {
    async fn purge(&self, tags: &[String]) -> laravel::Result<()> {
        self.purges
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(tags.to_vec());

        Ok(())
    }

    async fn purge_everything(&self) -> laravel::Result<()> {
        *self.everything.lock().unwrap_or_else(PoisonError::into_inner) += 1;

        Ok(())
    }
}
