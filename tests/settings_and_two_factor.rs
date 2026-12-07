use app::models::User;
use laravel::testing::prelude::*;
use totp_rs::{Algorithm, Secret, TOTP};

#[laravel::test]
async fn settings_profile_can_be_viewed_updated_and_deleted(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings")
        .acting_as(&user)
        .await
        .assert_redirect_to("/settings/profile");

    app.get("/settings/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/Profile");

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Same Email User"), ("email", user.email.as_str())])
        .await
        .assert_redirect_to("/settings/profile");

    let refreshed = User::find_or_fail(user.id).await?;
    assert_eq!(refreshed.name, "Same Email User");
    assert!(refreshed.email_verified_at.is_some());

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Changed Email"), ("email", "changed@example.com")])
        .await
        .assert_redirect_to("/settings/profile");

    let changed = User::find_or_fail(user.id).await?;
    assert_eq!(changed.email, "changed@example.com");
    assert!(changed.email_verified_at.is_none());

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"]);
    app.assert_model_exists(&user).await;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_guest();
    app.assert_model_missing(&user).await;

    Ok(())
}

#[laravel::test]
async fn settings_password_and_appearance_work(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/password")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/Password");

    app.get("/settings/appearance")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/Appearance");

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "wrong-password"),
            ("password", "NewStrongPass123!"),
            ("password_confirmation", "NewStrongPass123!"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "NewStrongPass123!"),
            ("password_confirmation", "NewStrongPass123!"),
        ])
        .await
        .assert_redirect();

    app.post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "NewStrongPass123!"),
        ])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn two_factor_settings_require_password_confirmation_and_support_full_totp_flow(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().without_two_factor().create().await?;

    let login_response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login_response.assert_redirect_to("/dashboard");

    let unconfirmed_redirect = app
        .get("/settings/two-factor")
        .with_cookies_from(&login_response)
        .await;
    unconfirmed_redirect.assert_redirect_to("/user/confirm-password");

    let confirm_response = app
        .post("/user/confirm-password")
        .with_cookies_from(&unconfirmed_redirect)
        .form([("password", "password")])
        .await;
    confirm_response.assert_redirect_to("/settings/two-factor");

    app.get("/settings/two-factor")
        .with_cookies_from(&confirm_response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/TwoFactor")
        .equals("twoFactorEnabled", false)
        .equals("requiresConfirmation", true);

    app.post("/user/two-factor-authentication")
        .with_cookies_from(&confirm_response)
        .await
        .assert_redirect();

    let qr_response = app
        .get("/user/two-factor-qr-code")
        .with_cookies_from(&confirm_response)
        .await;
    qr_response.assert_ok().assert_json_matches(|json| {
        json.satisfies("svg", |svg: String| svg.contains("<svg"))
            .satisfies("url", |url: String| url.starts_with("otpauth://totp/"))
    });

    let secret_response = app
        .get("/user/two-factor-secret-key")
        .with_cookies_from(&confirm_response)
        .await;
    secret_response.assert_ok();
    let secret_body = secret_response.json();
    let secret_key = secret_body["secretKey"]
        .as_str()
        .expect("secretKey should be present");

    app.post("/user/confirmed-two-factor-authentication")
        .with_cookies_from(&confirm_response)
        .form([("code", "000000")])
        .await
        .assert_invalid_in("confirmTwoFactorAuthentication", &["code"]);

    let totp = TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        Secret::Encoded(secret_key.to_owned()).to_bytes().unwrap(),
        Some(laravel::config().app.name.replace(':', "")),
        user.email.replace(':', ""),
    )
    .unwrap();
    let valid_code = totp.generate_current().unwrap();

    app.post("/user/confirmed-two-factor-authentication")
        .with_cookies_from(&confirm_response)
        .form([("code", valid_code.as_str())])
        .await
        .assert_redirect();

    let confirmed_user = User::find_or_fail(user.id).await?;
    assert!(confirmed_user.has_enabled_two_factor_authentication());

    let codes_response = app
        .get("/user/two-factor-recovery-codes")
        .with_cookies_from(&confirm_response)
        .await;
    codes_response.assert_ok();
    let recovery_codes: Vec<String> = serde_json::from_value(codes_response.json())?;
    assert_eq!(recovery_codes.len(), 8);

    // Log out and verify login redirects to 2FA challenge...
    app.post("/logout")
        .with_cookies_from(&confirm_response)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    app.get("/two-factor-challenge")
        .await
        .assert_redirect_to("/login");

    let challenge_redirect = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    challenge_redirect
        .assert_redirect_to("/two-factor-challenge")
        .assert_guest();

    app.get("/two-factor-challenge")
        .with_cookies_from(&challenge_redirect)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/TwoFactorChallenge");

    app.post("/two-factor-challenge")
        .with_cookies_from(&challenge_redirect)
        .form([("recovery_code", recovery_codes[0].as_str())])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&confirmed_user);

    // Disable 2FA after confirming password...
    let relogin = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    relogin.assert_redirect_to("/two-factor-challenge");
    let totp_code = totp.generate_current().unwrap();
    let authed_session = app
        .post("/two-factor-challenge")
        .with_cookies_from(&relogin)
        .form([("code", totp_code.as_str())])
        .await;
    authed_session
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&confirmed_user);

    let confirm_for_disable = app
        .post("/user/confirm-password")
        .with_cookies_from(&authed_session)
        .form([("password", "password")])
        .await;

    app.delete("/user/two-factor-authentication")
        .with_cookies_from(&confirm_for_disable)
        .await
        .assert_redirect();

    let disabled_user = User::find_or_fail(user.id).await?;
    assert!(!disabled_user.has_enabled_two_factor_authentication());

    Ok(())
}
