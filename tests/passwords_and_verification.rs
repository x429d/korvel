use app::models::User;
use laravel::auth::{MustVerifyEmail, ResetPasswordEmail, VerificationEmail};
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn forgot_password_screen_renders_and_queues_reset_email(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.get("/forgot-password")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/ForgotPassword");

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    mail.assert_queued::<ResetPasswordEmail>();

    Ok(())
}

#[laravel::test]
async fn password_can_be_reset_with_valid_token(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = &emails[0].mailable().token;

    app.get(format!("/reset-password/{token}?email={}", user.email))
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/ResetPassword")
        .equals("token", token.as_str())
        .equals("email", user.email.as_str());

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "NewPassword123!"),
            ("password_confirmation", "NewPassword123!"),
        ])
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn password_cannot_be_reset_with_invalid_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/reset-password")
        .form([
            ("token", "invalid-token"),
            ("email", user.email.as_str()),
            ("password", "NewPassword123!"),
            ("password_confirmation", "NewPassword123!"),
        ])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn verification_notice_and_resend_behave_for_unverified_and_verified_users(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let unverified = User::factory().unverified().create().await?;
    let verified = User::factory().create().await?;

    app.get("/verify-email")
        .acting_as(&unverified)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/VerifyEmail");

    app.get("/verify-email")
        .acting_as(&verified)
        .await
        .assert_redirect_to("/dashboard");

    app.post("/email/verification-notification")
        .acting_as(&verified)
        .await
        .assert_redirect_to("/dashboard");
    mail.assert_nothing_sent();

    app.post("/email/verification-notification")
        .acting_as(&unverified)
        .await
        .assert_redirect();
    mail.assert_queued::<VerificationEmail>();

    Ok(())
}

#[laravel::test]
async fn user_can_verify_email_via_signed_link_and_invalid_link_does_not_verify(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    let link = &emails[0].mailable().url;

    app.get("/verify-email/99999/wrong-hash")
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");

    let still_unverified = User::find_or_fail(user.id).await?;
    assert!(!still_unverified.has_verified_email());

    app.get(link)
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    let refreshed = User::find_or_fail(user.id).await?;
    assert!(refreshed.has_verified_email());

    Ok(())
}
