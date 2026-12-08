use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Post, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let demo = create!(User::factory() { username: "demo" }).await?;

    Post::factory().count(36).create().await?;
    Post::factory().discussion().count(6).create().await?;
    Post::factory().for_(Post::user, &demo).count(3).create().await?;

    Ok(())
}
