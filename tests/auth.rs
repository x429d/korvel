use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn login_screen_can_be_rendered(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login")
        .equals("canResetPassword", true)
        .equals("canRegister", true);
}

#[laravel::test]
async fn users_can_authenticate_using_login_screen(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_cannot_authenticate_with_invalid_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "wrong-password"),
        ])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_attempts_are_rate_limited(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    for _ in 0..5 {
        app.post("/login")
            .form([
                ("email", user.email.as_str()),
                ("password", "wrong-password"),
            ])
            .await
            .assert_invalid(&["email"]);
    }

    app.post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "wrong-password"),
        ])
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn users_can_logout(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn registration_screen_can_be_rendered(app: Application) {
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Register");
}

#[laravel::test]
async fn new_users_can_register_and_receive_verification_email(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();

    let response = app
        .post("/register")
        .form([
            ("name", "Test User"),
            ("email", "newuser@example.com"),
            ("password", "Password123!"),
            ("password_confirmation", "Password123!"),
        ])
        .await;

    response
        .assert_redirect_to("/dashboard")
        .assert_authenticated();
    app.assert_database_has(
        "users",
        json!({
            "name": "Test User",
            "email": "newuser@example.com",
        }),
    )
    .await;

    mail.assert_queued::<VerificationEmail>();

    Ok(())
}

#[laravel::test]
async fn confirm_password_screen_requires_auth_and_renders(
    app: Application,
) -> laravel::Result<()> {
    app.get("/user/confirm-password")
        .await
        .assert_redirect_to("/login");

    let user = User::factory().create().await?;

    app.get("/user/confirm-password")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/ConfirmPassword");

    Ok(())
}
