use edge_cache::CacheTags;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Post {
    pub id: u64,
    pub user_id: u64,
    pub title: String,
    pub url: Option<String>,
    pub text: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl CacheTags for Post {
    fn list_tag() -> String {
        "posts".to_owned()
    }

    fn cache_tag(&self) -> String {
        format!("post-{}", self.id)
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            user: User::factory(),
            title: fake.sentence(),
            url: fake.url(),
            created_at: fake.past(3.days()),
        })
    }

    pub fn discussion(self) -> Self {
        self.state(|post, fake| post.url(None::<String>).text(fake.paragraphs(2)))
    }
}
