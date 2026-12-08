use laravel::auth::Auth;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

pub async fn show(auth: Auth<User>) -> laravel::Result<Response> {
    let user = auth.user().await?;

    Ok(Json(json!({ "user": user })).with_header("cache-control", "private, no-store"))
}
