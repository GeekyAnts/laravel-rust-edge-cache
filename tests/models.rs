#![cfg(feature = "models")]

mod common;

use edge_cache::CacheTags;
use laravel::model::{create, model, update};
use laravel::testing::prelude::*;

#[model]
pub struct Article {
    pub id: u64,
    pub title: String,
}

impl CacheTags for Article {
    fn list_tag() -> String {
        "articles".to_owned()
    }

    fn cache_tag(&self) -> String {
        format!("article-{}", self.id)
    }
}

laravel::db::migrations!(fn migrations = "tests/migrations");

fn create() -> Application {
    common::configure()
        .with_migrations(migrations())
        .with_events(|events, _| {
            edge_cache::purge_on_change::<Article>(events);
        })
        .with_envs([
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", "sqlite://target/edge-cache-tests.sqlite?mode=rwc"),
        ])
        .refresh_database()
        .create()
}

#[laravel::test(app = create)]
async fn creating_a_model_purges_its_lists(app: Application) -> laravel::Result<()> {
    let cdn = edge_cache::testing::fake(&app);

    let article = create!(Article { title: "Hello" }).await?;

    cdn.assert_purged(&["articles"]);
    cdn.assert_not_purged(&[&article.cache_tag()]);

    Ok(())
}

#[laravel::test(app = create)]
async fn updating_a_model_purges_its_pages_and_lists(app: Application) -> laravel::Result<()> {
    let mut article = create!(Article { title: "Hello" }).await?;
    let cdn = edge_cache::testing::fake(&app);

    update!(article { title: "Hello again" }).await?;

    cdn.assert_purged(&["articles", &article.cache_tag()]);

    Ok(())
}

#[laravel::test(app = create)]
async fn deleting_a_model_purges_its_pages_and_lists(app: Application) -> laravel::Result<()> {
    let article = create!(Article { title: "Hello" }).await?;
    let tag = article.cache_tag();
    let cdn = edge_cache::testing::fake(&app);

    article.delete().await?;

    cdn.assert_purged(&["articles", &tag]);

    Ok(())
}
