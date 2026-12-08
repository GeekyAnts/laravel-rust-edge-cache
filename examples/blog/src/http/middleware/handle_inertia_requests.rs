use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let session = request.session().ok();

        // Edge-cached pages run without a session, so they leave `auth` out and the page asks for it...
        let user: Option<Option<User>> = match session {
            Some(_) => Some(request.user().await?),
            None => None,
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => session.and_then(|session| session.get::<String>("status")),
            if let Some(user) = user {
                "auth.user" => user,
            }
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
