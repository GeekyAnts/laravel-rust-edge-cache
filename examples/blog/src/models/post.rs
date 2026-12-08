use edge_cache::CacheTags;
use laravel::db::Condition;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

#[model]
pub struct Post {
    pub id: u64,
    pub slug: String,
    pub title: String,
    pub excerpt: String,
    pub body: String,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Post {
    pub fn is_published() -> Condition {
        Post::published_at.is_past()
    }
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
            slug: fake.unique().slug(),
            title: fake.sentence(),
            excerpt: fake.paragraph(),
            body: fake.paragraphs(6),
            published_at: fake.past(365.days()),
        })
    }

    pub fn draft(self) -> Self {
        self.state(|post, _| post.published_at(None::<Timestamp>))
    }
}
