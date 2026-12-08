use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Post, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() { username: "admin" }).await?;

    Post::factory().count(3000).insert().await?;
    Post::factory().draft().count(5).insert().await?;

    Ok(())
}
