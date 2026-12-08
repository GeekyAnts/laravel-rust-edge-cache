use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::posts;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[transform(lowercase)]
    #[validate(required, min_length(2), max_length(15), alpha_dash, ascii, unique(User::username))]
    username: String,
    #[validate(required, password)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("Auth/Register", ())
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Registration>) -> laravel::Result<Redirect> {
    let user = create!(User {
        username: &form.username,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;

    Ok(Redirect::intended(posts::index, ()))
}
