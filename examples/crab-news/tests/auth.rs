use app::http::handlers::posts;
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn people_can_create_an_account_with_a_username(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([("username", "Crab_Fan"), ("password", "secret-pass")])
        .await
        .assert_redirect_to(route!(posts::index)?)
        .assert_authenticated();

    app.assert_database_has("users", json!({ "username": "crab_fan" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn usernames_are_unique_short_and_simple(app: Application) -> laravel::Result<()> {
    create!(User::factory() { username: "taken" }).await?;

    for username in ["Taken", "a", "has spaces", "waytoolongusername"] {
        app.post("/register")
            .from("/register")
            .form([("username", username), ("password", "secret-pass")])
            .await
            .assert_invalid(&["username"])
            .assert_guest();
    }

    Ok(())
}

#[laravel::test]
async fn passwords_need_eight_characters(app: Application) {
    app.post("/register")
        .form([("username", "crab"), ("password", "short")])
        .await
        .assert_invalid(&["password"]);
}

#[laravel::test]
async fn users_can_log_in_with_their_username(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { username: "alice" }).await?;

    let response = app
        .post("/login")
        .form([("username", "Alice"), ("password", "password")])
        .await;

    response
        .assert_redirect_to(route!(posts::index)?)
        .assert_authenticated_as(&user);

    app.get("/posts/create").with_cookies_from(&response).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    create!(User::factory() { username: "alice" }).await?;

    app.post("/login")
        .from("/login")
        .form([("username", "alice"), ("password", "wrong-password")])
        .await
        .assert_redirect_back()
        .assert_invalid(&["username"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn repeated_failed_logins_are_throttled(app: Application) -> laravel::Result<()> {
    create!(User::factory() { username: "alice" }).await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("username", "alice"), ("password", "wrong-password")])
            .await
            .assert_invalid(&["username"]);
    }

    app.post("/login")
        .form([("username", "alice"), ("password", "password")])
        .await
        .assert_too_many_requests()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logged_in_users_skip_the_login_and_register_pages(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for page in ["/login", "/register"] {
        app.get(page)
            .acting_as(&user)
            .await
            .assert_redirect_to(route!(posts::index)?);
    }

    Ok(())
}

#[laravel::test]
async fn auth_pages_are_hidden_from_search_engines(app: Application) {
    for page in ["/login", "/register"] {
        app.get(page).await.assert_ok().assert_head().has("robots");
    }
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(posts::index)?)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn pages_with_a_session_share_the_logged_in_user(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { username: "alice" }).await?;

    app.get("/login")
        .await
        .assert_inertia()
        .equals("auth.user", json!(null));

    app.get("/posts/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.user.username", "alice")
        .missing("auth.user.password");

    Ok(())
}
