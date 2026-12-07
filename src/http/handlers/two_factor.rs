use laravel::auth::Auth;
use laravel::crypt;
use laravel::inertia::{self, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::Timestamp;
use laravel::validation::invalid;
use qrcode::QrCode;
use qrcode::render::svg;
use rand::Rng;
use serde_json::json;
use totp_rs::{Algorithm, Secret, TOTP};

use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct TwoFactorChallenge {
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub recovery_code: Option<String>,
}

#[laravel::input]
#[validate(authenticated, form = "confirmTwoFactorAuthentication")]
pub struct ConfirmTwoFactor {
    #[validate(required)]
    pub code: String,
}

pub async fn show_challenge(session: Session) -> Response {
    if session.get::<i64>("login.id").is_none() {
        return Redirect::to("/login").into_response();
    }

    inertia::render("auth/TwoFactorChallenge", props! {}).into_response()
}

pub async fn store_challenge(
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<TwoFactorChallenge>,
) -> laravel::Result<Redirect> {
    let Some(user_id) = session.get::<i64>("login.id") else {
        return Ok(Redirect::to("/login"));
    };

    let limit = Limit::per_minute(5);
    let key = format!("two-factor:{user_id}");
    rate_limit::check(&key, limit).await??;

    let Some(mut user) = User::find(user_id).await? else {
        session.forget("login.id");
        session.forget("login.remember");
        return Ok(Redirect::to("/login"));
    };

    if let Some(recovery_code) = form.recovery_code.as_deref().filter(|s| !s.is_empty()) {
        let mut codes = decrypt_recovery_codes(&user)?;
        if let Some(pos) = codes.iter().position(|c| c == recovery_code) {
            codes.remove(pos);
            let encrypted = crypt::encrypt_string(&serde_json::to_string(&codes)?)?;
            update!(user {
                two_factor_recovery_codes: Some(encrypted)
            })
            .await?;

            return complete_two_factor_login(auth, session, &user, &key).await;
        }

        rate_limit::hit(&key, limit).await?;
        invalid!(recovery_code => "The provided two factor recovery code was invalid.");
    }

    if let Some(code) = form.code.as_deref().filter(|s| !s.is_empty()) {
        if verify_totp(&user, code)? {
            return complete_two_factor_login(auth, session, &user, &key).await;
        }

        rate_limit::hit(&key, limit).await?;
        invalid!(code => "The provided two factor authentication code was invalid.");
    }

    rate_limit::hit(&key, limit).await?;
    invalid!(code => "The provided two factor authentication code was invalid.");
}

pub async fn enable(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    let secret = generate_secret();
    let recovery_codes = generate_recovery_codes();

    let encrypted_secret = crypt::encrypt_string(&secret)?;
    let encrypted_codes = crypt::encrypt_string(&serde_json::to_string(&recovery_codes)?)?;

    update!(user {
        two_factor_secret: Some(encrypted_secret),
        two_factor_recovery_codes: Some(encrypted_codes),
        two_factor_confirmed_at: None::<Timestamp>,
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn confirm(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<ConfirmTwoFactor>,
) -> laravel::Result<Redirect> {
    if !verify_totp(&user, &form.code)? {
        invalid!(code => "The provided two factor authentication code was invalid.");
    }

    update!(user {
        two_factor_confirmed_at: Some(laravel::now().timestamp()),
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn disable(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    update!(user {
        two_factor_secret: None::<String>,
        two_factor_recovery_codes: None::<String>,
        two_factor_confirmed_at: None::<Timestamp>,
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn qr_code(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let Some(encrypted_secret) = &user.two_factor_secret else {
        return Ok((StatusCode::NOT_FOUND, Json(json!({}))).into_response());
    };

    let secret = crypt::decrypt_string(encrypted_secret)?;
    let totp = build_totp(&user, &secret)?;
    let url = totp.get_url();

    let qr = QrCode::new(url.as_bytes())?;
    let svg = qr
        .render::<svg::Color<'_>>()
        .min_dimensions(192, 192)
        .dark_color(svg::Color("#000000"))
        .light_color(svg::Color("#ffffff"))
        .build();

    Ok(Json(json!({ "svg": svg, "url": url })).into_response())
}

pub async fn secret_key(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let Some(encrypted_secret) = &user.two_factor_secret else {
        return Ok((StatusCode::NOT_FOUND, Json(json!({}))).into_response());
    };

    let secret = crypt::decrypt_string(encrypted_secret)?;

    Ok(Json(json!({ "secretKey": secret })).into_response())
}

pub async fn recovery_codes(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if user.two_factor_recovery_codes.is_none() {
        return Ok((StatusCode::NOT_FOUND, Json(json!([]))).into_response());
    }

    let codes = decrypt_recovery_codes(&user)?;

    Ok(Json(codes).into_response())
}

pub async fn regenerate_recovery_codes(
    Authenticated(mut user): Authenticated<User>,
) -> laravel::Result<Redirect> {
    let codes = generate_recovery_codes();
    let encrypted = crypt::encrypt_string(&serde_json::to_string(&codes)?)?;

    update!(user {
        two_factor_recovery_codes: Some(encrypted)
    })
    .await?;

    Ok(Redirect::back())
}

async fn complete_two_factor_login(
    auth: Auth<User>,
    session: Session,
    user: &User,
    rate_limit_key: &str,
) -> laravel::Result<Redirect> {
    let remember = session.pull::<bool>("login.remember").unwrap_or(false);
    session.forget("login.id");
    rate_limit::clear(rate_limit_key).await?;

    auth.login(user).remember(remember).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

fn build_totp(user: &User, base32_secret: &str) -> laravel::Result<TOTP> {
    let secret = Secret::Encoded(base32_secret.to_owned()).to_bytes()?;
    let issuer = laravel::config().app.name.replace(':', "");
    let account = user.email.replace(':', "");

    Ok(TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        secret,
        Some(issuer),
        account,
    )?)
}

fn verify_totp(user: &User, code: &str) -> laravel::Result<bool> {
    let Some(encrypted_secret) = &user.two_factor_secret else {
        return Ok(false);
    };

    let secret = crypt::decrypt_string(encrypted_secret)?;
    let totp = build_totp(user, &secret)?;

    Ok(totp.check_current(code)?)
}

fn decrypt_recovery_codes(user: &User) -> laravel::Result<Vec<String>> {
    let Some(encrypted) = &user.two_factor_recovery_codes else {
        return Ok(Vec::new());
    };

    let json_str = crypt::decrypt_string(encrypted)?;
    let codes: Vec<String> = serde_json::from_str(&json_str)?;

    Ok(codes)
}

fn generate_secret() -> String {
    let mut bytes = [0u8; 20];
    rand::rng().fill(&mut bytes);
    Secret::Raw(bytes.to_vec()).to_encoded().to_string()
}

fn generate_recovery_codes() -> Vec<String> {
    const CHARSET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::rng();

    (0..8)
        .map(|_| {
            let part = |rng: &mut rand::rngs::ThreadRng| -> String {
                (0..10)
                    .map(|_| {
                        let idx = rng.random_range(0..CHARSET.len());
                        CHARSET[idx] as char
                    })
                    .collect()
            };

            format!("{}-{}", part(&mut rng), part(&mut rng))
        })
        .collect()
}
