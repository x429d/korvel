use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::auth;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    pub token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

#[laravel::query]
pub struct ResetLinkQuery {
    #[default]
    pub email: String,
}

pub async fn show_forgot_password() -> Page {
    inertia::render("auth/ForgotPassword", props! {})
}

pub async fn send_reset_link(
    passwords: Passwords<User>,
    Valid(form): Valid<ForgotPassword>,
) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with(
        "status",
        "A reset link will be sent if the account exists.",
    ))
}

#[laravel::auth::page(reset_password)]
pub async fn show_reset_password(
    Params(token): Params<String>,
    Query(ResetLinkQuery { email }): Query<ResetLinkQuery>,
) -> Page {
    inertia::render(
        "auth/ResetPassword",
        props! {
            "token" => token,
            "email" => email,
        },
    )
}

pub async fn reset_password(
    passwords: Passwords<User>,
    Valid(form): Valid<ResetPassword>,
) -> laravel::Result<Redirect> {
    passwords
        .reset(&form.email, &form.token, &form.password)
        .await?;

    Ok(redirect!(auth::show_login).with("status", "Your password has been reset."))
}
